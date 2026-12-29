// SPDX-License-Identifier: Apache-2.0
//! Runs a tool for no longer than its limit, keeps all that it prints, and tells a tool that judged from one that could not.
//!
//! The last is from <https://github.com/multistable/munus> at 5ab447bd31afb14566779abdb615758c324d802e, by The munus Authors.
//!
//! What judges a change is this repository, so a check does not see the variables by which cargo, Rust or git would be told otherwise from outside.

use std::ffi::OsStr;
use std::fmt::Display;
use std::fs::{self, DirBuilder, File};
use std::io;
use std::os::unix::fs::DirBuilderExt as _;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::{Mutex, PoisonError, mpsc};
use std::time::Duration;

use nix::errno::Errno;
use nix::sys::signal::{Signal, kill, killpg};
use nix::unistd::Pid;
use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::iterator::Signals;

use crate::finding::Failure;

mod asked;
mod containers;

pub(crate) use asked::{Unanswered, asked, asked_with};
pub(crate) use containers::{contained, released};

/// The folder that holds what each command printed, from the repository's root.
const LOGS: &str = "target/xtask";

/// How the variables open that tell cargo, rustup, Rust, its lints or its tests what to do.
const TOLD: [&str; 4] = ["CARGO", "CLIPPY", "NEXTEST", "RUST"];

/// How those of them open that say where things are, how they are fetched or how many run at once, and so change no verdict. The linker of a target is one more.
const KEPT: [&str; 8] = [
    "CARGO_BUILD_JOBS",
    "CARGO_HOME",
    "CARGO_HTTP_",
    "CARGO_INCREMENTAL",
    "CARGO_NET_",
    "CARGO_REGISTRIES_",
    "RUSTUP_DIST_",
    "RUSTUP_HOME",
];

/// The variables by which git names another repository than the one it stands in, as it does for its hooks.
const ELSEWHERE: [&str; 5] = [
    "GIT_COMMON_DIR",
    "GIT_DIR",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_WORK_TREE",
];

/// The variables that, where they are empty, undo what a person's own cargo settings say.
const PLAIN: [&str; 3] = ["RUSTC_WRAPPER", "RUSTDOCFLAGS", "RUSTFLAGS"];

/// The process groups of the checks that run now.
static GROUPS: Mutex<Vec<Pid>> = Mutex::new(Vec::new());

/// The folders that this run made, which go with it.
static FOLDERS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// How a command that started came to its end.
pub(crate) enum Ran {
    /// It was content, which its exit alone says.
    Content,
    /// It was not content, and printed this.
    Printed(Printed),
    /// It ran for its limit, in seconds, and was stopped. The last lines that it printed.
    Stopped(u64, String),
}

/// What stands in what a command printed for a secret that it was given.
const MASK: &str = "***";

/// How many lines of each stream a stopped command shows.
const LAST: usize = 3;

/// How many characters of each line a stopped command shows.
const WIDE: usize = 200;

/// What a command that was not content printed.
pub(crate) struct Printed {
    /// Its standard output.
    pub(crate) stdout: String,
    /// Its standard error.
    pub(crate) stderr: String,
    /// The failure that it is, unless what it printed names a fault.
    pub(crate) unread: Failure,
    /// Its exit code, where it exited rather than being ended by a signal.
    pub(crate) code: Option<i32>,
}

/// Returns the file that holds all that the command `name` printed, from the root.
pub(crate) fn log(name: &str) -> String {
    format!("{LOGS}/{}.log", name.replace('/', "-"))
}

/// Runs `command` from `root`, with the programs of `path`, no colour, no line broken for its length and no input, for `limit` seconds at most, and keeps all that it prints in the log of `name`. The program `xtask` is `own`, the file that this tool was started from.
///
/// Returns how it came to its end, and the failure of one that could not start.
pub(crate) fn run(
    place: (&Path, &OsStr, &Path),
    name: &str,
    command: &str,
    limit: Option<u64>,
) -> Result<Ran, Failure> {
    run_with(place, name, (command, &[], &[]), limit)
}

