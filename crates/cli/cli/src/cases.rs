// SPDX-License-Identifier: Apache-2.0
//! `dev cases`: a stream that answers one recorded case a line, by the rules that the program is given.
//!
//! The stream is answer lines, then exactly one last line: the closing line where the input ended, or a refusal where a line could not be answered. This crate knows no rule and no way in which a case writes its values: the [`Rules`] that it is handed answer for both.

use std::io::{self, BufRead, Write};

use serde_json::Value;
use wire::{CaseAnswer, CasesEnded, CasesLine, Code, Ending, Envelope, NextAction, Outcome, Refusal};

use crate::commands::{DESCRIBE, DEV_CASES};

/// What the rules said of one case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ruled {
    /// The rule answered, or raised.
    Outcome(Outcome),
    /// No rule has the name that the case gives.
    NoSuchRule,
    /// The rule cannot read the case's values; the sentence says why, and follows the line's number.
    Unreadable(String),
}

/// The rules that the program answers cases by. The host fills it, and hands it to [`run`](crate::run).
pub trait Rules {
    /// Answers `case`, a line parsed as JSON, by the rule that is named `rule`.
    fn answer(&self, rule: &str, case: &Value) -> Ruled;
}

/// Answers each line of `input`, and writes each answer and then the last line to `output`. Returns the status to exit with.
pub(crate) fn stream(
    rules: &impl Rules,
    input: impl BufRead,
    output: &mut impl Write,
) -> io::Result<u8> {
    let mut answered = 0_u64;
    for (at, line) in input.split(b'\n').enumerate() {
        let number = at + 1;
        let line = line?;
        let refused = |code, message: String, fix| {
            Envelope::<CasesLine>::refused(
                &format!("firstorder {}", DEV_CASES.words),
                Refusal::new(code, &message),
                fix,
                vec![NextAction::literal(
                    &format!("firstorder {}", DESCRIBE.words),
                    DESCRIBE.says,
                )],
            )
        };
        let Ok(case) = serde_json::from_slice::<Value>(&line) else {
            let refusal = refused(Code::NotACase, format!("Line {number} is no JSON."), NOT_A_CASE);
            return last(&serde_json::to_string(&refusal)?, refusal.exit(), output);
        };
        let Some(rule) = case.get("rule").and_then(Value::as_str) else {
            let refusal = refused(Code::NotACase, format!("Line {number} names no rule."), NOT_A_CASE);
            return last(&serde_json::to_string(&refusal)?, refusal.exit(), output);
        };
        let outcome = match rules.answer(rule, &case) {
            Ruled::Outcome(outcome) => outcome,
            Ruled::NoSuchRule => {
                let message = format!("Line {number} names the rule `{rule}`, which this program does not know.");
                let refusal = refused(Code::UnknownRule, message, UNKNOWN_RULE);
                return last(&serde_json::to_string(&refusal)?, refusal.exit(), output);
            }
            Ruled::Unreadable(why) => {
                let refusal = refused(Code::NotACase, format!("Line {number} {why}"), NOT_A_CASE);
                return last(&serde_json::to_string(&refusal)?, refusal.exit(), output);
            }
        };
        let answer = CasesLine::Answer(CaseAnswer {
            rule: rule.to_owned(),
            outcome,
        });
        if !written(&serde_json::to_string(&answer)?, output)? {
            return Ok(0);
        }
        answered += 1;
    }
    let ended = CasesLine::Ended(CasesEnded {
        ended: Ending::Input,
        answered,
    });
    last(&serde_json::to_string(&ended)?, 0, output)
}

/// What to do about a line that is no case.
const NOT_A_CASE: &str = "Send one case a line: a JSON object that names its `rule`, with every value written in place.";

/// What to do about a case whose rule the program does not know.
const UNKNOWN_RULE: &str = "Run a build of the program that holds the rule, or leave its cases out.";

/// Writes the stream's last line, and returns `exit`.
fn last(line: &str, exit: u8, output: &mut impl Write) -> io::Result<u8> {
    written(line, output)?;
    Ok(exit)
}

/// Writes `line` and its newline, and flushes them; returns false where the caller closed the output, having read all that it wants.
fn written(line: &str, output: &mut impl Write) -> io::Result<bool> {
    let text = format!("{line}\n");
    match output
        .write_all(text.as_bytes())
        .and_then(|()| output.flush())
    {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(false),
        Err(error) => Err(error),
    }
}
