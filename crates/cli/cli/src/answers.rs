// SPDX-License-Identifier: Apache-2.0
//! The answer to a line of words: the command of the list that the line names, run, or the refusal that says what to run instead. Nothing here names a command but `describe`, which a refusal offers: every other is read from the list.

use std::ffi::OsString;
use std::io::{BufRead, ErrorKind, Write};

use client::Transport;
use serde::Serialize;
use serde_json::{Map, Value};
use wire::{Code, Envelope, Refusal, Saying};

use crate::card::{Keys, describe};
use crate::cases::Rules;
use crate::commands::{COMMANDS, Command};
use crate::doctor::DoctorReplay;
use crate::policy::Judgements;
use crate::read::DevRead;
use crate::serve::Serve;
use crate::words::{Places, Unread, closest, reading};

/// The program's name, as a caller types it.
const PROGRAM: &str = "firstorder";

/// The parts of the program that the commands are answered with, which its host makes once. A part enters here with the first command that needs it.
#[derive(Clone, Copy)]
pub struct Program<'a> {
    /// The program's version.
    pub version: &'static str,
    /// What answers the cases of `dev cases`.
    pub rules: &'a dyn Rules,
    /// What judges the policy that `policy check` and `serve` read.
    pub judgements: &'a dyn Judgements,
    /// What serves.
    pub serve: &'a dyn Serve,
    /// What `dev read` asks for the pulls that it names.
    pub dev_read: &'a dyn DevRead,
    /// What `doctor --replay` replays the board's log with.
    pub doctor_replay: &'a dyn DoctorReplay,
    /// What carries the card commands' calls to the server.
    pub transport: &'a dyn Transport,
    /// What makes the card commands' keys.
    pub keys: &'a dyn Keys,
}

/// What a command answers a line with: the line to write, and the status to exit with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Answer {
    /// The envelope, as one line of JSON.
    line: String,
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

/// Answers the `words` that follow the program's name with the parts of `program`: writes one line to `output`, and returns the status to exit with.
///
/// `dev cases` reads its cases from `input`. A caller that closed the output has read all that it wants, so that is no error.
///
/// # Errors
///
/// Where `output` cannot be written to for any other reason.
///
/// # Examples
///
/// ```
/// let mut output = Vec::new();
/// # struct NoRules;
/// # impl firstorder_cli::Rules for NoRules {
/// #     fn answer(&self, _: &str, _: &serde_json::Value) -> firstorder_cli::Ruled {
/// #         firstorder_cli::Ruled::NoSuchRule
/// #     }
/// # }
/// # struct NoJudgements;
/// # impl firstorder_cli::Judgements for NoJudgements {
/// #     fn judge(&self, _: &wire::policy::Policy) -> Vec<wire::policy::Problem> {
/// #         Vec::new()
/// #     }
/// # }
/// # struct NoDevRead;
/// # impl firstorder_cli::DevRead for NoDevRead {
/// #     fn read(&self, _: &[wire::landing::PullRef]) -> Result<Vec<Result<wire::landing::PullFound, wire::landing::ForgeFailure>>, Box<firstorder_cli::Unasked>> {
/// #         Ok(Vec::new())
/// #     }
/// # }
/// # struct NoServe;
/// # impl firstorder_cli::Serve for NoServe {
/// #     fn variable(&self) -> Option<std::ffi::OsString> {
/// #         None
/// #     }
/// #     fn read(&self, _: &str) -> firstorder_cli::Reading {
/// #         firstorder_cli::Reading::Address
/// #     }
/// #     fn serve(&self, _: firstorder_cli::Serving, _: &mut dyn FnMut(&wire::Saying) -> bool) -> Result<wire::Served, Box<firstorder_cli::Unserved>> {
/// #         let refusal = wire::Refusal::new(wire::Code::Bug, "No example serves.");
/// #         Err(Box::new(firstorder_cli::Unserved { refusal, fix: String::new() }))
/// #     }
/// # }
/// # struct NoReplay;
/// # impl firstorder_cli::DoctorReplay for NoReplay {
/// #     fn replay(&self, _: &str) -> Result<(wire::board::Replayed, Vec<wire::board::CardId>), Box<firstorder_cli::Unserved>> {
/// #         let refusal = wire::Refusal::new(wire::Code::Bug, "No example replays.");
/// #         Err(Box::new(firstorder_cli::Unserved { refusal, fix: String::new() }))
/// #     }
/// # }
/// # struct NoCalls;
/// # impl client::Transport for NoCalls {
/// #     fn call(&self, _: &client::Call<'_>) -> Result<client::Response, Box<client::Stop>> {
/// #         let refusal = Box::new(wire::Refusal::new(wire::Code::Bug, "No example calls a server."));
/// #         Err(Box::new(client::Stop { refusal, fix: None }))
/// #     }
/// # }
/// # struct NoKeys;
/// # impl firstorder_cli::Keys for NoKeys {
/// #     fn fresh(&self) -> Result<wire::board::CommandKey, Box<client::Stop>> {
/// #         let refusal = Box::new(wire::Refusal::new(wire::Code::Bug, "No example makes a key."));
/// #         Err(Box::new(client::Stop { refusal, fix: None }))
/// #     }
/// # }
/// let program = firstorder_cli::Program { version: "1.2.3", rules: &NoRules, judgements: &NoJudgements, serve: &NoServe, dev_read: &NoDevRead, doctor_replay: &NoReplay, transport: &NoCalls, keys: &NoKeys };
/// let exit = firstorder_cli::run(&program, &["describe".into()], std::io::empty(), &mut output)?;
/// assert_eq!(exit, 0);
/// assert!(output.ends_with(b"\n"));
/// # Ok::<(), std::io::Error>(())
/// ```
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