/// Runs `command` as `run` does, with the variables `given` too; and with each of `hidden` masked in what it printed, as all that this tool says of it reads that, but in its log, which keeps what it wrote.
pub(crate) fn run_with(
    (root, path, own): (&Path, &OsStr, &Path),
    name: &str,
    (command, given, hidden): (&str, &[(&str, &str)], &[&str]),
    limit: Option<u64>,
) -> Result<Ran, Failure> {
    let mut words = command.split_whitespace();
    let program = words.next().unwrap_or_default();
    let own = (program == "xtask").then_some(own);
    let mut tool = Command::new(own.unwrap_or(Path::new(program)));
    inside(&mut tool, root);
    tool.args(words)
        .current_dir(root)
        .env("PATH", path)
        .envs([("NO_COLOR", "1"), ("CARGO_TERM_COLOR", "never")])
        // Nextest prints JSON only where it is asked for by this name too.
        .env("NEXTEST_EXPERIMENTAL_LIBTEST_JSON", "1")
        .env("COLUMNS", "1000")
        .env_remove("FORCE_COLOR")
        .envs(given.iter().copied())
        .stdin(Stdio::null());
    let log = log(name);
    let streams = ["out", "err"].map(|stream| root.join(&log).with_extension(stream));
    let status = ended(&mut tool, &streams, limit, (program, &log));
    let [stdout, stderr] = streams.map(|stream| {
        // The run's own file, which `ended` made, or failed and says so below.
        let bytes = fs::read(&stream).unwrap_or_default();
        let _ = fs::remove_file(stream);
        String::from_utf8_lossy(&bytes).into_owned()
    });
    let status = status?;
    let end = status.map_or_else(
        || "stopped at its limit".to_owned(),
        |status| status.to_string(),
    );
    let all = format!("$ {command}\n{stdout}\n{stderr}\n{end}\n");
    let kept = fs::create_dir_all(root.join(LOGS)).and_then(|()| fs::write(root.join(&log), all));
    kept.map_err(|error| unheld(&format!("the log `{log}`"), &error))?;
    let [stdout, stderr] = [stdout, stderr].map(|text| masked(text, hidden));
    let Some(status) = status else {
        // Cargo prints its report as JSON, and what a person reads beside it.
        let last = |text: &str| {
            let read = |line: &&str| !line.trim().is_empty() && !line.starts_with('{');
            let mut lines: Vec<String> = text
                .lines()
                .filter(read)
                .map(|line| line.chars().take(WIDE).collect())
                .collect();
            lines.drain(..lines.len().saturating_sub(LAST));
            lines.join(" / ")
        };
        let lasts = [last(&stdout), last(&stderr)];
        let last: Vec<&String> = lasts.iter().filter(|last| !last.is_empty()).collect();
        let last = last
            .iter()
            .map(|last| last.as_str())
            .collect::<Vec<_>>()
            .join(" | ");
        return Ok(Ran::Stopped(limit.unwrap_or_default(), last));
    };
    if status.success() {
        return Ok(Ran::Content);
    }
    let mut lines = stdout.lines().chain(stderr.lines());
    let last = lines
        .rfind(|line| !line.trim().is_empty())
        .unwrap_or_default();
    let ended = format!("`{command}` ended with {status}, and named no fault that can be read");
    let unread = Failure::new(
        program,
        &format!("{ended}. Its last line: {last}"),
        &format!("read `{log}`, which holds all that it printed, and correct what stops it"),
    );
    Ok(Ran::Printed(Printed {
        stdout,
        stderr,
        unread,
        code: status.code(),
    }))
}

/// Returns `text` with [`MASK`] in the place of each of `hidden`.
fn masked(text: String, hidden: &[&str]) -> String {
    let secrets = hidden.iter().filter(|secret| !secret.is_empty());
    secrets.fold(text, |text, secret| text.replace(secret, MASK))
}

/// Takes from `tool` each variable by which its verdict could be another outside this repository, and gives cargo the checkout's own folder to build in: in one that checkouts share, cargo takes a file of this one for the file of another that it has judged.
pub(crate) fn inside(tool: &mut Command, root: &Path) {
    let opens = |name: &str, all: &[&str]| all.iter().any(|opening| name.starts_with(opening));
    for (name, _) in std::env::vars_os() {
        let name = name.to_string_lossy();
        let links = name.starts_with("CARGO_TARGET_") && name.ends_with("_LINKER");
        let kept = links || opens(&name, &KEPT);
        if opens(&name, &TOLD) && !kept || ELSEWHERE.contains(&&*name) {
            tool.env_remove(&*name);
        }
    }
    tool.envs(PLAIN.map(|name| (name, "")))
        .env("CARGO_TARGET_DIR", root.join("target"));
}

/// A folder of this run's own, `target/xtask/<kind>-<process>`, which nobody else can open. It goes when it is dropped, or where this program is told to end; and those of runs that were killed go as one of their kind is made.
pub(crate) struct Scratch {
    /// Its path from the root.
    pub(crate) own: String,
    /// Its whole path.
    whole: PathBuf,
}

