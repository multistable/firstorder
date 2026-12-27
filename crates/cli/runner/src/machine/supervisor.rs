// SPDX-License-Identifier: Apache-2.0
//! The supervisor of an attempt: the first process of each attempt on a machine, which is the built program under another name. It starts the attempt's program, ends it where a launcher asks for that, and writes how it ended, whether or not a runner is there still.
//!
//! **It stands outside what it ends.** It makes a session of its own, so that it has no terminal, and starts the program in a group of its own inside that session. So nothing that the program does to its own group, and nothing that a terminal does to one, stops the supervisor.
//!
//! **It signals one group, which it started itself, and only while the group's number is certain.** The machine gives a number to no other group while the process that leads this one was not collected, so the supervisor learns of the program's end without collecting it, ends what is left of the group, and collects it last. Nothing reads a number from a file.

use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead as _, BufReader, Read as _, Write};
use std::os::unix::process::{CommandExt as _, ExitStatusExt as _};
use std::process::{Child, Command, ExitCode, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use nix::errno::Errno;
use nix::sys::signal::{Signal, killpg};
use nix::unistd::{Pid, setsid};

use super::form::{BEGAN, ENDED, Ending, LONGEST, STARTED, UNSAID, WORDS, WORK, Word};
use super::pause;

/// How often it looks for what is left of the group, with a [`pause`] after each: a second of looking. A process that the machine cannot end in that time is left to it, and one that holds the attempt's output is still seen by the launcher.
const LOOKS: u8 = 100;

/// The variable that a library of macOS puts in the environment of each program that uses it, as this one does. What a launcher was told is the whole environment of an attempt's program, so it goes no further.
const OF_THE_SYSTEM: &str = "__CF_USER_TEXT_ENCODING";

/// Supervises one attempt, in whose folder it is started: `words` are the program and its arguments, `answer` is where it says that the program runs, or why it does not, and `output` is where the program's standard output goes. Its standard error goes where this process's own does. Returns once nothing of the program's group is left, or could be ended.
///
/// The host calls it, where the program is started under the name [`SUPERVISOR`](super::SUPERVISOR).
pub fn supervise(
    words: impl IntoIterator<Item = OsString>,
    answer: &mut dyn Write,
    output: Stdio,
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
    /// The program, which leads its group.
    program: Child,
    /// The number of its group, which is its own.
    group: Pid,
    /// The words, held open to be read and written, so that they have no end.
    words: File,
}

/// Makes the session, and starts the program that `words` are in it, in a group of its own.
///
/// # Errors
///
/// Returns why nothing was started, in a sentence.
fn started(words: impl IntoIterator<Item = OsString>, output: Stdio) -> Result<Started, String> {
    let mut words = words.into_iter();
    let Some(path) = words.next() else {
        return Err("No program was named.".to_owned());
    };
    setsid().map_err(|error| format!("No session could be made: {error}."))?;
    let queue = OpenOptions::new().read(true).write(true).open(WORDS);
    let queue = queue.map_err(|error| format!("`{WORDS}` could not be opened: {error}."))?;
    // Before the start and not after it: where this process goes between the two, the attempt is taken for one that ran, and is never started twice.
    File::create(BEGAN).map_err(|error| format!("`{BEGAN}` could not be made: {error}."))?;
    let program = Command::new(&path)
        .args(words)
        .env_remove(OF_THE_SYSTEM)
        .current_dir(WORK)
        .stdin(Stdio::null())
        .stdout(output)
        .process_group(0)
        .spawn();
    let unstarted = |error: &dyn std::fmt::Display| {
        format!("`{}` could not be started: {error}.", path.display())
    };
    let program = program.map_err(|error| unstarted(&error))?;
    let group = i32::try_from(program.id()).map_err(|error| unstarted(&error))?;
    Ok(Started {
        program,
        group: Pid::from_raw(group),
        words: queue,
    })
}

/// Does what the words ask until the program ended, ends what is left of its group, and writes how it ended.
fn see_out(started: Started) {
    let Started {
        mut program,
        group,
        words,
    } = started;
    let over = AtomicBool::new(false);
    thread::scope(|scope| {
        let heard = thread::Builder::new().spawn_scoped(scope, || hear(&words, group, &over));
        // Where no thread is given, nothing could ask the attempt to end, so it is ended now.
        if heard.is_ok() {
            await_end(group);
        }
        over.store(true, Ordering::Release);
        // What reads the words sees at the next line, whatever that says, that it is over: so it signals nothing once the program is collected.
        let _ = (&words).write_all(b"\n");
    });
    end(group);
    if let Some(ending) = program.wait().ok().and_then(ending) {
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
/// Where the machine cannot tell of that end, it returns at once, and the program is ended with its group: later, no signal could be sent to it with certainty.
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

/// Returns the ending that the machine's `status` says.
fn ending(status: ExitStatus) -> Option<Ending> {
    let exited = status
        .code()
        .map(|code| u8::try_from(code).map(Ending::Exited));
    let signalled = || {
        let number = status.signal();
        number.map(|number| u8::try_from(number).map(Ending::Signalled))
    };
    exited.or_else(signalled)?.ok()
}