/// Returns whether the program takes `words`, those that follow its name: the words of a command of the list, and after them what that command takes, as [`run`] reads them. A line that it takes may still be refused, as a folder that holds no policy is.
///
/// # Examples
///
/// ```
/// let words = |line: &str| line.split(' ').map(Into::into).collect::<Vec<_>>();
/// assert!(firstorder_cli::takes(&words("policy check policy")));
/// assert!(!firstorder_cli::takes(&words("policy check")));
/// assert!(firstorder_cli::takes(&words("serve --listen 127.0.0.1:0 --policy policy")));
/// assert!(firstorder_cli::takes(&words("dev read multistable/firstorder#12")));
/// assert!(!firstorder_cli::takes(&words("dev read")));
/// assert!(!firstorder_cli::takes(&words("serve --listen 127.0.0.1:0")));
/// ```
#[must_use]
pub fn takes(words: &[OsString]) -> bool {
    taken(COMMANDS, words)
}

/// Returns the answer of the command of `list` that `words` name, run with the parts of `program`, with `input`, and with `say`, which writes a line that it says before its answer; or, where they name none, the refusal that says each command of `list` and what it takes, and the closest; or, where the command's form does not take the words after its own, the refusal that says why, before the command runs.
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
    match named(list, words) {
        Some((command, rest)) => match reading(&command.form, rest) {
            Ok(_) => (command.run)(program, rest, input, say),
            Err(unread) => Answer::of(&misread(&command, &unread)),
        },
        None => Answer::of(&unnamed(list, words)),
    }
}

/// Returns whether a command of `list` takes `words`, as [`takes`] says of the program's own list.
pub(crate) fn taken(list: &[Command], words: &[OsString]) -> bool {
    named(list, words).is_some_and(|(command, rest)| (command.takes)(rest))
}