impl Scratch {
    /// Makes the folder of `kind` at `root`.
    pub(crate) fn new(root: &Path, kind: &str) -> io::Result<Self> {
        let own = format!("{LOGS}/{kind}-{}", std::process::id());
        let whole = root.join(&own);
        fs::create_dir_all(root.join(LOGS))?;
        for run in fs::read_dir(root.join(LOGS))? {
            let run = run?;
            let name = run.file_name();
            let process = name.to_str().and_then(|name| {
                let (of, number) = name.rsplit_once('-')?;
                (of == kind).then(|| number.parse::<i32>().ok())?
            });
            // A folder of this very number is of a process that had it before.
            let is_over = |process| {
                whole == run.path() || kill(Pid::from_raw(process), None) == Err(Errno::ESRCH)
            };
            if process.is_some_and(is_over) {
                fs::remove_dir_all(run.path())?;
            }
        }
        held(whole.clone());
        // It is made new, or this fails: nobody could have put one there for it.
        DirBuilder::new().mode(0o700).create(&whole)?;
        Ok(Self { own, whole })
    }

    /// Returns its whole path.
    pub(crate) fn path(&self) -> &Path {
        &self.whole
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.whole);
    }
}

/// Returns the failure of a run that cannot make or write `what`, or take its lock, in the folder `target/xtask`, as the machine's `error` says.
pub(crate) fn unheld(what: &str, error: &io::Error) -> Failure {
    let why = format!("`{LOGS}` cannot hold {what}: {error}");
    let fix = format!("make `{LOGS}` a folder that can be written to");
    Failure::new("xtask", &why, &fix)
}

/// Returns the failure of a run that cannot read the file or the folder `path`, from the root, as the machine's `error` says. Each check takes it where a read failed, so that one fault has one sentence and one fix: the file may be right, so nobody is told to correct it. A file that was read for its text and is no UTF-8 text is wrong itself: it is said here too, in a sentence of its own, and there the fix is to correct the file. One that is text and is not of its form is [`malformed`]'s, and one that is not there is the check's own to word, where it has a better fix for it. What the run cannot make or write in its own folder is [`unheld`]'s.
pub(crate) fn unreadable(path: &str, error: &io::Error) -> Failure {
    // It is what a read of text answers for bytes that are none, and no error of the machine's.
    if error.kind() == io::ErrorKind::InvalidData {
        let why = format!("`{path}` is no UTF-8 text");
        return Failure::new("xtask", &why, CORRECT);
    }
    let why = format!("`{path}` cannot be read: {error}");
    Failure::new("xtask", &why, "see that it can be read")
}

/// What to do about a file that is wrong itself, where the check that reads it has no better words of its own.
pub(crate) const CORRECT: &str = "correct the file";

/// Returns the failure of a run that read the file `path`, from the root, and found it not of its form, as the parser's `error` says. Here the file itself is wrong, so `fix` is to correct it, in the words of the check that reads it: where the file's form is said, or whom to ask.
pub(crate) fn malformed(path: &str, error: &dyn Display, fix: &str) -> Failure {
    Failure::new(
        "xtask",
        &format!("`{path}` is not of its form: {error}"),
        fix,
    )
}

/// Runs git at `at` with `words`, in the C locale, as the tool runs git everywhere, and returns what it printed, or what it said where it failed.
pub(crate) fn git(at: &Path, words: &[&str]) -> Result<Vec<u8>, String> {
    let mut git = Command::new("git");
    inside(&mut git, at);
    let said = git.env("LC_ALL", "C").args(words).current_dir(at).output();
    let said = said.map_err(|error| error.to_string())?;
    let why = || String::from_utf8_lossy(&said.stderr).trim().to_owned();
    if said.status.success() {
        Ok(said.stdout.clone())
    } else {
        Err(why())
    }
}

/// Takes `folder` away where this program is told to end.
fn held(folder: PathBuf) {
    let mut folders = FOLDERS.lock().unwrap_or_else(PoisonError::into_inner);
    folders.push(folder);
}

/// Ends every check that runs, with all that it started, once this program is told to end, and then ends as it was told to.
///
/// Returns the failure of a system that lets no signal be waited for.
pub(crate) fn end_with_this() -> Result<(), Failure> {
    let signals = Signals::new([SIGHUP, SIGINT, SIGTERM]);
    let mut signals = signals.map_err(|error| {
        let why = format!("it cannot wait for a signal: {error}");
        Failure::new("xtask", &why, "run it where a program may handle signals")
    })?;
    std::thread::spawn(move || {
        for signal in signals.forever() {
            // Held to the end, so that no other check starts.
            let groups = GROUPS.lock().unwrap_or_else(PoisonError::into_inner);
            at_once(&groups, |&group| end(group));
            containers::removed();
            let folders = FOLDERS.lock().unwrap_or_else(PoisonError::into_inner);
            for folder in folders.iter() {
                // What is written there meanwhile can stop it, a few times.
                let mut tries = 0..100;
                while folder.exists() && fs::remove_dir_all(folder).is_err() {
                    if tries.next().is_none() {
                        left(folder);
                    }
                    std::thread::yield_now();
                }
            }
            let _ = signal_hook::low_level::emulate_default_handler(signal);
        }
    });
    Ok(())
}

