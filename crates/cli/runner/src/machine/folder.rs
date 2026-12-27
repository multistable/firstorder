// SPDX-License-Identifier: Apache-2.0
//! The folder of one attempt on a machine, by which a launcher knows the attempt, and by which it ends it.
//!
//! It holds the work order, `order`; the attempt token, `token`; what the program prints, `out`; the queue `words`, by which it is asked to end; and, once it ended, the status that it exited with, `exit`.
//!
//! **Whether something of the attempt runs is told by a lock on `out`,** and never by a process's number, which the machine gives to another once its process ended. The launcher locks `out` before the folder can be seen, hands it to the program as its output, and closes its own: so the lock lasts for as long as any process holds that output, whatever became of the runner, and the machine itself frees it once none does. A process that left the attempt's group and keeps the output is still seen; one that left both is not.
//!
//! **No signal is sent from here.** A shell of a few lines, [`SHELL`], is the first of a group of processes that the start makes for the attempt alone, and it signals its own group, whose number is its own and is read from nowhere. A launcher asks it to, by a word in `words`: so no signal can reach a process that the launcher did not start.

use std::ffi::OsStr;
use std::fs::{self, DirBuilder, File, OpenOptions, TryLockError};
use std::io::{self, ErrorKind, Read as _, Write as _};
use std::os::unix::fs::DirBuilderExt as _;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};
use wire::board::CardId;
use wire::flow::{AttemptNumber, AttemptRef, HandedClaim, TurnNumber};

use super::{Program, failed};
use crate::LauncherFailure;

/// What the first process of an attempt runs, with the program and its arguments as its own arguments: none of them stands in this text. It is started with its standard output on a pipe, by whose end the launcher knows that it began, and with its standard error on `out`.
///
/// It makes `words`, which says that it began, and holds it open before it turns its output to `out`, since a word that is written while nothing holds the queue is lost. A part of it reads `words` and signals the group; the rest runs the program, writes the status that it exits with to `exit`, and ends whatever the program left in the group. Both outlive the word `term`, which the program may take for a request to end well; nothing of the group outlives `kill`.
///
/// **The group is ended again and again until none of it is left,** since on macOS a process that is started at the moment that its group is ended can outlive it. What does so stands outside the group, where the shell can start it there: under `set -m`, which bash takes, macOS's `sh`. Under a shell that does not take it, as Linux's dash, it is of the group itself, and ends with it: Linux misses no process of a group. The group's number is the shell's own, `$$`, and is no other group's for as long as anything of this one is left.
const SHELL: &str = r#"
end_group() {
    set -m 2>/dev/null
    (while kill -KILL -$$; do :; done) </dev/null >/dev/null 2>&1 3>&- &
    wait
}
command -v -- "$1" >/dev/null || { echo "There is no program $1 to run." >&2; exit 1; }
command -p mkfifo words || exit 1
exec 3<>words
exec >&2
trap : TERM
(
    trap : TERM
    while :; do
        read -r word <&3 || continue
        case $word in
            term) kill -TERM 0 ;;
            kill) end_group ;;
        esac
    done
) &
"$@" 3>&-
echo $? >exit
end_group
"#;

/// How long what runs of an attempt has to be gone, once it is ended without being asked: the machine's own time to end processes, and nothing of theirs.
const GONE_WITHIN: Duration = Duration::from_secs(30);

/// What became of the process that was started for an attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Process {
    /// Its program never began, since what started it was cut short.
    NeverBegan,
    /// Something of it runs.
    Runs,
    /// Nothing of it runs, and its program exited with this status, as a shell says it: 128 and a signal's number where that signal ended it, which a program that exits with the same status by itself is not told from.
    Exited(u8),
    /// Nothing of it runs, and nothing says how its program ended: the whole of it was ended at once, by a removal that was cut short, by the machine, or as the machine itself went down.
    Silent,
}

/// The folder of an attempt, there or not.
pub(super) struct Folder {
    /// Its path. What stands there is whole: it comes there, and goes, in one step.
    path: PathBuf,
    /// The path at which it is made before it comes, and to which it goes before it is deleted. Its name begins with a dot, as no attempt's does.
    aside: PathBuf,
}

