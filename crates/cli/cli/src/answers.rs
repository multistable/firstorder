// SPDX-License-Identifier: Apache-2.0
//! The answer to a line of words: the command of the list that the line names, run; the listing of the group (of commands) that it names, or of the program where it names nothing, as [`listing`] reads it from the list; or the refusal that says what to run instead. Nothing here names a command but `describe`, which a refusal offers: every other is read from the list.

use std::ffi::OsString;
use std::io::{BufRead, ErrorKind, Write};

use client::{Stop, Transport};
use serde::Serialize;
use serde_json::{Map, Value};
use wire::{Code, Envelope, NextAction, Refusal, Saying, Time};

use crate::card::Keys;
use crate::cases::Rules;
use crate::commands::{COMMANDS, Command};
use crate::database::Addresses;
use crate::describe::{self, describe, offered};
use crate::org::operate::Operate;
use crate::policy::Judgements;
use crate::pool::run::RunPool;
use crate::read::DevRead;
use crate::read::guards::DevGuards;
use crate::replay::DevReplay;
use crate::serve::Serve;
use crate::serving::smoke::Pace;
use crate::serving::up::Start;
use crate::words::{Form, Given, Unread, asks_help, reading};

mod listing;
pub(crate) mod search;
mod unsent;

pub(crate) use listing::{group_of, holds, program};
pub(crate) use search::nearest;
pub(crate) use unsent::Unsent;

/// The program's name, as a caller types it: each command's line opens with it, as [`Command::line`] gives it.
pub(crate) const PROGRAM: &str = "firstorder";

/// The variable of the program's environment that says which log lines the program writes on standard error, beside its answer on standard output. Its reader is the host's one logger; what a caller sets it to is said in `.agents/skills/writing-clis/references/the-answer.md`.
pub const LOG_VARIABLE: &str = "FIRSTORDER_LOG";

/// The parts of the program that the commands are answered with, which its host makes once. A part enters here with the first command that needs it.
#[derive(Clone, Copy)]
pub struct Program<'a> {
    /// The program's version.
    pub version: &'static str,
    /// What answers the cases of `dev cases`.
    pub rules: &'a dyn Rules,
    /// What judges the policy that `policy check` and `org create` read.
    pub judgements: &'a dyn Judgements,
    /// What names and reads the database that a command opens.
    pub database: &'a dyn Addresses,
    /// What serves.
    pub serve: &'a dyn Serve,
    /// What `up` brings up and serves.
    pub up: &'a dyn Start,
    /// What runs a pool's runner (of a pool), for `pool run`.
    pub pool: &'a dyn RunPool,
    /// What `dev read` asks for the pulls that it names.
    pub dev_read: &'a dyn DevRead,
    /// What `dev guards` asks what guards the repositories that it names.
    pub dev_guards: &'a dyn DevGuards,
    /// What `dev replay` replays each organisation's log with.
    pub dev_replay: &'a dyn DevReplay,
    /// What the commands of organisations work on a database with.
    pub operate: &'a dyn Operate,
    /// What carries the calls to the server, of the card commands, of those that read, of `smoke` and of `doctor`.
    pub transport: &'a dyn Transport,
    /// What makes the keys of the card commands and of `smoke`.
    pub keys: &'a dyn Keys,
    /// What tells `smoke` the time between its calls, and that the program is asked to end.
    pub pace: &'a dyn Pace,
    /// The clock by which `doctor` and `dev guards` each say when they looked.
    pub now: fn() -> Time,
}

/// What a command answers a line with: the line to write, and the status to exit with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Answer {
    /// The envelope, as one line of JSON.
    pub(crate) line: String,
    /// The status to exit with, which the envelope's code gives.
    exit: u8,
}

impl Answer {
    /// Returns the answer that `envelope` writes.
    ///
    /// # Errors
    ///
    /// Where the envelope cannot be written as JSON.
    pub(crate) fn of<R: Serialize>(envelope: &Envelope<R>) -> std::io::Result<Self> {
        Ok(Self {
            line: serde_json::to_string(envelope)?,
            exit: envelope.exit(),
        })
    }
}

