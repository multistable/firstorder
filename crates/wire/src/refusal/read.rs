// SPDX-License-Identifier: Apache-2.0
//! A refusal read back, as this program, an older one or a newer one wrote it, and held to its code where this program knows that code.

use serde::de::Error as _;
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};

use super::{Class, Code, Refusal};
use crate::open::Open;

/// Reads a refusal as this program writes it: its class and whether to retry are read again from a code that it knows, and a refusal that says either apart from that code is refused. A refusal of an older program, which says no class, reads. A refusal of a code that a newer program wrote keeps that code, and its class and whether to retry as they were written: a class that this program does not know, or none. A field that a newer program wrote is kept as it came, and never stands in for a known one, which is read as its own.
impl<'de> Deserialize<'de> for Refusal {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let written = Written::deserialize(deserializer)?;
        let (class, retryable) = match &written.code {
            Open::Known(code) => {
                if written
                    .class
                    .as_ref()
                    .is_some_and(|class| *class != Open::Known(code.class()))
                    || written.retryable != code.retryable()
                {
                    return Err(D::Error::custom(
                        "a refusal says a class or whether to retry apart from its code",
                    ));
                }
                (Some(Open::Known(code.class())), code.retryable())
            }
            Open::Unknown(_) => (written.class, written.retryable),
        };
        Ok(Self {
            code: written.code,
            class,
            message: written.message,
            retryable,
            reason: written.reason,
            details: written.details,
            newer: written.newer,
        })
    }
}

/// A code read where this program knows it equals that code, and one that a newer program wrote equals none.
impl PartialEq<Code> for Open<Code> {
    fn eq(&self, code: &Code) -> bool {
        match self {
            Self::Known(known) => known == code,
            Self::Unknown(_) => false,
        }
    }
}

/// A refusal as it is written, before its class and whether to retry are held to a code that this program knows.
#[derive(Deserialize)]
struct Written {
    /// What kind of failure it was.
    code: Open<Code>,
    /// The class of the code, absent from the refusal of an older program.
    class: Option<Open<Class>>,
    /// What went wrong, in a sentence.
    message: String,
    /// Whether the same command, run again unchanged, may succeed.
    retryable: bool,
    /// The finer cause, where `code` groups several.
    reason: Option<String>,
    /// The facts of the failure.
    details: Option<Map<String, Value>>,
    /// The fields that this program does not know.
    #[serde(flatten)]
    newer: Map<String, Value>,
}
