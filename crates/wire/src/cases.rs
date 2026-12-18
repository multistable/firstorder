// SPDX-License-Identifier: Apache-2.0
//! The lines of `dev cases`: what a recorded case's rule answers, and how the stream ended.
//!
//! The stream is answer lines, then exactly one last line: the closing line where the input ended, or a refusal, the envelope that any command refuses with, where a line could not be answered. An answer line has a case's own keys, so that a feeder compares it with the case that it sent, key for key.

use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;

/// One line of `dev cases`, but for the refusal that may end it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum CasesLine {
    /// What a case's rule answered.
    Answer(CaseAnswer),
    /// How the stream ended, as its last line.
    Ended(CasesEnded),
}

/// What a case's rule answered, with the case's own keys.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct CaseAnswer {
    /// The rule that the case names.
    pub rule: String,
    /// Its answer, or what it raised.
    #[serde(flatten)]
    pub outcome: Outcome,
}

/// How a rule ended on a case.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// It answered this value, written as the case writes it.
    Ok(Value),
    /// It refused the case.
    Raised(Raised),
}

/// What a rule raised: the kind of error, and its sentence.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Raised {
    /// The kind of error, as the case names it.
    pub error: String,
    /// Its sentence.
    pub message: String,
}

/// How the stream ended, and how many lines it answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct CasesEnded {
    /// Why it ended.
    pub ended: Ending,
    /// How many lines it answered.
    pub answered: u64,
}

/// Why a stream ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Ending {
    /// Its input ended, and every line was answered.
    Input,
}
