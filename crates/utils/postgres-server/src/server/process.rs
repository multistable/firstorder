// SPDX-License-Identifier: Apache-2.0
//! The server's process, and the one signal that this crate sends.

use std::io;
use std::process::{Child, ExitStatus};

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

/// Asks the process `process` to end, by SIGINT, at which a server of Postgres rolls back what is open, and ends.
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
