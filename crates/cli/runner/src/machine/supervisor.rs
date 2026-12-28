// SPDX-License-Identifier: Apache-2.0
//! The supervisor of an attempt: the first process of each attempt on a machine, which is the built program under another name. It starts the attempt's program, ends it where a launcher asks for that, and writes how it ended, whether or not a runner is there still.
//!
//! **It stands outside what it ends.** It makes a session of its own, so that it has no terminal, and starts the program in a group of its own inside that session. So nothing that the program does to its own group, and nothing that a terminal does to one, stops the supervisor.
//!
//! **It signals one group, which it started itself, and only while the group's number is certain.** The machine gives a number to no other group while the process that leads this one was not collected, so the supervisor learns of the program's end without collecting it, ends what is left of the group, and collects it last. Nothing reads a number from a file. A launcher asks it to end the group by a word, and ends no process but a supervisor of its own that did not say that the program began, and that the word did not end.
//!
//! **It starts the program by a call that starts that file, or nothing,** as [`start`](super::start) says. That call looks for no file, so a program that is given by a name alone is looked for here.

use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead as _, BufReader, Read as _, Write};
use std::os::fd::{AsRawFd as _, BorrowedFd};
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use nix::errno::Errno;
use nix::fcntl::{FcntlArg, OFlag, fcntl};
use nix::spawn::{PosixSpawnAttr, PosixSpawnFileActions, PosixSpawnFlags, posix_spawn};
use nix::sys::signal::{SigSet, Signal, killpg};
use nix::unistd::{Pid, chdir, fchdir, setsid};

use super::form::{BEGAN, ENDED, Ending, LONGEST, STARTED, UNSAID, WORDS, WORK, Word};
use super::pause;
use super::start::{self, collect, environment};

/// How often it looks for what is left of the group, with a [`pause`] after each: a second of looking. A process that the machine cannot end in that time is left to it, and one that holds the attempt's output is still seen by the launcher.
const LOOKS: u8 = 100;

/// The variable that a library of macOS puts in the environment of each program that uses it, as this one does. What a launcher was told is the whole environment of an attempt's program, so it goes no further.
const OF_THE_SYSTEM: &str = "__CF_USER_TEXT_ENCODING";

/// Supervises one attempt: `words` are the path of the attempt's folder, to which this process goes, the program and its arguments, `answer` is where it says that the program runs, or why it does not, and `output` is where the program's standard output goes. Its standard input and its standard error are this process's own. Returns once nothing of the program's group is left, or could be ended.
///
/// The host calls it, where the program is started under the name [`SUPERVISOR`](super::SUPERVISOR).
pub fn supervise(
    words: impl IntoIterator<Item = OsString>,
    answer: &mut dyn Write,
    output: BorrowedFd<'_>,
) -> ExitCode {
    match started(words, output) {
        Ok(started) => {
            // A launcher that went meanwhile reads nothing, and the attempt runs on without it.
            let _ = answer.write_all(STARTED.as_bytes());
            see_out(started);
            ExitCode::SUCCESS
        }
        Err(why) => {
            let _ = answer.write_all(why.as_bytes());
            ExitCode::FAILURE
        }
    }
}

/// A program that was started, and what its supervisor holds of it.
struct Started {
    /// The number of the program, which leads its group, and so of its group.
    group: Pid,
    /// The words, held open to be read and written, so that they have no end.
    words: File,
}

/// Goes to the attempt's folder, which the first of `words` names, makes the session, and starts the program that the rest are in it, in a group of its own.
///
/// # Errors
///
/// Returns why nothing was started, in a sentence.
fn started(
    words: impl IntoIterator<Item = OsString>,
    output: BorrowedFd<'_>,
) -> Result<Started, String> {
    let words: Vec<_> = words.into_iter().collect();
    let [folder, words @ ..] = words.as_slice() else {
        return Err("No attempt's folder was named.".to_owned());
    };
    let Some(path) = words.first() else {
        return Err("No program was named.".to_owned());
    };
    chdir(folder.as_os_str())
        .map_err(|error| format!("`{}` could not be gone to: {error}.", folder.display()))?;
    setsid().map_err(|error| format!("No session could be made: {error}."))?;
    let queue = OpenOptions::new().read(true).write(true).open(WORDS);
    let queue = queue.map_err(|error| format!("`{WORDS}` could not be opened: {error}."))?;
    // Before the start and not after it: where this process goes between the two, the attempt is taken for one that ran, and is never started twice.
    File::create(BEGAN).map_err(|error| format!("`{BEGAN}` could not be made: {error}."))?;
    let group = spawned(path, words, output)
        .map_err(|error| format!("`{}` could not be started: {error}.", path.display()))?;
    Ok(Started {
        group,
        words: queue,
    })
}