/// Answers the `words` that follow the program's name with the parts of `program`: writes to `output` each line that the command says before its answer and then its answer, one line each, and returns the status to exit with.
///
/// `dev cases` reads its cases from `input`. A caller that closed the output has read all that it wants, so that is no error.
///
/// [`takes`] reads a line as this does, with no part of the program, and shows it; the command line's tests make their `Program` once, of the stand-ins that the crate hands up under its feature `testing`.
///
/// # Errors
///
/// Where `output` cannot be written to for any other reason.
pub fn run(
    program: &Program<'_>,
    words: &[OsString],
    mut input: impl BufRead,
    output: &mut impl Write,
) -> std::io::Result<u8> {
    let mut unwritten = None;
    let answer = answered(
        COMMANDS,
        program,
        words,
        &mut input,
        &mut sayer(output, &mut unwritten),
    )?;
    if let Some(error) = unwritten {
        return Err(error);
    }
    written(&answer.line, answer.exit, output)
}

/// Returns whether the program takes `words`, those that follow its name: the words of a command of the list, and after them what that command takes, as [`run`] reads them, or `--help`, whatever else the line gives, but where it is a flag's value; or no word, or a group's words, and after them at most `--detail full`, or `--help`. `--help` after a group's words, or after none, answers the listing, whatever else the line gives from its first flag on, but where it is the value of `--detail`, and a line whose words before that flag name neither a command nor a group is refused with the closest commands. A line that it takes may still be refused, as a folder that holds no policy is.
///
/// # Examples
///
/// ```
/// let words = |line: &str| line.split_whitespace().map(Into::into).collect::<Vec<_>>();
/// assert!(firstorder_cli::takes(&words("")));
/// assert!(firstorder_cli::takes(&words("card --detail full")));
/// assert!(!firstorder_cli::takes(&words("card --detail more")));
/// assert!(firstorder_cli::takes(&words("policy check policy")));
/// assert!(!firstorder_cli::takes(&words("policy check")));
/// assert!(firstorder_cli::takes(&words("serve --part front --listen 127.0.0.1:0 --signing-key key.pem")));
/// assert!(firstorder_cli::takes(&words("serve --part engine --order-signing-key key.pem")));
/// assert!(!firstorder_cli::takes(&words("serve --listen 127.0.0.1:0")));
/// assert!(firstorder_cli::takes(&words("dev read multistable/firstorder#12")));
/// assert!(!firstorder_cli::takes(&words("dev read")));
/// assert!(firstorder_cli::takes(&words("dev read --help")));
/// assert!(firstorder_cli::takes(&words("describe dev read")));
/// assert!(!firstorder_cli::takes(&words("describe dev")));
/// assert!(!firstorder_cli::takes(&words("serve --part front --listen nowhere --signing-key key.pem")));
/// ```
#[must_use]
pub fn takes(words: &[OsString]) -> bool {
    taken(COMMANDS, words)
}

/// Returns the answer of the command of `list` that `words` name, run with the parts of `program`, what its form read of the words after its own, `input`, and `say`, which writes a line that it says before its answer; or, where the command's form does not take the words after its own, the refusal that says why, before the command runs; or, where `--help` stands among them, what `describe` answers of the command, which does not run; or, where they name no command but a group of `list`, or nothing, its listing; or, where they name neither, the refusal that points at the program's listing, with the closest commands.
///
/// # Errors
///
/// Where `input` cannot be read, or an answer cannot be written as JSON.
pub(crate) fn answered(
    list: &[Command],
    program: &Program<'_>,
    words: &[OsString],
    input: &mut dyn BufRead,
    say: &mut dyn FnMut(&Saying) -> bool,
) -> std::io::Result<Answer> {
    if let Some(command) = helped(list, words) {
        return Answer::of(&describe::answer(program.version, list, Some(&command)));
    }
    match named(list, words) {
        Some((command, rest)) => match reading(&command.form, rest) {
            Ok(given) => (command.run)(program, &given, input, say),
            Err(unread) => Answer::of(&misread::<()>(&command, &unread)),
        },
        None => match listing::asked(list, words) {
            Some(asked) => Answer::of(&listing::answer(list, &asked)),
            None => Answer::of(&unnamed(list, words)),
        },
    }
}

/// Returns whether `list` takes `words`, as [`takes`] says of the program's own list: the form of the command that they name takes the words after its own, or they ask for a listing whose form takes the words after its group's.
pub(crate) fn taken(list: &[Command], words: &[OsString]) -> bool {
    helped(list, words).is_some()
        || match named(list, words) {
            Some((command, rest)) => reading(&command.form, rest).is_ok(),
            None => listing::asked(list, words).is_some_and(|asked| listing::takes(&asked)),
        }
}

/// Returns the command of `list` whose words open `words` and that `--help` after them asks about, whatever else the line gives it: none where none is asked about.
fn helped(list: &[Command], words: &[OsString]) -> Option<Command> {
    opening(list, words)
        .filter(|(command, rest)| asks_help(&command.form, rest))
        .map(|(command, _)| command)
}

