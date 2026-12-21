// SPDX-License-Identifier: Apache-2.0
//! A receipt as the store keeps it under its command's key.

use wire::board::{CardId, Command, Receipt};
use wire::{Open, Time};

/// What a unit kept under an actor's key: the command as it was sent, to its card, its receipt, and the unit's time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptReceipt {
    /// The card that the command was sent to, the card that it creates among them.
    pub card: CardId,
    /// The command as it was sent, which the caller compares, as a parsed value and with its card, with a command sent again under the key. A command that this program does not read, by a name that it does not know or by a value under a name that it knows, which a newer program may have kept, reads as one that it does not know, as it came: it is never the command sent, since this program judged what was sent, so the caller answers it `key_reused`, as for any other command.
    pub command: Open<Command>,
    /// What the command was answered.
    pub receipt: Receipt,
    /// The time of the unit that kept it.
    pub at: Time,
}
