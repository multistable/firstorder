// SPDX-License-Identifier: Apache-2.0
//! The launcher for a machine: it starts each attempt as a process of the machine on which the runner runs.
//!
//! What the pool holds is what one folder of the machine, the pool's place, holds: one folder for each attempt, named by its card, its turn and its number. So a launcher that is made anew over the same place finds what the one before it left, and nothing is known from memory. An attempt runs on under its supervisor once its runner ended, unless what ended the runner ended both, and the next runner over the same place finds it, and how it ended. `folder` says how the launcher knows whether something of an attempt runs, `supervisor` how an attempt's first process starts and ends its program, `form` what the two say to each other, and `start` how each starts a program.

mod folder;
mod form;
mod start;
mod supervisor;

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs::{self, DirBuilder, File, TryLockError};
use std::io;
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use wire::flow::{AttemptRef, HandedClaim};

pub use self::folder::Process;
use self::folder::{Folder, named};
pub use self::form::{Ending, SUPERVISOR};
pub use self::supervisor::supervise;
use crate::{Held, Launcher, LauncherFailure, Standing};

/// What a launcher for a machine starts for each attempt. It is started in a folder of the attempt's own, where the file `order` holds the work order as it came, and the file `token` the attempt token: so neither stands among a process's arguments or in its environment, which a list of the machine's processes shows. Where the claim says when it was handed out, the file `claimed` holds that.
#[derive(Clone, Debug)]
pub struct Program {
    /// The program: its whole path, or a name that is looked for on the `PATH` of `environment`.
    pub path: PathBuf,
    /// Its arguments.
    pub arguments: Vec<OsString>,
    /// Every variable of its environment. It inherits none of the runner's.
    pub environment: Vec<(OsString, OsString)>,
}

/// How long a launcher for a machine waits.
#[derive(Clone, Copy, Debug)]
pub struct Waits {
    /// For an attempt's supervisor to say that the program runs, or why it does not.
    pub start: Duration,
    /// For what runs of an attempt to end well, once it is asked to, before it is ended.
    pub grace: Duration,
    /// For what runs of an attempt to be gone, once it is ended, by a removal or since its start brought no answer: the machine's own time to end processes, and nothing of theirs. A supervisor looks for what is left for a second at most, which this is to be longer than.
    pub gone: Duration,
}

/// The launcher for a machine.
#[derive(Clone, Debug)]
pub struct MachineLauncher {
    /// The pool's place: the folder that holds a folder for each attempt that the pool holds.
    place: PathBuf,
    /// The built program, by its whole path, which it starts as each attempt's supervisor.
    supervisor: PathBuf,
    /// What the supervisor starts for each attempt.
    program: Program,
    /// How long it waits.
    waits: Waits,
    /// The attempts that it told a person of, since what became of them could not be read. It decides by none of them, and tells of each once for as long as that is so.
    told: RefCell<BTreeSet<AttemptRef>>,
}

impl MachineLauncher {
    /// Returns the launcher of the pool whose place is `place`, which is made, and open to its user alone, where it is not there. For each attempt it starts the program at `supervisor` under the name [`SUPERVISOR`], under which its `main` calls [`supervise`], and that starts `program`.
    ///
    /// # Errors
    ///
    /// Returns that `supervisor` is no whole path, before anything is made; why the place is not there, and could not be made; or why it could not be told there whether an attempt runs.
    pub fn open(
        place: PathBuf,
        supervisor: PathBuf,
        program: Program,
        waits: Waits,
    ) -> Result<Self, LauncherFailure> {
        if !supervisor.is_absolute() {
            return Err(LauncherFailure::new(format!(
                "The supervisor's path `{}` is not whole, so which file it is would change with the folder that the runner stands in. Give the built program's path from the root.",
                supervisor.display()
            )));
        }
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&place)
            .map_err(|error| failed("The pool's place could not be made", &place, &error))?;
        prove_locks(&place)?;
        Ok(Self {
            place,
            supervisor,
            program,
            waits,
            told: RefCell::default(),
        })
    }

    /// Returns what became of the process that was started for `attempt`, or nothing where the pool holds nothing of it.
    ///
    /// # Errors
    ///
    /// Returns why it could not be read.
    pub fn process(&self, attempt: AttemptRef) -> Result<Option<Process>, LauncherFailure> {
        Folder::of(&self.place, attempt).process()
    }

    /// Writes one log line at `error` for each attempt of `shut` that was not shut when the pool was last read, since a person must mend it: the launcher cannot remove such an attempt either.
    fn tell(&self, shut: BTreeSet<AttemptRef>) {
        let told = self.told.replace(shut);
        for newly_shut in self.told.borrow().difference(&told) {
            let AttemptRef {
                card,
                turn,
                attempt,
            } = newly_shut;
            tracing::error!(
                event = "launcher.read",
                outcome = "failed",
                card = %card,
                turn = %turn,
                attempt = %attempt,
                "What became of an attempt cannot be read, so it is taken to run, and it cannot be removed. Where its folder, in the pool's place, is shut to the user that the runner runs as, open it."
            );
        }
    }
}

