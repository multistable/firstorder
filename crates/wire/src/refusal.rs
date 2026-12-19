// SPDX-License-Identifier: Apache-2.0
//! What went wrong, for a program to branch on and for a person to read.

use schemars::JsonSchema;
use serde::Serialize;
use serde_json::{Map, Value};

/// What kind of failure it was. A caller branches on it, and never on the message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Code {
    /// The command line names no command, or gives one what it does not take.
    Usage,
    /// A line of input is no recorded case: it is no JSON, names no rule, or holds a value that its rule cannot read, or one by reference.
    NotACase,
    /// A case names a rule that this program does not know.
    UnknownRule,
}

impl Code {
    /// Returns the status that the program exits with.
    #[must_use]
    pub const fn exit(self) -> u8 {
        match self {
            Self::Usage => 2,
            Self::NotACase | Self::UnknownRule => 6,
        }
    }

    /// Returns whether the same command, run again unchanged, may succeed.
    #[must_use]
    pub const fn retryable(self) -> bool {
        match self {
            Self::Usage | Self::NotACase | Self::UnknownRule => false,
        }
    }
}

/// One failure. Whether to retry follows from its code, and is never said apart from it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Refusal {
    code: Code,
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
}

impl Refusal {
    /// Returns the refusal of `code` that `message` words.
    #[must_use]
    pub fn new(code: Code, message: &str) -> Self {
        Self {
            code,
            message: message.to_owned(),
            retryable: code.retryable(),
            reason: None,
            details: None,
        }
    }

    /// Returns what kind of failure it was.
    #[must_use]
    pub const fn code(&self) -> Code {
        self.code
    }
}
