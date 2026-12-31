// SPDX-License-Identifier: Apache-2.0
//! The folder of one attempt on a machine, by which a launcher knows the attempt, and by which it ends it. [`form`](super::form) says what it holds.
//!
//! **Whether something of the attempt runs is told by the lock on its output,** and never by a process's number, which the machine gives to another once its process ended. The launcher locks the output before the folder can be seen, hands it to the attempt's supervisor, and closes its own: so the lock lasts for as long as any process holds that output, whatever became of the runner, and the machine itself frees it once none does. A supervisor that still reads the words says the same, where something put another file in the output's place.
//!
//! **What is read here stands where the attempt's program can reach,** though the program's own folder is another. So it is opened without waiting and without following a link, and only a plain file is believed: what a program leaves in the place of its ending costs that attempt what it would have said of how it ended, and no other attempt anything. But a launcher for a machine is no boundary against a program that runs as the runner's own user, which only a sandbox is. One that reaches out of the folder that it works in, on purpose, can hide that it runs; leave a false word of how it ended; keep itself from being removed, which holds the whole pool back until a person ends it; or put a file in the pool's place, which fails the list of what the pool holds until a person removes it.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs::{self, DirBuilder, File, Metadata, OpenOptions, TryLockError};
use std::io::{self, ErrorKind, PipeReader, Read as _, Write as _};
use std::os::fd::{AsFd as _, AsRawFd as _};
use std::os::unix::fs::{
    DirBuilderExt as _, FileTypeExt as _, MetadataExt as _, OpenOptionsExt as _,
};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use nix::errno::Errno;
use nix::fcntl::OFlag;
use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
use nix::spawn::{PosixSpawnAttr, PosixSpawnFileActions, PosixSpawnFlags, posix_spawn};
use nix::sys::signal::{SigSet, Signal, kill};
use nix::sys::stat::Mode;
use nix::sys::wait::{WaitPidFlag, WaitStatus, waitpid};
use nix::unistd::{Pid, mkfifo};
use serde_json::{Value, json};
use wire::board::CardId;
use wire::flow::{AttemptNumber, AttemptRef, HandedClaim, ReturnedLoss, TurnNumber};

use super::form::{
    BEGAN, CLAIMED, ENDED, Ending, LONGEST, ORDER, OUT, STARTED, SUPERVISOR, TOKEN, WORDS, WORK,
    Word,
};
use super::start::{collect, environment, words};
use super::{PAUSE, Program, Waits, failed, pause};
use crate::{LauncherFailure, Standing};

/// What became of the process that was started for an attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Process {
    /// Its program never began, since what started it was cut short.
    NeverBegan,
    /// Something of it runs.
    Runs,
    /// Nothing of it runs, and its program ended so.
    Ended(Ending),
    /// Nothing of it runs, and nothing says how its program ended: its supervisor went too, as where the machine went down, or what the supervisor wrote was changed.
    Silent,
}

impl Process {
    /// Returns how the attempt stands, by what became of its process.
    ///
    /// Only a program that exited with 0 ended well. Of one that went with no word of how it ended, nothing says what took it. It is lost as `crashed` all the same, since a runner returns no loss of one that is said to have ended. A machine never says that an attempt was preempted, or could not reach the program.
    pub(super) const fn standing(self) -> Standing {
        match self {
            Self::NeverBegan => Standing::Lost(ReturnedLoss::NeverStarted),
            Self::Runs => Standing::Runs,
            Self::Ended(Ending::Exited(0)) => Standing::Ended,
            Self::Ended(Ending::Exited(_) | Ending::Signalled(_)) | Self::Silent => {
                Standing::Lost(ReturnedLoss::Crashed)
            }
        }
    }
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
    /// Returns why the folder or its output is shut to the launcher, which leaves open whether something of the attempt runs.
    pub(super) fn process(&self) -> Result<Option<Process>, LauncherFailure> {
        if !self.has("")? {
            return Ok(None);
        }
        if self.runs()? {
            return Ok(Some(Process::Runs));
        }
        if !self.has(BEGAN)? {
            return Ok(Some(Process::NeverBegan));
        }
        let mut line = String::new();
        let read = plain(&self.path.join(ENDED)).and_then(|file| match file {
            Some(file) => file.take(LONGEST).read_to_string(&mut line),
            None => Ok(0),
        });
        let ending = read.ok().and_then(|_| Ending::read(&line));
        Ok(Some(ending.map_or(Process::Silent, Process::Ended)))
    }