impl Launcher for MachineLauncher {
    fn held(&self) -> Result<Vec<Held>, LauncherFailure> {
        let unread = |error| failed("The pool's place could not be read", &self.place, &error);
        let (mut held, mut shut) = (Vec::new(), BTreeSet::new());
        for entry in fs::read_dir(&self.place).map_err(unread)? {
            let entry = entry.map_err(unread)?;
            let name = entry.file_name();
            // What a start or a removal that was cut short left: no attempt.
            if name.as_encoded_bytes().starts_with(b".") {
                continue;
            }
            let folder = entry.file_type().map_err(unread)?.is_dir();
            let Some(attempt) = named(&name).filter(|_| folder) else {
                return Err(LauncherFailure::new(format!(
                    "The pool's place `{}` holds `{}`, which is no attempt's folder.",
                    self.place.display(),
                    name.display()
                )));
            };
            let standing = match self.process(attempt) {
                // It was removed since the place was read.
                Ok(None) => continue,
                Ok(Some(process)) => process.standing(),
                // One whose folder is shut is held all the same, since its name says which it is; and it may run, since what is not known is what became of it.
                Err(_) => {
                    shut.insert(attempt);
                    Standing::Runs
                }
            };
            held.push(Held { attempt, standing });
        }
        self.tell(shut);
        Ok(held)
    }

    fn start(&self, claim: &HandedClaim) -> Result<(), LauncherFailure> {
        let folder = Folder::of(&self.place, claim.attempt_ref());
        match folder.process()? {
            Some(Process::Runs | Process::Ended(_) | Process::Silent) => return Ok(()),
            // Nothing of it ever ran, so its claim is started as one that the pool does not hold.
            Some(Process::NeverBegan) => folder.take_away()?,
            None => {}
        }
        let out = folder.make(claim)?;
        let begun = folder.begin(&self.supervisor, &self.program, out, self.waits);
        begun.inspect_err(|_| {
            // A start fails only where nothing of the attempt runs, so nothing is lost with its folder. What cannot be taken away is held, and starts nothing: that is the safe side.
            let _ = folder.take_away();
        })
    }

    fn remove(&self, attempt: AttemptRef) -> Result<(), LauncherFailure> {
        let folder = Folder::of(&self.place, attempt);
        match folder.process()? {
            None => return Ok(()),
            Some(Process::Runs) => folder.end(self.waits)?,
            Some(Process::NeverBegan | Process::Ended(_) | Process::Silent) => {}
        }
        folder.take_away()
    }
}

/// Holds that a lock at `place` belongs to the open file that took it, by which the launcher tells whether an attempt runs.
///
/// A file system over a network may make such a lock out of one that belongs to the whole process: it is not handed on to a program that the process starts, and goes as the process closes the file, so an attempt that runs would be taken for one that ended. Such a lock is told by this, that a second open file of the same process is granted what the first one holds. The first takes a shared lock, so that two launchers that ask at once do not take each other for that.
///
/// # Errors
///
/// Returns that the lock is another, or why it could not be taken.
fn prove_locks(place: &Path) -> Result<(), LauncherFailure> {
    let unproven = |error: io::Error| failed("The pool's place could not be locked", place, &error);
    let first = File::open(place).map_err(unproven)?;
    let second = File::open(place).map_err(unproven)?;
    first
        .try_lock_shared()
        .map_err(|refused| unproven(refused.into()))?;
    match second.try_lock() {
        Err(TryLockError::WouldBlock) => Ok(()),
        Err(TryLockError::Error(error)) => Err(unproven(error)),
        Ok(()) => Err(LauncherFailure::new(format!(
            "The pool's place `{}` is on a file system whose locks belong to a process and not to an open file, as those of one over a network do, so it could not be told there whether an attempt runs. Give the pool a place on a disk of this machine.",
            place.display()
        ))),
    }
}

/// How long a [`pause`] is.
const PAUSE: Duration = Duration::from_millis(10);

/// Waits a moment before the machine is asked again whether processes are gone.
#[expect(
    clippy::disallowed_methods,
    reason = "the end of a process that is no child of this one sends it no event, and each caller asks a bounded number of times"
)]
fn pause() {
    std::thread::sleep(PAUSE);
}

/// Returns the failure that `what` of `path` was, for `error`.
fn failed(what: &str, path: &Path, error: &dyn std::fmt::Display) -> LauncherFailure {
    LauncherFailure::new(format!("{what}, `{}`: {error}.", path.display()))
}