impl Folder {
    /// Returns the folder of `attempt` in the pool's place, `place`.
    pub(super) fn of(place: &Path, attempt: AttemptRef) -> Self {
        let name = name(attempt);
        Self {
            aside: place.join(format!(".{name}")),
            path: place.join(name),
        }
    }

    /// Returns what became of the attempt's process, or nothing where the folder is not there.
    ///
    /// # Errors
    ///
    /// Returns why it could not be read. A folder that holds no `out` is one that something else changed, and whether its attempt runs is not known.
    pub(super) fn process(&self) -> Result<Option<Process>, LauncherFailure> {
        if !self.has("")? {
            return Ok(None);
        }
        let out = self.path.join("out");
        let unread = |error| failed("An attempt's output could not be read", &out, &error);
        // A shared lock, so that two that ask at once never take each other for the program.
        match File::open(&out).map_err(unread)?.try_lock_shared() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Ok(Some(Process::Runs)),
            Err(TryLockError::Error(error)) => return Err(unread(error)),
        }
        if !self.has("words")? {
            return Ok(Some(Process::NeverBegan));
        }
        let exit = self.path.join("exit");
        match fs::read_to_string(&exit) {
            Ok(status) => Ok(Some(
                status
                    .trim_end()
                    .parse()
                    .map_or(Process::Silent, Process::Exited),
            )),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Some(Process::Silent)),
            Err(error) => Err(failed(
                "An attempt's status could not be read",
                &exit,
                &error,
            )),
        }
    }

    /// Makes the folder, with the order and the token of `claim`, and returns its `out`, locked: so what comes to its path in one step runs already, for whoever reads it there.
    ///
    /// # Errors
    ///
    /// Returns why it could not be made: then nothing stands at its path that did not before.
    pub(super) fn make(&self, claim: &HandedClaim) -> Result<File, LauncherFailure> {
        self.made(claim)
            .map_err(|error| failed("An attempt's folder could not be made", &self.path, &error))
    }

    /// Does what [`Self::make`] says, for its failure to be said.
    fn made(&self, claim: &HandedClaim) -> io::Result<File> {
        self.clear()?;
        DirBuilder::new().mode(0o700).create(&self.aside)?;
        fs::write(
            self.aside.join("order"),
            serde_json::to_vec(&claim.work_order)?,
        )?;
        if let Value::String(token) = json!(claim.attempt_token) {
            fs::write(self.aside.join("token"), token)?;
        }
        let out = File::create_new(self.aside.join("out"))?;
        out.try_lock()?;
        fs::rename(&self.aside, &self.path)?;
        Ok(out)
    }

    /// Starts `program` in the folder, in a group of processes of its own, with the locked `out` as its output, and returns once it began.
    ///
    /// # Errors
    ///
    /// Returns why it did not begin: then nothing of it runs.
    pub(super) fn begin(&self, program: &Program, out: File) -> Result<(), LauncherFailure> {
        let unbegun = |error: &dyn std::fmt::Display| {
            failed("An attempt's program did not begin", &self.path, error)
        };
        // What waits for the program's end after the runner went, and signals its own group, is a shell: every word of its script is a constant, the program and its arguments reach it as arguments, and nothing of the claim reaches it.
        // ast-grep-ignore: SEC-001
        let mut command = Command::new("/bin/sh");
        command
            .args(["-c", SHELL, "attempt"])
            .arg(&program.path)
            .args(&program.arguments)
            .env_clear()
            .envs(
                program
                    .environment
                    .iter()
                    .map(|(name, value)| (name, value)),
            )
            .current_dir(&self.path)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(out)
            .process_group(0);
        let mut shell = command.spawn().map_err(|error| unbegun(&error))?;
        // The command keeps the launcher's own `out`, whose lock is to be the attempt's alone.
        drop(command);
        if let Some(mut began) = shell.stdout.take() {
            // The shell says nothing there, and closes it as it began, or as it ended.
            let _ = began.read_to_end(&mut Vec::new());
        }
        // The machine keeps a process that ended until the one that started it has asked how. A
        // thread that is not given leaves it so until the runner ends, and changes nothing else.
        let _ = thread::Builder::new().spawn(move || shell.wait());
        if self.has("words")? {
            return Ok(());
        }
        let said = fs::read_to_string(self.path.join("out")).unwrap_or_default();
        Err(unbegun(&said.trim_end().trim_end_matches('.')))
    }

    /// Asks what runs of the attempt to end, ends it where it did not within `grace`, and returns once nothing of it runs.
    ///
    /// # Errors
    ///
    /// Returns why it could not be asked, or that something of it runs still.
    pub(super) fn end(&self, grace: Duration) -> Result<(), LauncherFailure> {
        let unended = |error: &dyn std::fmt::Display| {
            failed("What runs of an attempt did not end", &self.path, error)
        };
        let out = File::open(self.path.join("out")).map_err(|error| unended(&error))?;
        let (tell, ended) = mpsc::channel();
        // It waits until the lock is free, however late that is, and holds nothing else.
        thread::Builder::new()
            .spawn(move || tell.send(out.lock_shared()))
            .map_err(|error| unended(&error))?;
        for (word, wait) in [("term", grace), ("kill", GONE_WITHIN)] {
            self.say(word).map_err(|error| unended(&error))?;
            match ended.recv_timeout(wait) {
                Ok(waited) => return waited.map_err(|error| unended(&error)),
                Err(RecvTimeoutError::Timeout) => {}
                Err(error @ RecvTimeoutError::Disconnected) => return Err(unended(&error)),
            }
        }
        Err(unended(
            &"something still keeps its output, which it does where it left its group of processes",
        ))
    }

    /// Writes `word` to `words`, for the attempt's shell to read. Opened to be read too, it opens at once, whether or not the shell is there still.
    fn say(&self, word: &str) -> io::Result<()> {
        OpenOptions::new()
            .read(true)
            .write(true)
            .open(self.path.join("words"))?
            .write_all(format!("{word}\n").as_bytes())
    }

    /// Takes the folder from its path in one step, and deletes it. What of it cannot be deleted, as a folder that the program shut, stays aside, and is no attempt.
    ///
    /// # Errors
    ///
    /// Returns why it stands at its path still, whole.
    pub(super) fn take_away(&self) -> Result<(), LauncherFailure> {
        fs::rename(&self.path, &self.aside).map_err(|error| {
            failed(
                "An attempt's folder could not be taken away",
                &self.path,
                &error,
            )
        })?;
        let _ = self.clear();
        Ok(())
    }

    /// Deletes what stands aside.
    fn clear(&self) -> io::Result<()> {
        match fs::remove_dir_all(&self.aside) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
            Ok(()) | Err(_) => Ok(()),
        }
    }

    /// Returns whether the folder holds `name`, or is there itself, where `name` is empty.
    fn has(&self, name: &str) -> Result<bool, LauncherFailure> {
        let path = self.path.join(name);
        path.try_exists()
            .map_err(|error| failed("An attempt's folder could not be read", &path, &error))
    }
}

/// Returns the name of the folder of `attempt`: its card, its turn and its number, with a dot between them.
fn name(attempt: AttemptRef) -> String {
    let AttemptRef {
        card,
        turn,
        attempt,
    } = attempt;
    format!("{card}.{}.{}", json!(turn), json!(attempt))
}

/// Returns the attempt whose folder is named `name`, or nothing where no attempt's is.
pub(super) fn named(name: &OsStr) -> Option<AttemptRef> {
    let text = name.to_str()?;
    let mut parts = text.split('.');
    let attempt = AttemptRef {
        card: parts.next()?.parse::<CardId>().ok()?,
        turn: TurnNumber::new(parts.next()?.parse().ok()?),
        attempt: AttemptNumber::new(parts.next()?.parse().ok()?),
    };
    // One attempt has one name: another way of writing its numbers is none.
    (self::name(attempt) == text).then_some(attempt)
}
