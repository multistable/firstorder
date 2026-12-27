// SPDX-License-Identifier: Apache-2.0
//! A pool on this machine, of one test's own: its place, a launcher over it that starts the program that stands in for a turn, `stand-in/turn`, and what that program writes down. Dropped on any path, a panic among them, it ends all that it started.

use std::cell::RefCell;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions, Permissions, TryLockError};
use std::io::{self, BufRead as _, BufReader, ErrorKind, Write as _};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use runner::suite::{Fault, PoolUnderTest};
use runner::{Launcher as _, MachineLauncher, Program};
use serde_json::json;
use wire::flow::{AttemptRef, AttemptToken, HandedOrder};

/// The program that stands in for a turn, a file of the repository that says what it does.
const TURN: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/firstorder/launched/stand-in/turn"
);

/// How long a removal waits before it ends a program that does not end when it is asked to: short, since the suite's program never does.
const BRIEF: Duration = Duration::from_millis(100);

/// The one variable of the environment that a test's launcher gives beside `PATH`.
pub(super) const GIVEN: (&str, &str) = ("GIVEN", "by the launcher");

/// A pool on this machine, of one test's own.
pub(super) struct OnThisMachine {
    /// The folder of the whole test.
    root: PathBuf,
    /// The launcher under test.
    launcher: MachineLauncher,
    /// What it starts.
    program: Program,
    /// How long its removals wait.
    grace: Duration,
    /// The lines of the queue on which each program says that it began.
    begun: RefCell<BufReader<File>>,
    /// The queue whose writer each program watches, to end with the test.
    _alive: File,
}

impl OnThisMachine {
    /// Returns a pool that holds nothing, of the test `test`, whose program ends as `ends` says, and whose removals wait `grace`.
    pub(super) fn new(test: &str, ends: &str, grace: Duration) -> Self {
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("firstorder-launched-{test}-{}", std::process::id()));
        let kept = root.join("kept");
        fs::create_dir_all(&kept).unwrap();
        let [begun, alive] = ["begun", "alive"].map(|queue| {
            let path = kept.join(queue);
            let made = Command::new("mkfifo").arg(&path).status().unwrap();
            assert!(made.success(), "the queue {queue} is made");
            // Opened to be read and written, it opens at once, and is never at its end.
            let opened = OpenOptions::new().read(true).write(true).open(&path);
            opened.unwrap()
        });
        let program = Program {
            path: PathBuf::from(TURN),
            arguments: vec![kept.into(), ends.into()],
            environment: [("PATH", "/usr/bin:/bin"), GIVEN]
                .map(|(name, value)| (OsString::from(name), OsString::from(value)))
                .to_vec(),
        };
        Self {
            launcher: MachineLauncher::open(root.join("place"), program.clone(), grace).unwrap(),
            root,
            program,
            grace,
            begun: RefCell::new(BufReader::new(begun)),
            _alive: alive,
        }
    }

    /// Returns the pool of the test `test` that the suite asks for: its program stays until it is ended.
    pub(super) fn staying(test: &str) -> Self {
        Self::new(test, "stays", BRIEF)
    }

    /// Returns another launcher over the same place, which starts `program`.
    pub(super) fn starting(&self, program: Program) -> MachineLauncher {
        MachineLauncher::open(self.root.join("place"), program, self.grace).unwrap()
    }

    /// Returns the pool's place.
    pub(super) fn place(&self) -> PathBuf {
        self.root.join("place")
    }

    /// Returns the folder of `attempt` in the pool's place.
    pub(super) fn folder(&self, attempt: AttemptRef) -> PathBuf {
        self.place().join(name(attempt))
    }

    /// Returns the path of what the program of `attempt` wrote down as `file`.
    pub(super) fn kept(&self, attempt: AttemptRef, file: &str) -> PathBuf {
        self.root.join("kept").join(name(attempt)).join(file)
    }

    /// Returns once nothing of `attempt` holds its output.
    pub(super) fn gone(&self, attempt: AttemptRef) {
        self.settled(attempt);
        let out = File::open(self.kept(attempt, "out")).unwrap();
        out.lock_shared().unwrap();
    }

    /// Waits, where the pool holds `attempt`, until its program said that it began.
    pub(super) fn settled(&self, attempt: AttemptRef) {
        self.settled_in(&self.folder(attempt));
    }

    /// Waits, where the folder of an attempt stands at `folder`, until its program said that it began.
    fn settled_in(&self, folder: &Path) {
        let unsaid = || match fs::metadata(folder.join("begun")) {
            Ok(_) => false,
            Err(error) => error.kind() == ErrorKind::NotFound && folder.exists(),
        };
        while unsaid() {
            let mut line = String::new();
            self.begun.borrow_mut().read_line(&mut line).unwrap();
        }
    }

    /// Returns the path to which the launcher moves the folder of `attempt`, and at which it makes it: a file there fails both, each at a step that it comes to once it did others.
    fn aside(&self, attempt: AttemptRef) -> PathBuf {
        self.place().join(format!(".{}", name(attempt)))
    }

    /// Takes back every fault that was planted.
    fn mend(&self) -> io::Result<()> {
        for entry in fs::read_dir(self.place())? {
            let path = entry?.path();
            if path.is_file() {
                fs::remove_file(path)?;
            } else {
                fs::set_permissions(path, Permissions::from_mode(0o700))?;
            }
        }
        Ok(())
    }
}

