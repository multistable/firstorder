// SPDX-License-Identifier: Apache-2.0
//! A program that a test started: killed and reaped on whatever path the test takes, and waited for within a bound, so that no test leaves one running.

use std::io::Read;
use std::process::{Child, ChildStdin, Command, Output};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

/// How long a test waits at most for the program that it started, from the start of each wait: for it to end, or to connect, or to listen, take a request and answer it, which `asked` in `serve.rs` waits for together. It measures that the program answers at all, and not how fast. A program that hangs fails its test at that wait, within `WAIT`, by the helper's words, and the test then kills it; `WAIT` is half the runner's limit for these tests (`.config/nextest.toml`), so the runner does not end the test first.
pub(crate) const WAIT: Duration = Duration::from_secs(15);

/// A program that a test started. Dropped on any path, a panic among them, it is killed and reaped.
pub(crate) struct Running(Child);

impl Running {
    /// Starts `command`.
    pub(crate) fn spawn(command: &mut Command) -> Self {
        Self(command.spawn().unwrap())
    }

    /// Returns its process's id.
    pub(crate) fn id(&self) -> u32 {
        self.0.id()
    }

    /// Returns whether it has ended.
    pub(crate) fn ended(&mut self) -> bool {
        self.0.try_wait().unwrap().is_some()
    }

    /// Returns its standard input, which the test writes to and drops.
    pub(crate) fn input(&mut self) -> ChildStdin {
        self.0.stdin.take().unwrap()
    }

    /// Waits for it to end, within [`WAIT`], and returns its status and what it printed; it fails the test where it does not end in time.
    pub(crate) fn output(mut self) -> Output {
        let (out, err) = (self.0.stdout.take(), self.0.stderr.take());
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let _ = sender.send((all(out), all(err)));
        });
        let (stdout, stderr) = receiver
            .recv_timeout(WAIT)
            .expect("the program ends in time");
        let status = self.0.wait().unwrap();
        Output {
            status,
            stdout,
            stderr,
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Returns all that `pipe` gives until it closes; nothing where there is none.
fn all(pipe: Option<impl Read>) -> Vec<u8> {
    let mut bytes = Vec::new();
    if let Some(mut pipe) = pipe {
        let _ = pipe.read_to_end(&mut bytes);
    }
    bytes
}