/// Returns the command of `list` that `words` name, and the words after its own: the one command whose words open the line, since no two commands' words open one another; none where none does, or where the command takes nothing after its words and the line gives it more, which is then no command's line.
fn named<'a>(list: &[Command], words: &'a [OsString]) -> Option<(Command, &'a [OsString])> {
    let (command, rest) = list
        .iter()
        .find_map(|command| Some((*command, after(command, words)?)))?;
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

/// Returns the refusal of the line `words`, which names no command of `list`, whose fix gives each command and what it takes, read from the list, and whose details give the commands closest to the line under `closest`, best first. None of them is offered to run: a caller takes a guess that it is offered for a confirmation.
fn unnamed(list: &[Command], words: &[OsString]) -> Envelope<()> {
    let line: Vec<&str> = words.iter().filter_map(|word| word.to_str()).collect();
    let opening = |command: &Command| {
        let count = command.words.split(' ').count();
        line.get(..count).unwrap_or(&line).join(" ")
    };
    let openings: Vec<(&str, String)> = list
        .iter()
        .map(|command| (command.words, opening(command)))
        .collect();
    let close = closest(
        openings
            .iter()
            .filter(|(_, given)| !given.is_empty())
            .map(|(command, given)| (*command, given.as_str())),
    );
    Envelope::refused(
        PROGRAM,
        Refusal::new(
            Code::Usage,
            "This line names no command, or gives one more than it takes.",
        )
        .with_details(Map::from_iter([("closest".to_owned(), Value::from(close))])),
        &format!("Give {}.", each(list)),
        vec![describe()],
    )
}

/// Returns the refusal of the words after `command`'s own that its form does not take, as `unread` says why, whose details give its facts, and whose fix names the command and says what to give it in their place. Nothing is offered to run but `describe`.
fn misread(command: &Command, unread: &Unread) -> Envelope<()> {
    let words = command.words;
    let fix = match unread {
        Unread::NotText | Unread::Places(_) => format!("Give `{words}` {}.", command.given),
        Unread::NoSuchFlag {
            given: _,
            closest: _,
        } => {
            let flags: Vec<String> = command
                .form
                .flags
                .iter()
                .map(|flag| format!("`{}`", flag.name))
                .collect();
            let only = match flags.split_last() {
                None => format!(
                    "Give `{words}` no flag: it takes nothing but its words {}",
                    command.given
                ),
                Some((last, [])) => format!("Give `{words}` no flag but {last}"),
                Some((last, others)) => {
                    format!("Give `{words}` no flag but {} or {last}", others.join(", "))
                }
            };
            match command.form.places {
                Places::These([]) => format!("{only}."),
                Places::These([_, ..]) | Places::OneOrMore(_) => {
                    format!("{only}; give a path that opens with `--` as `./--…`.")
                }
            }
        }
        Unread::Joined(flag) => {
            format!("Give `{words}` `{flag}` and then its value, as the next word.")
        }
        Unread::Twice(flag) => format!("Give `{words}` `{flag}` once."),
        Unread::NoValue(flag) => format!("Give `{words}` a value after `{flag}`."),
        Unread::NotOneOf { what, valid: _ } => format!(
            "Give `{words}` one of the values of `{what}` that the refusal's details list under `valid`."
        ),
    };
    let details = unread.details();
    let refusal = Refusal::new(Code::Usage, &unread.message(words));
    let refusal = if details.is_empty() {
        refusal
    } else {
        refusal.with_details(details)
    };
    Envelope::refused(
        &format!("{PROGRAM} {words}"),
        refusal,
        &fix,
        vec![describe()],
    )
}

/// Returns each command of `list` with what it takes, as a sentence lists them: commands side by side that take the same are named together, as "`describe` or `dev cases` and nothing after it".
fn each(list: &[Command]) -> String {
    let mut groups: Vec<(Vec<&str>, &str)> = Vec::new();
    for command in list {
        match groups.last_mut() {
            Some((words, given)) if *given == command.given => words.push(command.words),
            Some(_) | None => groups.push((vec![command.words], command.given)),
        }
    }
    let phrases: Vec<String> = groups
        .iter()
        .map(|(words, given)| {
            let quoted: Vec<String> = words.iter().map(|each| format!("`{each}`")).collect();
            format!("{} {given}", quoted.join(" or "))
        })
        .collect();
    match phrases.split_last() {
        Some((final_one, [])) => final_one.clone(),
        Some((final_one, others)) => format!("{}, or {final_one}", others.join(", ")),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests;
