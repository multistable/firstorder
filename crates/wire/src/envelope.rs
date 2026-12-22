// SPDX-License-Identifier: Apache-2.0
//! The envelope: the one JSON object that every command answers, whether it did what was asked or not.
//!
//! An answer either holds a result or holds an error, and `ok` says which. The two are two types, so that no answer can hold both or neither, and the schema says the same to every other language. A field that neither type names is no fault there: a reader ignores it, since a newer program may write one.

use schemars::JsonSchema;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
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
    error: Box<Refusal>,
    /// What to do about it. It never says the message again.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "String")]
    fix: Option<String>,
    /// What can be run next.
    next_actions: Vec<NextAction>,
}

impl<R> Envelope<R> {
    /// Returns the answer of `command`, which gives `result`, with no `args`: [`with_args`](Self::with_args) says those that it ran with.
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

    /// Returns the answer of `command`, which did not do what was asked, with the `fix` to the `error`, and with no `args`: [`with_args`](Self::with_args) says those that it ran with, where it ran.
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
            error: Box::new(error),
            fix: Some(fix.to_owned()),
            next_actions,
        })
    }

    /// Returns the envelope with `args`, the arguments that its command ran with, each under its name. An empty map leaves `args` absent, as a command that took none writes it.
    #[must_use]
    pub fn with_args(self, args: Map<String, Value>) -> Self {
        let args = (!args.is_empty()).then_some(args);
        match self {
            Self::Answered(answered) => Self::Answered(Answered { args, ..answered }),
            Self::Refused(refused) => Self::Refused(Refused { args, ..refused }),
        }
    }

    /// Returns the answer of `command` that another program refused, with `error` and its `fix` as that program wrote them, and with no `args`.
    #[must_use]
    pub fn passed(
        command: &str,
        error: Box<Refusal>,
        fix: Option<String>,
        next_actions: Vec<NextAction>,
    ) -> Self {
        Self::Refused(Refused {
            ok: false,
            command: command.to_owned(),
            args: None,
            error,
            fix,
            next_actions,
        })
    }

    /// Returns its result; or, where it was refused, its error and its fix, as they were written.
    ///
    /// # Errors
    ///
    /// The error and the fix of an answer that was refused.
    pub fn into_result(self) -> Result<R, (Box<Refusal>, Option<String>)> {
        match self {
            Self::Answered(answered) => Ok(answered.result),
            Self::Refused(refused) => Err((refused.error, refused.fix)),
        }
    }

    /// Returns the status that the program exits with: 0 for a result, and what its class says for an error.
    #[must_use]
    pub const fn exit(&self) -> u8 {
        match self {
            Self::Answered(_) => 0,
            Self::Refused(refused) => refused.error.exit(),
        }
    }
}

/// Reads an envelope as its contract says: `ok` true with a `result` and no `error`, or `ok` false with an `error` and no `result`. One that holds both or neither, or whose `ok` says the other, is no envelope. A field that neither shape names is passed over, and the error keeps a code, a class or a value that this program does not know, as [`Refusal`] reads it.
impl<'de, R: Deserialize<'de>> Deserialize<'de> for Envelope<R> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let written = Written::<R>::deserialize(deserializer)?;
        match (written.ok, written.result, written.error) {
            (true, Some(result), None) => Ok(Self::Answered(Answered {
                ok: true,
                command: written.command,
                args: written.args,
                result,
                next_actions: written.next_actions,
            })),
            (false, None, Some(error)) => Ok(Self::Refused(Refused {
                ok: false,
                command: written.command,
                args: written.args,
                error,
                fix: written.fix,
                next_actions: written.next_actions,
            })),
            (true | false, _, _) => Err(D::Error::custom(
                "an envelope holds a result where `ok` is true and an error where it is false, never both and never neither",
            )),
        }
    }
}

/// An envelope as it is written, before its `ok` is held to what it holds.
#[derive(Deserialize)]
struct Written<R> {
    /// Whether the command did what was asked.
    ok: bool,
    /// The command that ran, or that was asked for.
    command: String,
    /// The arguments that it ran with.
    args: Option<Map<String, Value>>,
    /// What it answers, where it did what was asked.
    result: Option<R>,
    /// Why it did not.
    error: Option<Box<Refusal>>,
    /// What to do about it.
    fix: Option<String>,
    /// What can be run next.
    next_actions: Vec<NextAction>,
}