/// Returns the command of `list` whose words open the line `words`, and the words after its own: one at most, since no two commands' words open one another.
fn opening<'a>(list: &[Command], words: &'a [OsString]) -> Option<(Command, &'a [OsString])> {
    list.iter()
        .find_map(|command| Some((*command, after(command, words)?)))
}

/// Returns the command of `list` that `words` name, and the words after its own: the one whose words open the line; none where none does, or where the command takes nothing after its words and the line gives it more, which is then no command's line.
fn named<'a>(list: &[Command], words: &'a [OsString]) -> Option<(Command, &'a [OsString])> {
    let (command, rest) = opening(list, words)?;
    (rest.is_empty() || !command.form.takes_nothing()).then_some((command, rest))
}

/// Returns the words of `line` after those of `command`, where the line opens with them.
fn after<'a>(command: &Command, line: &'a [OsString]) -> Option<&'a [OsString]> {
    let own: Vec<&str> = command.words.split(' ').collect();
    let (opening, rest) = line.split_at_checked(own.len())?;
    (opening == own.as_slice()).then_some(rest)
}

/// Writes `line` and its newline to `output`, and returns `exit`.
fn written(line: &str, exit: u8, output: &mut impl Write) -> std::io::Result<u8> {
    let line = format!("{line}\n");
    let written = output
        .write_all(line.as_bytes())
        .and_then(|()| output.flush());
    match written {
        Err(error) if error.kind() != ErrorKind::BrokenPipe => Err(error),
        Ok(()) | Err(_) => Ok(exit),
    }
}

/// Returns what writes each line that a command says before its answer to `output`, and answers whether it went out: a reader that went away is no fault, and the line counts as gone out. It keeps the first failure of any other kind in `unwritten`, which the command ends with.
fn sayer<'a, W: Write>(
    output: &'a mut W,
    unwritten: &'a mut Option<std::io::Error>,
) -> impl FnMut(&Saying) -> bool + 'a {
    move |saying| match said(saying, output) {
        Ok(()) => true,
        Err(error) => {
            unwritten.get_or_insert(error);
            false
        }
    }
}

/// Writes the line `saying`, which a command says before its answer, and its newline to `output`, as [`written`] writes the answer: a reader that went away is no fault.
fn said(saying: &Saying, output: &mut impl Write) -> std::io::Result<()> {
    written(&serde_json::to_string(saying)?, 0, output).map(|_| ())
}

/// Returns the refusal of the line `words`, which names no command of `list` and no group, whose fix points at the program's listing, which it offers to run before `describe`, and whose details give the commands closest to the line under `closest`, best first. None of them is offered to run: a caller takes a guess that it is offered for a confirmation.
fn unnamed(list: &[Command], words: &[OsString]) -> Envelope<()> {
    let line: Vec<&str> = words.iter().filter_map(|word| word.to_str()).collect();
    let close = nearest(list, &line);
    Envelope::refused(
        PROGRAM,
        Refusal::new(
            Code::Usage,
            "This line names no command and no group of commands, or gives a command more than it takes.",
        )
        .with_details(Map::from_iter([("closest".to_owned(), Value::from(close))])),
        &format!(
            "Give the words of a command, as `{PROGRAM}` lists them group by group, and what it takes."
        ),
        vec![listing::program(), describe()],
    )
}

/// Returns the envelope of `command`, which asked the server by a call for what the line that gave `given` says, as the server answered it: `result`, with what `next` makes of it to run next; or the refusal whole, as the server wrote it, with what [`offered`] offers, the same line among it. It prints the arguments of the line as [`Command::args`] gives them. It is the one ending of a leaf that calls the server and names no one card, but for `doctor`, which judges what more than one call found; a leaf that reads or writes one card ends by `called`, in `card.rs`, whose refusals may send the caller to the card.
pub(crate) fn ended<R, N: IntoIterator<Item = NextAction>>(
    command: &Command,
    given: &Given<'_>,
    result: Result<R, Box<Stop>>,
    next: impl FnOnce(&R) -> N,
) -> Envelope<R> {
    let line = command.line();
    let answered = match result {
        Ok(result) => {
            let next = next(&result).into_iter().collect();
            Envelope::answered(&line, result, next)
        }
        Err(stop) => {
            let Stop { refusal, fix } = *stop;
            let next = offered(&refusal, Some(command.again(given)));
            Envelope::passed(&line, refusal, fix, next)
        }
    };
    answered.with_args(command.args(given))
}

