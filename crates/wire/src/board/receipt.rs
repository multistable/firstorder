// SPDX-License-Identifier: Apache-2.0
//! What a command with a key was answered, kept so that the same key is answered the same.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::Serialize;

use crate::Refusal;
use crate::board::{CardId, Seq};

/// What a command that was written answers: its card, the card's revision after it, and the lines that it wrote.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Committed {
    /// The card that the command was sent to, or the card that a create made.
    pub card: CardId,
    /// The card's revision after the command's lines.
    pub revision: NonZeroU32,
    /// The `seq` of each line that the command wrote, in the order written.
    pub seqs: Vec<Seq>,
}

/// What a command with a key was answered, kept so that the same key is answered the same. A refusal worth trying again is never kept, so that trying again may succeed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Receipt {
    /// The command was written.
    Committed(Committed),
    /// The command was refused, for a cause that trying again does not change.
    Refused(Refusal),
}
