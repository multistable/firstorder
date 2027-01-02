// SPDX-License-Identifier: Apache-2.0
//! A program that a test started: killed and reaped on whatever path the test takes, and waited for within a bound, so that no test leaves one running.

use std::fs::File;
use std::io::{BufRead as _, BufReader, Read};
use std::process::{Child, ChildStdin, Command, Output, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use nix::pty::openpty;
use serde_json::Value;

/// The variables of a caller's environment that the program reads, which no program that a test starts inherits: a test sets those that it asks for. They are each variable that the program names, the two that name the region that a database's token is signed for, the folders where it looks for its credentials file, those where `up` keeps a Postgres of its own, the user's name, which `up` reads, the proxies that the client is built to take none of, the file and the folder of the authorities that it believes in place of the machine's, and the two by which a cluster tells a pod where it is, so that no test's program asks the cluster that the tests may run in.
pub(crate) const READ: [&str; 22] = [
    cli::LOG_VARIABLE,
    cli::DATABASE_VARIABLE,
    cli::PASSWORD_VARIABLE,
    "AWS_REGION",
    "AWS_DEFAULT_REGION",
    cli::FORGE_TOKEN_VARIABLE,
    client::URL_VARIABLE,
    client::TOKEN_VARIABLE,
    client::TOKEN_FILE_VARIABLE,
    "HOME",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "XDG_CACHE_HOME",
    "XDG_RUNTIME_DIR",
    "USER",
    "LOGNAME",
    "NO_PROXY",
    "no_proxy",
    "SSL_CERT_FILE",
    "SSL_CERT_DIR",
    "KUBERNETES_SERVICE_HOST",
    "KUBERNETES_SERVICE_PORT",
];

/// Returns the built program with `words`, reading none of [`READ`] from the caller, its input closed and its output and its errors kept. Every test of the built program makes it here.
pub(crate) fn program(words: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_firstorder"));
    command
        .args(words)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for variable in READ {
        command.env_remove(variable);
    }
    command
}

/// Starts `command`, a run of the built program. Every such run is started here, and `up` with no database named is refused, since it would fetch a build of Postgres and run it.
///
/// # Panics
///
/// Where `command` is `up`, and neither its `--database` nor a variable that the test set on it names a database.
fn begun(command: &mut Command) -> Child {
    let words: Vec<_> = command.get_args().collect();
    let flagged = words.iter().any(|word| {
        word.to_str()
            .is_some_and(|word| word.starts_with("--database"))
    });
    let set = command.get_envs().any(|(name, value)| {
        name == cli::DATABASE_VARIABLE && value.is_some_and(|value| !value.is_empty())
    });
    let up = words.first().is_some_and(|word| *word == "up");
    assert!(
        !up || flagged || set,
        "`up` with no database named fetches a build of Postgres and runs it, which no test of this program may do: name one, or write the test in `tests/postgres`."
    );
    command.spawn().unwrap()
}

/// Returns the JSON that `output` holds, or none where it is not one line, or where standard error holds anything.
pub(crate) fn line(output: &Output) -> Option<Value> {
    let text = std::str::from_utf8(&output.stdout).ok()?;
    let one = text.strip_suffix('\n')?;
    if one.contains('\n') || !output.stderr.is_empty() {
        return None;
    }
    serde_json::from_str(one).ok()
}

/// Runs `command` to its end, and returns the status that it exits with and the one line that it printed, with nothing on standard error.
pub(crate) fn ended(command: &mut Command) -> (Option<i32>, Value) {
    let output = Running::spawn(command).output();
    (
        output.status.code(),
        line(&output)
            .unwrap_or_else(|| panic!("one line, and nothing on standard error: {output:?}")),
    )
}

/// How long a test waits at most for the program that it started, from the start of each wait: for it to end, to say a line, to connect, or to take a request and answer it, which `asked` in `serve.rs` waits for together. It measures that the program answers at all, and not how fast. A program that hangs fails its test at that wait, within `WAIT`, by the helper's words, and the test then kills it; `WAIT` is half the runner's limit for these tests (`.config/nextest.toml`), so the runner does not end the test first.
pub(crate) const WAIT: Duration = Duration::from_secs(15);

/// How long a test waits before it looks again whether the program has ended.
const PAUSE: Duration = Duration::from_millis(10);

/// A program that a test started. Dropped on any path, a panic among them, it is killed and reaped.
pub(crate) struct Running {
    /// The program's process.
    child: Child,
    /// The lines of its standard output, as they come, until it closes, where the test reads them so.
    lines: Option<Receiver<String>>,
    /// The lines of its standard output that the test has read one by one, in order.
    heard: Vec<String>,
}

impl Running {
    /// Starts `command`.
    pub(crate) fn spawn(command: &mut Command) -> Self {
        Self {
            child: begun(command),
            lines: None,
            heard: Vec::new(),
        }
    }

    /// Starts `command`, whose standard output is piped, and reads its lines as they come.
    pub(crate) fn reading(command: &mut Command) -> Self {
        let mut child = begun(command);
        let out = child.stdout.take().unwrap();
        Self::saying(child, out)
    }

    /// Starts `command`, whose standard output is a terminal that the test holds the other end of, as that of a person is who runs it by hand, and reads its lines as they come, each without the return that a terminal adds to it.
    pub(crate) fn at_a_terminal(command: &mut Command) -> Self {
        let ends = openpty(None, None).unwrap();
        let child = begun(command.stdout(Stdio::from(ends.slave)));
        // The command keeps its end open, and the output closes once nobody holds it.
        command.stdout(Stdio::null());
        Self::saying(child, File::from(ends.master))
    }

    /// Returns `child`, whose lines are read from `out` as they come.
    fn saying(child: Child, out: impl Read + Send + 'static) -> Self {
        let (tell, lines) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                if tell.send(line.trim_end_matches('\r').to_owned()).is_err() {
                    break;
                }
            }
        });
        Self {
            child,
            lines: Some(lines),
            heard: Vec::new(),
        }
    }

    /// Returns the next line of its standard output, within [`WAIT`], and keeps it for [`Self::output`]; or why there is none: it did not say one in time, or its output closed.
    pub(crate) fn line(&mut self) -> Result<String, RecvTimeoutError> {
        let line = self.lines.as_ref().unwrap().recv_timeout(WAIT)?;
        self.heard.push(line.clone());
        Ok(line)
    }

    /// Returns how many lines of its standard output the test has read one by one.
    pub(crate) fn heard(&self) -> usize {
        self.heard.len()
    }

    /// Returns its process's id.
    pub(crate) fn id(&self) -> u32 {
        self.child.id()
    }

    /// Returns its standard input, which the test writes to and drops.
    pub(crate) fn input(&mut self) -> ChildStdin {
        self.child.stdin.take().unwrap()
    }

    /// Waits for it to end, within one [`WAIT`] from now, and returns its status and all that it printed, the lines that the test has read one by one among it: its output closed, and its process ended. It fails the test where either is not done in time.
    #[expect(
        clippy::disallowed_methods,
        reason = "the program's end is waited for within one `WAIT` from the start, as every other wait on it is bounded by `WAIT`"
    )]
    pub(crate) fn output(mut self) -> Output {
        let start = Instant::now();
        let left = || WAIT.saturating_sub(start.elapsed());
        let (out, err) = (self.child.stdout.take(), self.child.stderr.take());
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let _ = sender.send((all(out), all(err)));
        });
        let mut stdout: Vec<u8> = self
            .heard
            .iter()
            .flat_map(|line| format!("{line}\n").into_bytes())
            .collect();
        if let Some(lines) = self.lines.take() {
            loop {
                match lines.recv_timeout(left()) {
                    Ok(line) => stdout.extend_from_slice(format!("{line}\n").as_bytes()),
                    Err(RecvTimeoutError::Disconnected) => break,
                    Err(RecvTimeoutError::Timeout) => panic!("the program ends in time"),
                }
            }
        }
        let (rest, stderr) = receiver
            .recv_timeout(left())
            .expect("the program ends in time");
        stdout.extend(rest);
        // A channel that nobody sends on paces the looks.
        let (_tell, pace) = mpsc::channel::<()>();
        let status = loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                break status;
            }
            assert!(start.elapsed() < WAIT, "the program ends in time");
            let _ = pace.recv_timeout(PAUSE);
        };
        Output {
            status,
            stdout,
            stderr,
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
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