/// Starts the program at `path`, whose words are `words`, in the folder that it works in and in a group of its own, with no signal blocked and none ignored, and returns its number.
///
/// The call that starts it takes no folder, so this process goes there for as long as the call lasts. Where it cannot come back, it writes no ending where the launcher looks for one, and the launcher says that nothing says how the program ended.
///
/// # Errors
///
/// Returns why nothing was started, as the machine says it.
fn spawned(path: &OsStr, words: &[OsString], output: BorrowedFd<'_>) -> io::Result<Pid> {
    let words = start::words(words.iter().map(OsString::as_os_str))?;
    let given = std::env::vars_os().filter(|(name, _)| name != OF_THE_SYSTEM);
    let given = environment(given)?;
    let mut files = PosixSpawnFileActions::init()?;
    files.add_dup2(output.as_raw_fd(), 1)?;
    let mut how = PosixSpawnAttr::init()?;
    let signals = PosixSpawnFlags::POSIX_SPAWN_SETSIGDEF | PosixSpawnFlags::POSIX_SPAWN_SETSIGMASK;
    how.set_flags(PosixSpawnFlags::POSIX_SPAWN_SETPGROUP | signals)?;
    how.set_pgroup(Pid::from_raw(0))?;
    // A program inherits each signal that is blocked or ignored where it was started, so what the runner blocks or ignores would reach the attempt's: a request to end would do nothing. This process ignores one itself, `SIGPIPE`, as each program of its language does.
    how.set_sigmask(&SigSet::empty())?;
    let mut settable = SigSet::all();
    settable.remove(Signal::SIGKILL);
    settable.remove(Signal::SIGSTOP);
    how.set_sigdefault(&settable)?;

    let here = File::open(".")?;
    chdir(WORK)?;
    let program = found(path, |file| posix_spawn(file, &files, &how, &words, &given));
    let _ = fchdir(&here);
    Ok(program?)
}

/// Has `start` start the program at `path`, or, where that is a name alone, the first file of that name in a folder of the `PATH` that `start` can start, and returns what it returned.
///
/// # Errors
///
/// Returns why no file was started: of a name, that the first one that may be run was refused, that each one there may not be run, or that there is none.
fn found(path: &OsStr, start: impl Fn(&Path) -> nix::Result<Pid>) -> nix::Result<Pid> {
    if path.as_bytes().contains(&b'/') {
        return start(Path::new(path));
    }
    let mut why = Errno::ENOENT;
    let folders = std::env::var_os("PATH").unwrap_or_default();
    for folder in std::env::split_paths(&folders) {
        match start(&folder.join(path)) {
            Err(Errno::ENOENT | Errno::ENOTDIR) => {}
            Err(Errno::EACCES) => why = Errno::EACCES,
            started => return started,
        }
    }
    Err(why)
}

/// Does what the words ask until the program ended, ends what is left of its group, and writes how it ended.
fn see_out(started: Started) {
    let Started { group, words } = started;
    let over = AtomicBool::new(false);
    thread::scope(|scope| {
        let heard = thread::Builder::new().spawn_scoped(scope, || hear(&words, group, &over));
        // Where no thread is given, nothing could ask the attempt to end, so it is ended now.
        if heard.is_ok() {
            await_end(group);
        }
        over.store(true, Ordering::Release);
        // What reads the words sees at the next line, whatever that says, that it is over: so it signals nothing once the program is collected. This write is to wake it, and waits for nothing: where something of the group keeps the words full, there is a line to read already, and a write that waited could wait for ever, since nobody reads once that line is read.
        let _ = fcntl(&words, FcntlArg::F_SETFL(OFlag::O_NONBLOCK));
        let _ = (&words).write_all(b"\n");
    });
    end(group);
    if let Some(ending) = collected(group) {
        // Where it cannot be written, nothing says how the program ended, and the launcher says that.
        let _ = write_down(ending);
    }
    // Now the number may be another's, so nothing is sent to it: the machine is only asked.
    until_nobody(group, None, LOOKS);
    // Last, since a launcher takes them for the sign that something of the attempt runs where its output is not what it was.
    drop(words);
}

/// Writes `ending` beside, and puts it in its place in one step.
///
/// The file is made anew, whatever the program left at its path: a link there is taken away, and never written through into another file of the same person.
///
/// # Errors
///
/// Returns why it could not be written.
fn write_down(ending: Ending) -> io::Result<()> {
    let _ = fs::remove_file(UNSAID);
    File::create_new(UNSAID)?.write_all(ending.to_string().as_bytes())?;
    fs::rename(UNSAID, ENDED)
}

