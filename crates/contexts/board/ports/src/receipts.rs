// SPDX-License-Identifier: Apache-2.0
//! The receipts that a store keeps under the key of a command, so that the same key is answered the same.

use wire::board::{ActorId, CommandKey};

/// A command's key, with the actor that sent it: a key names one command among its sender's, so two actors may send one key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keyed {
    /// Who sent the command.
    pub actor: ActorId,
    /// The key that they sent it under.
    pub key: CommandKey,
}

/// What the store has kept under a key, for the command that asks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kept {
    /// The receipt of this same command, as its bytes were written, so that it is answered again byte for byte.
    Same(Vec<u8>),
    /// The key was kept for another command: the caller refuses with `key_reused`.
    Reused,
}
