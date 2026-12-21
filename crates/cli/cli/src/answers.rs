// SPDX-License-Identifier: Apache-2.0
//! The answer to a line of words: the command that the list names, run, or the refusal that says what to run instead.

use std::ffi::OsString;
use std::io::{BufRead, ErrorKind, Write};

use wire::{Code, Description, Envelope, NextAction, Refusal};

use crate::cases::{self, Rules};
use crate::commands::{COMMANDS, Command, DESCRIBE, DEV_CASES, DEV_READ, POLICY_CHECK, SERVE};
use crate::policy::{self, Judgements};
use crate::read::{self, Forge};
use crate::serve::{self, Serve};

/// The program's name, as a caller types it.
const PROGRAM: &str = "firstorder";

/// What the program hands its commands, each part as one value.
pub struct Parts<'a, R, J, S, F> {
    /// The rules that answer the cases of `dev cases`.
    pub rules: &'a R,
    /// The contexts' judgements of the policy that `policy check` and `serve` read.
    pub judgements: &'a J,
    /// The server that `serve` serves with.
    pub serve: &'a S,
    /// The forge that `dev read` asks.
    pub forge: &'a F,
}

/// Answers the `words` that follow the program's name: writes one line to `output`, and returns the status to exit with.
///
/// `version` is the program's, `parts` what the program hands its commands, and `input` what `dev cases` reads its cases from. A caller that closed the output has read all that it wants, so that is no error.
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
/// #     fn serve(&self, _: firstorder_cli::Serving) -> Result<wire::Served, Box<firstorder_cli::Unserved>> {
/// #         let refusal = wire::Refusal::new(wire::Code::Bug, "No example serves.");
/// #         Err(Box::new(firstorder_cli::Unserved { refusal, fix: String::new() }))
/// #     }
/// # }
/// let parts = firstorder_cli::Parts { rules: &NoRules, judgements: &NoJudgements, serve: &NoServe, forge: &NoForge };
/// let exit = firstorder_cli::run(&["describe".into()], "1.2.3", &parts, std::io::empty(), &mut output)?;
/// assert_eq!(exit, 0);
/// assert!(output.ends_with(b"\n"));
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn run(
    words: &[OsString],
    version: &'static str,
    parts: &Parts<'_, impl Rules, impl Judgements, impl Serve, impl Forge>,
    input: impl BufRead,
    output: &mut impl Write,
) -> std::io::Result<u8> {
    if words == DEV_CASES.words.split(' ').collect::<Vec<_>>().as_slice() {
        let answer = cases::answer(parts.rules, input)?;
        return written(&serde_json::to_string(&answer)?, answer.exit(), output);
    }
    if let Some(after) = after(&DEV_READ, words) {
        let answer = read::answer(parts.forge, after);
        return written(&serde_json::to_string(&answer)?, answer.exit(), output);
    }
    if let Some(after) = after(&POLICY_CHECK, words) {
        let answer = policy::answer(parts.judgements, after);
        return written(&serde_json::to_string(&answer)?, answer.exit(), output);
    }
    if let Some(after) = after(&SERVE, words) {
        let answer = serve::answer(parts.serve, parts.judgements, after);
        return written(&serde_json::to_string(&answer)?, answer.exit(), output);
    }
    let answer = answer(words, version);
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