/// Reads `words` by the line, and signals `group` as each asks, until a line comes once it is `over`.
fn hear(words: &File, group: Pid, over: &AtomicBool) {
    let mut words = BufReader::new(words);
    loop {
        let mut line = Vec::new();
        // No more than a word needs, so that a line without an end fills no memory.
        let read = (&mut words).take(LONGEST).read_until(b'\n', &mut line);
        if over.load(Ordering::Acquire) || read.is_err() {
            return;
        }
        let signal = match Word::read(&line) {
            Some(Word::Term) => Signal::SIGTERM,
            Some(Word::Kill) => Signal::SIGKILL,
            None => continue,
        };
        // It fails where all of the group ended already, which is what was asked for.
        let _ = killpg(group, signal);
    }
}

/// Returns once the program that leads the group ended, and leaves it to be collected, so that its number, which is its group's, stays its own.
///
/// Where the machine cannot tell of that end, it returns at once, and the program is ended with its group: later, no signal could be sent to it with certainty. An end by a signal that the library has no name for is told as an error, once it came.
#[cfg(target_os = "linux")]
fn await_end(leader: Pid) {
    use nix::sys::wait::{Id, WaitPidFlag, waitid};

    let ended = WaitPidFlag::WEXITED | WaitPidFlag::WNOWAIT;
    while waitid(Id::Pid(leader), ended) == Err(Errno::EINTR) {}
}

/// Returns once the program that leads the group ended, and leaves it to be collected, so that its number, which is its group's, stays its own.
///
/// Where the machine cannot tell of that end, it returns at once, and the program is ended with its group: later, no signal could be sent to it with certainty. That it ended before it was asked about is told in the same way, as an error.
#[cfg(not(target_os = "linux"))]
fn await_end(leader: Pid) {
    use nix::sys::event::{EvFlags, EventFilter, FilterFlag, KEvent, Kqueue};

    let (Ok(queue), Ok(leader)) = (Kqueue::new(), usize::try_from(leader.as_raw())) else {
        return;
    };
    let once = EvFlags::EV_ADD | EvFlags::EV_ONESHOT;
    let exit = FilterFlag::NOTE_EXIT;
    let end = KEvent::new(leader, EventFilter::EVFILT_PROC, once, exit, 0, 0);
    while queue.kevent(&[end], &mut [end], None) == Err(Errno::EINTR) {}
}

/// Ends what is left of `group`, whose leader ended and was not collected.
///
/// Linux ends every process of a group at once, and one that is being started with them, and counts an ended one that was not collected as one that takes a signal: so one signal is enough, and a second would say nothing. On macOS a process that is started at the moment that its group is ended can outlive it, so the group is ended again until the machine finds nobody there but ended ones.
fn end(group: Pid) {
    let looks = if cfg!(target_os = "linux") { 1 } else { LOOKS };
    until_nobody(group, Some(Signal::SIGKILL), looks);
}

/// Sends `signal` to `group`, or only asks for the group where that is nothing, until the machine finds nobody there to take it, and `looks` times at most.
fn until_nobody(group: Pid, signal: Option<Signal>, looks: u8) {
    for _ in 0..looks {
        if killpg(group, signal).is_err() {
            return;
        }
        pause();
    }
}

/// Collects `program`, which ended or is about to, and returns how it ended, or nothing where the machine does not say it.
fn collected(program: Pid) -> Option<Ending> {
    // Before it is collected, after which the machine keeps nothing of it.
    let kept = kept_signal(program);
    let status = match collect(program) {
        // The library has a name for each signal that it says, and none for a real-time one of Linux: where such a one ended the program, it collects the program and says only this.
        Err(Errno::EINVAL) => return kept.map(Ending::Signalled),
        status => status.ok()?,
    };
    if let nix::sys::wait::WaitStatus::Exited(_, code) = status {
        return u8::try_from(code).ok().map(Ending::Exited);
    }
    let nix::sys::wait::WaitStatus::Signaled(_, signal, _) = status else {
        return None;
    };
    u8::try_from(signal as i32).ok().map(Ending::Signalled)
}

/// Returns the number of the signal that ended `program`, as Linux keeps it in the file `stat` of a process that was not collected, or nothing where no signal ended it, or where the machine keeps no such file, as macOS, which has no signal without a name.
fn kept_signal(program: Pid) -> Option<u8> {
    let kept = fs::read(format!("/proc/{program}/stat")).ok()?;
    let kept = String::from_utf8_lossy(&kept);
    // The second field is the file's name in brackets, with any byte in it, so the fields are counted from its end: the 52nd is how the process ended, as a wait says it, whose low seven bits are the signal.
    let (_, fields) = kept.rsplit_once(')')?;
    let ended: u32 = fields.split_ascii_whitespace().nth(49)?.parse().ok()?;
    u8::try_from(ended & 0x7f)
        .ok()
        .filter(|signal| *signal != 0)
}
