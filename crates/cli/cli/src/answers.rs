// SPDX-License-Identifier: Apache-2.0
//! The answer to a line of words: the command that the list names, run, or the refusal that says what to run instead.

use std::ffi::OsString;
use std::io::{BufRead, ErrorKind, Write};

use wire::{Code, Description, Envelope, NextAction, Refusal, Saying};

use crate::cases::{self, Rules};
use crate::commands::{COMMANDS, Command, DESCRIBE, DEV_CASES, DEV_READ, POLICY_CHECK, SERVE};
use crate::policy::{self, Judgements};
use crate::read::{self, Forge};
use crate::serve::{self, Serve};

/// The program's name, as a caller types it.
const PROGRAM: &str = "firstorder";

/// The parts of the program that the commands are answered with, which its host makes once.
#[derive(Clone, Copy, Debug)]
pub struct Program<'a, R, J, S, F> {
    /// The program's version.
    pub version: &'static str,
    /// What answers the cases of `dev cases`.
    pub rules: &'a R,
    /// What judges the policy that `policy check` and `serve` read.
    pub judgements: &'a J,
    /// What serves.
    pub serve: &'a S,
    /// The forge that `dev read` asks.
    pub forge: &'a F,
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
/// # struct NoForge;
/// # impl firstorder_cli::Forge for NoForge {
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
/// let program = firstorder_cli::Program { version: "1.2.3", rules: &NoRules, judgements: &NoJudgements, serve: &NoServe, forge: &NoForge };
/// let exit = firstorder_cli::run(&program, &["describe".into()], std::io::empty(), &mut output)?;
/// assert_eq!(exit, 0);
/// assert!(output.ends_with(b"\n"));
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn run<R: Rules, J: Judgements, S: Serve, F: Forge>(
    program: &Program<'_, R, J, S, F>,
    words: &[OsString],
    input: impl BufRead,
    output: &mut impl Write,
) -> std::io::Result<u8> {
    if words == DEV_CASES.words.split(' ').collect::<Vec<_>>().as_slice() {
        let answer = cases::answer(program.rules, input)?;
        return written(&serde_json::to_string(&answer)?, answer.exit(), output);
    }
    if let Some(after) = after(&DEV_READ, words) {
        let answer = read::answer(program.forge, after);
        return written(&serde_json::to_string(&answer)?, answer.exit(), output);
    }
    if let Some(after) = after(&POLICY_CHECK, words) {
        let answer = policy::answer(program.judgements, after);
        return written(&serde_json::to_string(&answer)?, answer.exit(), output);
    }
    if let Some(after) = after(&SERVE, words) {
        let mut unwritten = None;
        let answer = serve::answer(
            program.serve,
            program.judgements,
            after,
            &mut sayer(output, &mut unwritten),
        );
        if let Some(error) = unwritten {
            return Err(error);
        }
        return written(&serde_json::to_string(&answer)?, answer.exit(), output);
    }
    let answer = answer(words, program.version);
    written(&serde_json::to_string(&answer)?, answer.exit(), output)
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
    COMMANDS.iter().any(|command| {
        after(command, words).is_some_and(|rest| {
            if *command == POLICY_CHECK {
                policy::folder(rest).is_some()
            } else if *command == SERVE {
                serve::words(rest).is_some()
            } else if *command == DEV_READ {
                read::pulls(rest).is_some()
            } else {
                rest.is_empty()
            }
        })
    })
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

/// Returns the answer to `words`.
fn answer(words: &[OsString], version: &'static str) -> Envelope<Description> {
    let describe = format!("{PROGRAM} {}", DESCRIBE.words);
    // A command is found in the list before it is run, so none runs that the list lacks.
    let listed = COMMANDS
        .iter()
        .find(|command| words == command.words.split(' ').collect::<Vec<_>>().as_slice());
    if listed == Some(&DESCRIBE) {
        return Envelope::answered(&describe, Description::of(version), Vec::new());
    }
    Envelope::refused(
        PROGRAM,
        Refusal::new(
            Code::Usage,
            "This line names no command, or gives one more than it takes.",
        ),
        "Give `describe` or `dev cases` and nothing after it, `dev read` and one or more pulls, `policy check` and one folder, or `serve` and `--policy` with its folder.",
        vec![NextAction::literal(&describe, DESCRIBE.says)],
    )
}

#[cfg(test)]
mod tests;