    /// Returns whether something of the attempt runs: a process that holds its output, or its supervisor.
    ///
    /// # Errors
    ///
    /// Returns why it could not be told.
    fn runs(&self) -> Result<bool, LauncherFailure> {
        let out = self.path.join(OUT);
        let unread = |error| failed("An attempt's output could not be read", &out, &error);
        if let Some(out) = plain(&out).map_err(unread)? {
            // A shared lock, so that two that ask at once never take each other for the program.
            match out.try_lock_shared() {
                Ok(()) => {}
                Err(TryLockError::WouldBlock) => return Ok(true),
                Err(TryLockError::Error(error)) => return Err(unread(error)),
            }
        }
        // The supervisor lets go of the words as the last thing that it does, so it is seen even where another file stands in the output's place.
        Ok(self.words().is_ok_and(|words| words.is_some()))
    }

    /// Makes the folder, with what `claim` hands the attempt's program, and returns its output, locked: so what comes to its path in one step runs already, for whoever reads it there.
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
        let work = self.aside.join(WORK);
        for folder in [&self.aside, &work] {
            DirBuilder::new().mode(0o700).create(folder)?;
        }
        fs::write(work.join(ORDER), serde_json::to_vec(&claim.work_order)?)?;
        if let Value::String(token) = json!(claim.attempt_token) {
            fs::write(work.join(TOKEN), token)?;
        }
        if let Some(claimed) = claim.claimed {
            fs::write(work.join(CLAIMED), claimed.to_string())?;
        }
        mkfifo(&self.aside.join(WORDS), Mode::S_IRUSR | Mode::S_IWUSR)?;
        let out = File::create_new(self.aside.join(OUT))?;
        out.try_lock()?;
        fs::rename(&self.aside, &self.path)?;
        Ok(out)
    }

    /// Starts the attempt's supervisor, the program at `supervisor`, with the locked `out` as its output, for it to start `program`, and returns once the program runs.
    ///
    /// Where the supervisor did not say in time that it does, or went and said nothing, the start is undone. One that could not be undone took effect and does not fail: something of the attempt runs, so the attempt is held as one that runs, and is lost as crashed where nobody is left to say how it ended. Nor does one fail where its output is not in its place any more: what runs may hold it still, unseen, so it is not said that nothing does. Such an attempt is held too, and stands as its folder shows: where its program began and nothing there says how that ended, it is lost, as crashed, though it may run.
    ///
    /// # Errors
    ///
    /// Returns why the program did not start, or that the supervisor did not say in time that it did. Nothing of the attempt is seen to run then.
    pub(super) fn begin(
        &self,
        supervisor: &Path,
        program: &Program,
        out: File,
        waits: Waits,
    ) -> Result<(), LauncherFailure> {
        let unbegun = |why: &dyn std::fmt::Display| {
            failed("An attempt's program did not begin", &self.path, why)
        };
        let made = out.metadata().map_err(|error| unbegun(&error))?;
        let (started, answers) = self
            .supervised(supervisor, program, &out)
            .map_err(|error| {
                let what = format!("`{}`, its supervisor: {error}", supervisor.display());
                unbegun(&what)
            })?;
        // Its lock is to be the attempt's alone.
        drop(out);
        let why = match answer(answers, waits.start) {
            Ok(said) if said == STARTED => {
                // The machine keeps a process that ended until the one that started it has asked how. A thread that is not given leaves it so until the runner ends, and changes nothing else.
                let _ = thread::Builder::new().spawn(move || collect(started));
                return Ok(());
            }
            Ok(said) if said.is_empty() => self.output(),
            Ok(said) => said,
            Err(error) => error.to_string(),
        };
        if !self.undone(started, waits.gone) || !self.stands(&made) {
            return Ok(());
        }
        Err(unbegun(&why.trim_end().trim_end_matches('.')))
    }

    /// Returns the beginning of what was written to the attempt's output, or nothing where no plain file stands in its place, or it cannot be read.
    fn output(&self) -> String {
        let mut written = Vec::new();
        if let Ok(Some(out)) = plain(&self.path.join(OUT)) {
            let _ = out.take(LONGEST_REASON).read_to_end(&mut written);
        }
        String::from_utf8_lossy(&written).into_owned()
    }

    /// Returns whether the file `made` stands in the place of the attempt's output still, so that its lock tells of what runs. No other file has its number while a process holds it.
    fn stands(&self, made: &Metadata) -> bool {
        let Ok(Some(there)) = plain(&self.path.join(OUT)) else {
            return false;
        };
        there
            .metadata()
            .is_ok_and(|there| (there.dev(), there.ino()) == (made.dev(), made.ino()))
    }

    /// Ends what the supervisor `started` began, and that supervisor, and returns whether nothing of the attempt is seen to run then, as [`Self::gone`] sees it: where that could not be told, something may. It waits `wait` for each of the two ways to end it.
    ///
    /// The word goes first, as a removal sends it. A supervisor opens the words before it starts anything, so one that reads them ends all that it started, and what it is about to start. An end by its number, just as it starts the program, would leave the program running with nobody to end it: so that is for a supervisor that reads no words, or that the word did not end.
    fn undone(&self, started: Pid, wait: Duration) -> bool {
        let heard = match self.say(Word::Kill) {
            Ok(Heard::BySupervisor) => true,
            Ok(Heard::ByNobody) | Err(_) => false,
        };
        let ended = heard && self.gone(wait) == Ok(true);
        // Where the runner ignores the ends of its children, the machine collects one as it ends, and its number may then be another's. So this one is ended only where the machine says that it runs still, and is a child: on Linux, a moment is left to such a runner between that answer and the signal.
        if waitpid(started, Some(WaitPidFlag::WNOHANG)) == Ok(WaitStatus::StillAlive) {
            if !ended {
                let _ = kill(started, Signal::SIGKILL);
            }
            let _ = collect(started);
        }
        // macOS frees the output a moment after it said that the supervisor ended.
        ended || self.gone(wait) == Ok(true)
    }

    /// Starts the program at `supervisor` as the attempt's supervisor, for it to start `program`, with nothing to read and with `out` as its standard error, and returns its number and the pipe on which it answers.
    ///
    /// The call that starts it takes no folder, and this process has other threads, so it cannot go to the attempt's for as long as the call lasts: the supervisor is told the folder by its first argument, and goes there itself. It begins with `SIGCHLD` at its default, whatever the runner does with it: Linux keeps nothing of a child that ended where its parent was started to ignore that signal, so the supervisor would not learn how the attempt's program did.
    ///
    /// # Errors
    ///
    /// Returns why nothing was started, as the machine says it.
    fn supervised(
        &self,
        supervisor: &Path,
        program: &Program,
        out: &File,
    ) -> io::Result<(Pid, PipeReader)> {
        let named = [OsStr::new(SUPERVISOR), self.path.as_os_str()];
        let named = named.into_iter().chain([program.path.as_os_str()]);
        let words = words(named.chain(program.arguments.iter().map(OsString::as_os_str)))?;
        // Of a variable that was given twice, the last holds.
        let given = program
            .environment
            .iter()
            .map(|(name, value)| (name, value));
        let given = environment(given.collect::<BTreeMap<_, _>>())?;
        let nothing = File::open("/dev/null")?;
        let (answers, answer) = io::pipe()?;
        let mut files = PosixSpawnFileActions::init()?;
        // A program of this language begins with the three open, so none of these files is one of them.
        for (file, stream) in [(nothing.as_fd(), 0), (answer.as_fd(), 1), (out.as_fd(), 2)] {
            files.add_dup2(file.as_raw_fd(), stream)?;
        }
        let mut how = PosixSpawnAttr::init()?;
        how.set_flags(PosixSpawnFlags::POSIX_SPAWN_SETSIGDEF)?;
        how.set_sigdefault(&SigSet::from(Signal::SIGCHLD))?;
        let started = posix_spawn(supervisor, &files, &how, &words, &given)?;
        Ok((started, answers))
    }

    /// Asks what runs of the attempt to end, ends it where it did not within the grace, and returns once nothing of it is seen to run, as [`Self::gone`] sees it.
    ///
    /// # Errors
    ///
    /// Returns why it could not be asked, or that something of it runs still, and what to do then.
    pub(super) fn end(&self, waits: Waits) -> Result<(), LauncherFailure> {
        for (word, wait) in [(Word::Term, waits.grace), (Word::Kill, waits.gone)] {
            let heard = self.say(word).map_err(|error| {
                failed(
                    "What runs of an attempt could not be asked to end",
                    &self.path,
                    &error,
                )
            })?;
            let wait = match (word, heard) {
                // Nobody is there to pass the request on, so there is no end to wait for yet.
                (Word::Term, Heard::ByNobody) => Duration::ZERO,
                (Word::Term, Heard::BySupervisor)
                | (Word::Kill, Heard::BySupervisor | Heard::ByNobody) => wait,
            };
            if self.gone(wait)? {
                return Ok(());
            }
        }
        let out = self.path.join(OUT);
        Err(LauncherFailure::new(format!(
            "What runs of an attempt did not end: a process of it that no word reaches holds `{0}` open, since it left its group, its supervisor went, or its words were taken away. End that process by hand, which `lsof {0}` names, and the next removal succeeds.",
            out.display()
        )))
    }

    /// Returns whether nothing of the attempt is seen to run, once that is so or `wait` is over. A process that left the program's group and closed the output is not seen.
    ///
    /// It looks again and again. A wait for the lock itself could not be taken back, so each one that was not over in time would leave a thread and an open file behind.
    ///
    /// # Errors
    ///
    /// Returns why it could not be told.
    pub(super) fn gone(&self, wait: Duration) -> Result<bool, LauncherFailure> {
        let mut looks = wait.as_millis().div_ceil(PAUSE.as_millis());
        while self.runs()? {
            if looks == 0 {
                return Ok(false);
            }
            looks -= 1;
            pause();
        }
        Ok(true)
    }

    /// Writes `word` to the words, for the attempt's supervisor to read, and returns who heard it.
    fn say(&self, word: Word) -> io::Result<Heard> {
        let Some(mut words) = self.words()? else {
            return Ok(Heard::ByNobody);
        };
        // On a line of its own, whatever was written before it.
        match words.write_all(format!("\n{}\n", word.text()).as_bytes()) {
            Ok(()) => Ok(Heard::BySupervisor),
            // It went since the words were opened.
            Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(Heard::ByNobody),
            Err(error) => Err(error),
        }
    }

    /// Returns the words, open to be written, or nothing where no supervisor reads them, or they are gone. A write to them fails where the pipe is full, and does not wait.
    fn words(&self) -> io::Result<Option<File>> {
        let words = OpenOptions::new()
            .write(true)
            .custom_flags(UNWAITING.bits())
            .open(self.path.join(WORDS));
        match words {
            Ok(words) => Ok(words.metadata()?.file_type().is_fifo().then_some(words)),
            Err(error)
                if error.kind() == ErrorKind::NotFound
                    || error.raw_os_error() == Some(Errno::ENXIO as i32) =>
            {
                Ok(None)
            }
            Err(error) => Err(error),
        }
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

    /// Returns whether the folder holds `name`, whatever that is, or is there itself, where `name` is empty.
    fn has(&self, name: &str) -> Result<bool, LauncherFailure> {
        let path = self.path.join(name);
        match fs::symlink_metadata(&path) {
            Ok(_) => Ok(true),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
            Err(error) => Err(failed(
                "An attempt's folder could not be read",
                &path,
                &error,
            )),
        }
    }
}