impl PoolUnderTest for OnThisMachine {
    type Launcher = MachineLauncher;

    fn launcher(&self) -> &MachineLauncher {
        &self.launcher
    }

    fn made_anew(&self) -> MachineLauncher {
        self.starting(self.program.clone())
    }

    fn fail_at(&self, faults: Vec<Fault>) {
        self.mend().unwrap();
        for fault in faults {
            match fault {
                Fault::Reading => {
                    let entries = fs::read_dir(self.place()).unwrap();
                    let first = entries.map(|entry| entry.unwrap().path()).min().unwrap();
                    // A program that finds its folder shut before it wrote there never says that it began.
                    self.settled_in(&first);
                    fs::set_permissions(first, Permissions::from_mode(0o000)).unwrap();
                }
                Fault::Starting(attempt) | Fault::Removing(attempt) => {
                    fs::write(self.aside(attempt), "").unwrap();
                }
            }
        }
    }

    fn end(&self, attempt: AttemptRef) {
        self.settled(attempt);
        // Opened to be read too, the queue opens at once, though the program went meanwhile.
        let end = OpenOptions::new()
            .read(true)
            .write(true)
            .open(self.kept(attempt, "end"));
        end.unwrap().write_all(b"end\n").unwrap();
        self.gone(attempt);
    }

    fn started(&self, attempt: AttemptRef) -> usize {
        self.settled(attempt);
        fs::read_to_string(self.kept(attempt, "starts")).map_or(0, |starts| starts.lines().count())
    }

    fn started_from(&self, attempt: AttemptRef) -> Option<(HandedOrder, AttemptToken)> {
        self.settled(attempt);
        let order = fs::read(self.kept(attempt, "order")).ok()?;
        let token = fs::read_to_string(self.kept(attempt, "token")).ok()?;
        Some((
            serde_json::from_slice(&order).unwrap(),
            AttemptToken::try_from(token).unwrap(),
        ))
    }

    fn runs(&self, attempt: AttemptRef) -> bool {
        self.settled(attempt);
        let Ok(out) = File::open(self.kept(attempt, "out")) else {
            return false;
        };
        match out.try_lock_shared() {
            Ok(()) => false,
            Err(TryLockError::WouldBlock) => true,
            Err(TryLockError::Error(error)) => panic!("the lock can be asked for: {error}"),
        }
    }
}

impl Drop for OnThisMachine {
    fn drop(&mut self) {
        let _ = self.mend();
        for attempt in self.launcher.held().unwrap_or_default() {
            let _ = self.launcher.remove(attempt);
        }
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// Returns the name of the folder of `attempt`.
fn name(attempt: AttemptRef) -> String {
    let AttemptRef {
        card,
        turn,
        attempt,
    } = attempt;
    format!("{card}.{}.{}", json!(turn), json!(attempt))
}
