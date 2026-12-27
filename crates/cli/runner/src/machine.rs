// SPDX-License-Identifier: Apache-2.0
//! The launcher for a machine: it starts each attempt as a process of the machine on which the runner runs.
//!
//! What the pool holds is what one folder of the machine, the pool's place, holds: one folder for each attempt, named by its card, its turn and its number. So a launcher that is made anew over the same place finds what the one before it left, and nothing is known from memory. `folder` says what an attempt's folder holds, and how it tells whether something of the attempt runs.

mod folder;

use std::ffi::OsString;
use std::fs::{self, DirBuilder};
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use wire::flow::{AttemptRef, HandedClaim};

pub use self::folder::Process;
use self::folder::{Folder, named};
use crate::{Launcher, LauncherFailure};

/// What a launcher for a machine starts for each attempt. It is started in the attempt's own folder, where the file `order` holds the work order as it came, and the file `token` the attempt token: so neither stands among a process's arguments or in its environment, which a list of the machine's processes shows.
#[derive(Clone, Debug)]
pub struct Program {
    /// The program: its whole path, or a name that is looked for on the `PATH` of `environment`.
    pub path: PathBuf,
    /// Its arguments.
    pub arguments: Vec<OsString>,
    /// Every variable of its environment. It inherits none of the runner's.
    pub environment: Vec<(OsString, OsString)>,
}

/// The launcher for a machine.
#[derive(Clone, Debug)]
pub struct MachineLauncher {
    /// The pool's place: the folder that holds a folder for each attempt that the pool holds.
    place: PathBuf,
    /// What it starts for each attempt.
    program: Program,
    /// How long what runs of an attempt has to end well, once it is asked to, before it is ended.
    grace: Duration,
}

impl MachineLauncher {
    /// Returns the launcher of the pool whose place is `place`, which is made, and open to its user alone, where it is not there. It starts `program` for each attempt, and a removal gives what runs of one `grace` to end well.
    ///
    /// # Errors
    ///
    /// Returns why the place is not there, and could not be made.
    pub fn open(
        place: PathBuf,
        program: Program,
        grace: Duration,
    ) -> Result<Self, LauncherFailure> {
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&place)
            .map_err(|error| failed("The pool's place could not be made", &place, &error))?;
        Ok(Self {
            place,
            program,
            grace,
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
}

impl Launcher for MachineLauncher {
    fn held(&self) -> Result<Vec<AttemptRef>, LauncherFailure> {
        let unread = |error| failed("The pool's place could not be read", &self.place, &error);
        let mut held = Vec::new();
        for entry in fs::read_dir(&self.place).map_err(unread)? {
            let name = entry.map_err(unread)?.file_name();
            // What a start or a removal that was cut short left: no attempt.
            if name.as_encoded_bytes().starts_with(b".") {
                continue;
            }
            let Some(attempt) = named(&name) else {
                return Err(LauncherFailure::new(format!(
                    "The pool's place `{}` holds `{}`, which names no attempt.",
                    self.place.display(),
                    name.display()
                )));
            };
            match self.process(attempt)? {
                Some(Process::Runs | Process::Exited(_) | Process::Silent) => held.push(attempt),
                // Its program never began: it can be started still, as the same attempt.
                Some(Process::NeverBegan) | None => {}
            }
        }
        Ok(held)
    }

    fn start(&self, claim: &HandedClaim) -> Result<(), LauncherFailure> {
        let folder = Folder::of(&self.place, claim.attempt_ref());
        match folder.process()? {
            Some(Process::Runs | Process::Exited(_) | Process::Silent) => return Ok(()),
            Some(Process::NeverBegan) => folder.take_away()?,
            None => {}
        }
        let out = folder.make(claim)?;
        folder.begin(&self.program, out).inspect_err(|_| {
            // What cannot be taken away is read as an attempt that never began, which is not held.
            let _ = folder.take_away();
        })
    }

    fn remove(&self, attempt: AttemptRef) -> Result<(), LauncherFailure> {
        let folder = Folder::of(&self.place, attempt);
        match folder.process()? {
            None => return Ok(()),
            Some(Process::Runs) => folder.end(self.grace)?,
            Some(Process::NeverBegan | Process::Exited(_) | Process::Silent) => {}
        }
        folder.take_away()
    }
}

/// Returns the failure that `what` of `path` was, for `error`.
fn failed(what: &str, path: &Path, error: &dyn std::fmt::Display) -> LauncherFailure {
    LauncherFailure::new(format!("{what}, `{}`: {error}.", path.display()))
}
