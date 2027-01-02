// SPDX-License-Identifier: Apache-2.0
//! What went wrong, for a program to branch on and for a person to read.
//!
//! A refusal's class follows from its code alone, and the exit status, the HTTP status and whether to retry follow from the class alone, so that no table beside the code can drift from it. Each sentence that words a refusal lives beside the rule that refuses, in the part that judges.

use std::fmt::{self, Display, Formatter};

use schemars::JsonSchema;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::open::Open;

mod class;
mod code;
mod read;

pub use class::Class;
pub use code::Code;

/// The reason (of a refusal) of a `duplicate` by which a consult is refused while another stands on its card: nothing that the command says mends it, and it may be asked once that one is settled.
pub const CONSULT_STANDS: &str = "consult_stands";

/// The reason (of a refusal) of an `already_settled` by which a hand-over is refused where no consult stands on its card: nothing that the command says mends it, and what its turn found is told by a comment.
pub const NO_CONSULT_STANDS: &str = "no_consult_stands";

/// One failure. Its class and whether to retry follow from its code, and are never said apart from it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Refusal {
    code: Open<Code>,
    /// The class of the code. Absent from the refusal of an older program.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Class")]
    class: Option<Open<Class>>,
    /// What went wrong, in a sentence.
    message: String,
    /// Whether the same command, run again unchanged, may succeed.
    retryable: bool,
    /// The finer cause, where `code` groups several.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "String")]
    reason: Option<String>,
    /// The facts of the failure, so that a caller need not read them out of the message.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Map<String, Value>")]
    details: Option<Map<String, Value>>,
    /// The fields that a newer program wrote and this program does not know, kept as they came and written back after its own.
    #[serde(flatten)]
    #[schemars(skip)]
    newer: Map<String, Value>,
}

impl Refusal {
    /// Returns the refusal of `code` that `message` words.
    #[must_use]
    pub fn new(code: Code, message: &str) -> Self {
        Self {
            code: Open::Known(code),
            class: Some(Open::Known(code.class())),
            message: message.to_owned(),
            retryable: code.retryable(),
            reason: None,
            details: None,
            newer: Map::new(),
        }
    }

    /// Returns the refusal with `sentence` after what its message says.
    #[must_use]
    pub fn with_sentence(self, sentence: &str) -> Self {
        Self {
            message: format!("{} {sentence}", self.message),
            ..self
        }
    }

    /// Returns the refusal with `reason`, the finer cause, in place of any that it had: a word that its code's sentence lists, or, of a `bug`, the code of the failure that the program met.
    #[must_use]
    pub fn with_reason(self, reason: &str) -> Self {
        Self {
            reason: Some(reason.to_owned()),
            ..self
        }
    }

    /// Returns the refusal with `details`, the facts of the failure, each under its key, in place of any that it had.
    #[must_use]
    pub fn with_details(self, details: Map<String, Value>) -> Self {
        Self {
            details: Some(details),
            ..self
        }
    }

    /// Returns the refusal with `shape`, a shape of the published language, as its `details`, each of its fields under its key, in place of any that it had.
    #[must_use]
    pub fn with_shape<T: Serialize>(self, shape: &T) -> Self {
        // A shape that a refusal holds as its details has named fields, so it is always written as an object, and the empty one is never taken.
        let details = match serde_json::to_value(shape) {
            Ok(Value::Object(details)) => details,
            Ok(
                Value::Null
                | Value::Bool(_)
                | Value::Number(_)
                | Value::String(_)
                | Value::Array(_),
            )
            | Err(_) => Map::new(),
        };
        self.with_details(details)
    }

    /// Returns what kind of failure it was: a code that this program knows, which a caller branches on, or one that a newer program wrote, which equals no code that this program knows, so that its caller acts on the refusal's class.
    #[must_use]
    pub fn code(&self) -> Open<Code> {
        self.code.clone()
    }

    /// Returns the finer cause, a word of the program's and never a sentence: one that its code's sentence lists, or, of a `bug`, the code of the failure that the program met; none where the refusal says none.
    #[must_use]
    pub fn reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }

    /// Returns the HTTP status that an endpoint answers it with: its class's, or 500, as for a bug, for a class that this program does not know or a refusal of a newer code that says none.
    #[must_use]
    pub const fn status(&self) -> u16 {
        match &self.class {
            Some(Open::Known(class)) => class.status(),
            Some(Open::Unknown(_)) | None => 500,
        }
    }

    /// Returns whether the same command, run again unchanged, may succeed: as its code says, or as a newer program wrote it.
    #[must_use]
    pub const fn retryable(&self) -> bool {
        self.retryable
    }

    /// Returns the status that the program exits with: its class's, or 1, as for a bug, for a class that this program does not know or a refusal of a newer code that says none.
    #[must_use]
    pub const fn exit(&self) -> u8 {
        match &self.class {
            Some(Open::Known(class)) => class.exit(),
            Some(Open::Unknown(_)) | None => 1,
        }
    }
}

impl Display for Refusal {
    /// Writes the refusal's message.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}