/// Returns the refusal of the words after `command`'s own that its form does not take, as `unread` says why, whose details give its facts, and whose fix names the command and says what to give it in their place. Nothing is offered to run but `describe`, after the listing that names the commands where the words should name one. It is the one usage refusal of a command's words: the program gives it before the command runs, and a leaf gives it too where what its form read does not hold what the form says, which the reader refused already: a count of words by place, a required flag, one flag of an either, all of those that go together, no flag that another's value bars, a value of a choice or a word not written as it must be.
pub(crate) fn misread<R>(command: &Command, unread: &Unread) -> Envelope<R> {
    unread_by(
        &command.line(),
        command.words,
        command.given,
        &command.form,
        unread,
    )
}

/// Returns the refusal of the words after `words`, of the line `line`, that `form` does not take, as `unread` says why, as [`misread`] gives it of a command: `given` says what the form takes, as a command's `given` does. The fix of a flag that the form does not take names each flag of the form, and `--help` after them where it is among the closest, and there alone, and then says how a word by place that opens with `--` is given, where the form says it. A listing's words are refused by it too.
pub(crate) fn unread_by<R>(
    line: &str,
    words: &str,
    given: &str,
    form: &Form,
    unread: &Unread,
) -> Envelope<R> {
    let mut next = vec![describe()];
    let fix = match unread {
        Unread::NotText | Unread::Places(_) => format!("Give `{words}` {given}."),
        Unread::Group(group) => {
            next.insert(0, listing::of(group));
            format!("Give `{words}` one command of the group, as `{PROGRAM} {group}` lists them.")
        }
        Unread::NoSuchCommand(_) => {
            next.insert(0, listing::program());
            format!(
                "Give `{words}` the words of a command, as `{PROGRAM}` lists them group by group."
            )
        }
        Unread::NoSuchFlag { given: _, closest } => {
            let own = || form.flags.iter().map(|flag| flag.name);
            // The one flag among the closest that the form does not hold is `--help`.
            let help = closest
                .iter()
                .copied()
                .filter(|close| own().all(|name| name != *close));
            let flags: Vec<String> = own().chain(help).map(|name| format!("`{name}`")).collect();
            let only = match flags.split_last() {
                None => format!("Give `{words}` no flag: it takes nothing but its words {given}"),
                Some((last, [])) => format!("Give `{words}` no flag but {last}"),
                Some((last, others)) => {
                    format!("Give `{words}` no flag but {} or {last}", others.join(", "))
                }
            };
            match form.places.dashed() {
                Some(dashed) => format!("{only}; {dashed}."),
                None => format!("{only}."),
            }
        }
        Unread::Joined { flag, alone: false } => {
            format!("Give `{words}` `{flag}` and then its value, as the next word.")
        }
        Unread::Joined { flag, alone: true } => {
            format!("Give `{words}` `{flag}` alone, with no value.")
        }
        Unread::Twice(flag) => format!("Give `{words}` `{flag}` once."),
        Unread::NoValue(flag) => format!("Give `{words}` a value after `{flag}`."),
        Unread::NotOneOf { what, valid: _ } => format!(
            "Give `{words}` one of the values of `{what}` that the refusal's details list under `valid`."
        ),
        Unread::NotWritten {
            what,
            written,
            found,
        } => {
            let found = found.map_or_else(String::new, |found| format!(", {found}"));
            format!("Give `{words}` each `{what}` written `{written}`{found}.")
        }
        Unread::Missing(flag) => format!("Give `{words}` `{flag}` and its value."),
        Unread::NoneOf {
            flag,
            valid: _,
            instead,
        } => format!(
            "Give `{words}` `{flag}` and one of the values that the refusal's details list under `valid`, or {instead}."
        ),
        Unread::Neither(either) | Unread::Both(either) => format!(
            "Give `{words}` either `{}` or `{}`, with its value, and not both.",
            either.one, either.other
        ),
        Unread::Apart(one, other) => {
            format!("Give `{words}` both `{one}` and `{other}`, each with its value, or neither.")
        }
        Unread::Barred { flag, other, value } => {
            format!(
                "Give `{words}` `{other} {value}` with no `{flag}`, or `{flag}` with no `{other} {value}`."
            )
        }
    };
    let details = unread.details();
    let refusal = Refusal::new(Code::Usage, &unread.message(words));
    let refusal = if details.is_empty() {
        refusal
    } else {
        refusal.with_details(details)
    };
    Envelope::refused(line, refusal, &fix, next)
}

#[cfg(test)]
mod tests;
