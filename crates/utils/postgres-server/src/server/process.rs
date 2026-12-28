// SPDX-License-Identifier: Apache-2.0
//! The server's process, the words that a process was started with, and the one signal that this crate sends.

use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};

use nix::errno::Errno;
use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;

/// A server's process, a child of this one. It is asked to end when the value drops, and waited for, however long that takes; it is never killed, since a server that is killed has to recover at its next start.
#[derive(Debug)]
pub(crate) struct Process(Child);

impl Process {
    /// Returns the process of the child `child`.
    pub(crate) const fn of(child: Child) -> Self {
        Self(child)
    }

    /// Waits until the process has ended by itself, and returns how.
    pub(crate) fn wait(&mut self) -> io::Result<ExitStatus> {
        self.0.wait()
    }

    /// Returns the process's id.
    #[cfg(feature = "testing")]
    pub(crate) fn id(&self) -> u32 {
        self.0.id()
    }

    /// Returns whether the process has ended.
    #[cfg(feature = "testing")]
    pub(crate) fn ended(&mut self) -> io::Result<bool> {
        Ok(self.0.try_wait()?.is_some())
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // The system gives a child's id to no other process before the child has been waited for,
        // so an id whose child is not known to have ended is still that child's.
        if matches!(self.0.try_wait(), Ok(None)) && interrupt(self.0.id()).is_ok() {
            let _ = self.0.wait();
        }
    }
}

/// Returns whether the process `process` was started as the server of the cluster in `cluster`, a whole path with its links resolved: its words hold `-D` and then that folder, as `Programs::serve` gives them. Which program it runs is not asked, since a leftover may be of an older build, and a server of this build may be another cluster's. A process that is gone, or whose words cannot be read, is no such server.
pub(crate) fn serves(process: u32, cluster: &Path) -> bool {
    let cluster = cluster.as_os_str().as_bytes();
    if cfg!(target_os = "linux") {
        // The words, each with a zero after it.
        let words = fs::read(format!("/proc/{process}/cmdline")).unwrap_or_default();
        let words: Vec<&[u8]> = words.split(|byte| *byte == 0).collect();
        return words.windows(2).any(|pair| pair == [b"-D", cluster]);
    }
    // `ps` parts the words by a space, which a folder's name may hold as well, so the word that
    // comes next is looked for too. In the locale `C` it writes a letter past ASCII as an escape.
    let words = Command::new("/bin/ps")
        .args(["-ww", "-o", "command=", "-p", &process.to_string()])
        .env_clear()
        .env("LC_ALL", "en_US.UTF-8")
        .stdin(Stdio::null())
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map_or_else(Vec::new, |output| output.stdout);
    let served = [b" -D ", cluster, b" -k "].concat();
    words.windows(served.len()).any(|part| part == served)
}

/// Asks the process `process` to end, by SIGINT, at which a server of Postgres rolls back what is open, and ends, with nothing to recover at its next start. Held by the tests of a real build in the host, `crates/hosts/firstorder/tests/postgres/`.
///
/// # Errors
///
/// The system's error where there is no such process, or it is another user's. An id that is none, as 0, which the system reads as this process's own group, is no process.
pub(crate) fn interrupt(process: u32) -> Result<(), Errno> {
    match i32::try_from(process) {
        Ok(id) if id > 0 => kill(Pid::from_raw(id), Signal::SIGINT),
        Ok(_) | Err(_) => Err(Errno::ESRCH),
    }
}
