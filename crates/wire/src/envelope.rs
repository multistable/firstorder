// SPDX-License-Identifier: Apache-2.0
//! The envelope: the one JSON object that every command answers, whether it did what was asked or not.
//!
//! An answer either holds a result or holds an error, and `ok` says which. The two are two types, so that no answer can hold both or neither, and the schema says the same to every other language. A field that neither type names is no fault there: a reader ignores it, since a newer program may write one.

use schemars::JsonSchema;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::{NextAction, Refusal};

/// What a command answers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum Envelope<R> {
    /// The command did what was asked.
    Answered(Answered<R>),
    /// The command did not.
    Refused(Refused),
}

/// The answer of a command that did what was asked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(rename = "Answered", extend("not" = { "required": ["error"] }))]
pub struct Answered<R> {
    /// Always true: the command did what was asked.
    #[schemars(extend("const" = true))]
    ok: bool,
    /// The command that ran.
    command: String,
    /// The arguments that it ran with. Absent where it took none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Map<String, Value>")]
    args: Option<Map<String, Value>>,
    /// What it answers.
    result: R,
    /// What can be run next.
    next_actions: Vec<NextAction>,
}

/// The answer of a command that did not do what was asked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(extend("not" = { "required": ["result"] }))]
pub struct Refused {
    /// Always false: the command did not do what was asked.
    #[schemars(extend("const" = false))]
    ok: bool,
    /// The command that was asked for, as far as it was understood.
    command: String,
    /// The arguments that it ran with. Absent where it never ran.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Map<String, Value>")]
    args: Option<Map<String, Value>>,
    error: Refusal,
    /// What to do about it. It never says the message again.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "String")]
    fix: Option<String>,
    /// What can be run next.
    next_actions: Vec<NextAction>,
}

impl<R> Envelope<R> {
    /// Returns the answer of `command`, which took no argument and gives `result`.
    #[must_use]
    pub fn answered(command: &str, result: R, next_actions: Vec<NextAction>) -> Self {
        Self::Answered(Answered {
            ok: true,
            command: command.to_owned(),
            args: None,
            result,
            next_actions,
        })
    }

    /// Returns the answer of `command`, which never ran, with the `fix` to the `error`.
    #[must_use]
    pub fn refused(
        command: &str,
        error: Refusal,
        fix: &str,
        next_actions: Vec<NextAction>,
    ) -> Self {
        Self::Refused(Refused {
            ok: false,
            command: command.to_owned(),
            args: None,
            error,
            fix: Some(fix.to_owned()),
            next_actions,
        })
    }

    /// Returns the status that the program exits with: 0 for a result, and what its code says for an error.
    #[must_use]
    pub const fn exit(&self) -> u8 {
        match self {
            Self::Answered(_) => 0,
            Self::Refused(refused) => refused.error.code().exit(),
        }
    }
}