/// Who heard a word.
#[derive(Clone, Copy)]
enum Heard {
    /// The attempt's supervisor, which reads the words.
    BySupervisor,
    /// Nobody: no supervisor of the attempt reads them.
    ByNobody,
}

/// The most that is read of an attempt's output for why its program did not begin, in bytes.
const LONGEST_REASON: u64 = 4096;

/// How what an attempt's program can reach is opened: without waiting for the other end of a pipe, and without following a link.
const UNWAITING: OFlag = OFlag::O_NONBLOCK.union(OFlag::O_NOFOLLOW);

/// Returns the plain file at `path`, open to be read, or nothing where none is there, or something else is.
fn plain(path: &Path) -> io::Result<Option<File>> {
    let opened = OpenOptions::new()
        .read(true)
        .custom_flags(UNWAITING.bits())
        .open(path);
    match opened {
        Ok(file) => Ok(file.metadata()?.is_file().then_some(file)),
        Err(error) => match fs::symlink_metadata(path) {
            Ok(there) if !there.is_file() => Ok(None),
            Err(missing) if missing.kind() == ErrorKind::NotFound => Ok(None),
            Ok(_) | Err(_) => Err(error),
        },
    }
}

/// Returns what a supervisor answers on `answer`, which is empty where it ended without an answer.
///
/// # Errors
///
/// Returns why it could not be read, or that nothing came within `within`.
fn answer(mut answer: PipeReader, within: Duration) -> io::Result<String> {
    let wait = PollTimeout::try_from(within).unwrap_or(PollTimeout::MAX);
    let came = loop {
        let asked = &mut [PollFd::new(answer.as_fd(), PollFlags::POLLIN)];
        match poll(asked, wait) {
            Err(Errno::EINTR) => {}
            came => break came?,
        }
    };
    if came == 0 {
        let unsaid = format!("its supervisor did not answer within {within:?}");
        return Err(io::Error::new(ErrorKind::TimedOut, unsaid));
    }
    // It answers in one write, which a pipe hands on whole.
    let mut said = [0; 4096];
    let length = answer.read(&mut said)?;
    let said = said.get(..length).unwrap_or_default();
    Ok(String::from_utf8_lossy(said).into_owned())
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
