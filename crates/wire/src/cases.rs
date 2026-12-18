// SPDX-License-Identifier: Apache-2.0
//! What `dev cases` answers: for each recorded case it was given, in their order, what the case's rule answered.
//!
//! An answer has a case's own keys, so that whoever sent the cases compares each answer with its case, key for key.

use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;

/// The answers to the cases, in the order of the lines that held them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(transparent)]
pub struct CaseAnswers(pub Vec<CaseAnswer>);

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