/// Says that `folder` could not be taken away, and ends with the exit of a run that could not judge.
#[expect(
    clippy::print_stderr,
    clippy::exit,
    reason = "a run that is told to end, and cannot, says so on its own"
)]
fn left(folder: &Path) -> ! {
    let fix = format!("take it away by hand: `rm -rf {}`", folder.display());
    let what = format!(
        "it was told to end, and cannot take away `{}`",
        folder.display()
    );
    eprintln!(
        "{}",
        Failure::new("xtask", &what, &fix).print(crate::finding::Form::Text)
    );
    std::process::exit(2);
}

/// Ends the process group: it is asked to end, so that a program in it can end what it started in groups of their own, and is ended where it has not within 2 seconds.
fn end(group: Pid) -> Result<(), Errno> {
    let mut asked = killpg(group, Signal::SIGTERM);
    for _ in 0..100 {
        if asked == Err(Errno::ESRCH) {
            return Ok(());
        }
        #[expect(
            clippy::disallowed_methods,
            reason = "the end of another's process sends no event; waited for 2 s at most"
        )]
        std::thread::sleep(Duration::from_millis(20));
        asked = killpg(group, None);
    }
    match killpg(group, Signal::SIGKILL) {
        Err(Errno::ESRCH) => Ok(()),
        ended => ended,
    }
}

/// Starts `tool`, the program `program`, as the first of a process group of its own, and waits for it to end for `limit` seconds at most. Returns how it ended, or nothing where it ran for its limit, and then the whole group is ended, since a tool starts others.
///
/// Each stream goes to its file, and no pipe: a program that outlives the tool would hold a pipe open, and its end would be waited for without end.
fn ended(
    tool: &mut Command,
    [out, err]: &[PathBuf; 2],
    limit: Option<u64>,
    (program, log): (&str, &str),
) -> Result<Option<ExitStatus>, Failure> {
    let unkept = |error: io::Error| unheld(&format!("the log `{log}`"), &error);
    let kept = |stream: &PathBuf| {
        let made = stream.parent().map_or(Ok(()), fs::create_dir_all);
        made.and_then(|()| File::create(stream)).map_err(unkept)
    };
    let tool = tool.stdout(kept(out)?).stderr(kept(err)?).process_group(0);
    let unstarted = |error: &dyn std::fmt::Display| {
        let fix = format!("install `{program}`, and put it on `PATH`");
        Failure::new(program, &format!("it did not start: {error}"), &fix)
    };
    // No signal is answered between the start of a check and its being listed.
    let mut groups = GROUPS.lock().unwrap_or_else(PoisonError::into_inner);
    let mut child = tool.spawn().map_err(|error| unstarted(&error))?;
    let group = i32::try_from(child.id()).map_err(|error| unstarted(&error))?;
    let group = Pid::from_raw(group);
    groups.push(group);
    drop(groups);
    let unlisted = move || {
        let mut groups = GROUPS.lock().unwrap_or_else(PoisonError::into_inner);
        groups.retain(|&one| one != group);
    };
    let lost = |error: &dyn std::fmt::Display| {
        let fix = format!("read `{log}`, and end what is left of it by hand");
        Failure::new(
            program,
            &format!("it could not be waited for, or stopped: {error}"),
            &fix,
        )
    };
    let (end_of, wait) = mpsc::channel();
    std::thread::spawn(move || {
        let status = child.wait();
        unlisted();
        end_of.send(status)
    });
    let Some(limit) = limit else {
        let status = wait.recv().map_err(|error| lost(&error))?;
        return status.map(Some).map_err(|error| lost(&error));
    };
    if let Ok(status) = wait.recv_timeout(Duration::from_secs(limit)) {
        return status.map(Some).map_err(|error| lost(&error));
    }
    end(group).map_err(|error| lost(&error))?;
    let status = wait.recv().map_err(|error| lost(&error))?;
    status.map(|_| None).map_err(|error| lost(&error))
}

/// Does `work` for each of `all`, all at once, and returns what each came to, in their order.
pub(crate) fn at_once<T: Sync, R: Send>(all: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    std::thread::scope(|threads| {
        let work = &work;
        let run = |one| threads.spawn(move || work(one));
        let running: Vec<_> = all.iter().map(run).collect();
        let ended = running.into_iter().map(std::thread::ScopedJoinHandle::join);
        ended
            .map(|one| one.unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
            .collect()
    })
}
