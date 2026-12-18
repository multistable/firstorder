// SPDX-License-Identifier: Apache-2.0
//! `dev cases`: the answers to recorded cases, one a line of the input, by the rules that the program is given.
//!
//! This crate knows no rule and no way in which a case writes its values: the [`Rules`] that it is handed answer for both.

use std::io::{self, BufRead};

use serde_json::Value;
use wire::{CaseAnswer, CaseAnswers, Code, Envelope, NextAction, Outcome, Refusal};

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

/// What to do about a line that is no case.
const NOT_A_CASE: &str =
    "Send one case a line: a JSON object that names its `rule`, with every value written in place.";

/// What to do about a case whose rule the program does not know.
const UNKNOWN_RULE: &str =
    "Run a build of the program that holds the rule, or leave its cases out.";

/// Answers every line of `input`, in their order, or refuses at the first line that cannot be answered.
///
/// # Errors
///
/// Where `input` cannot be read.
pub(crate) fn answer(rules: &impl Rules, input: impl BufRead) -> io::Result<Envelope<CaseAnswers>> {
    let command = format!("firstorder {}", DEV_CASES.words);
    let next = || {
        vec![NextAction::literal(
            &format!("firstorder {}", DESCRIBE.words),
            DESCRIBE.says,
        )]
    };
    let refused = |code, message: String, fix| {
        Envelope::refused(&command, Refusal::new(code, &message), fix, next())
    };
    let mut answers = Vec::new();
    for (at, line) in input.split(b'\n').enumerate() {
        let number = at + 1;
        let line = line?;
        let Ok(case) = serde_json::from_slice::<Value>(&line) else {
            return Ok(refused(
                Code::NotACase,
                format!("Line {number} is no JSON."),
                NOT_A_CASE,
            ));
        };
        let Some(rule) = case.get("rule").and_then(Value::as_str) else {
            return Ok(refused(
                Code::NotACase,
                format!("Line {number} names no rule."),
                NOT_A_CASE,
            ));
        };
        let outcome = match rules.answer(rule, &case) {
            Ruled::Outcome(outcome) => outcome,
            Ruled::NoSuchRule => {
                let message = format!(
                    "Line {number} names the rule `{rule}`, which this program does not know."
                );
                return Ok(refused(Code::UnknownRule, message, UNKNOWN_RULE));
            }
            Ruled::Unreadable(why) => {
                return Ok(refused(
                    Code::NotACase,
                    format!("Line {number} {why}"),
                    NOT_A_CASE,
                ));
            }
        };
        answers.push(CaseAnswer {
            rule: rule.to_owned(),
            outcome,
        });
    }
    Ok(Envelope::answered(&command, CaseAnswers(answers), next()))
}
