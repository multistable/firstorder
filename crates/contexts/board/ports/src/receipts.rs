// SPDX-License-Identifier: Apache-2.0
//! A receipt as the store keeps it under its command's key.

use wire::Time;
use wire::board::{Command, Receipt};

/// What a unit kept under an actor's key: the command as it was sent, its receipt, and the unit's time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptReceipt {
    /// The command as it was sent, which a command sent again under the key is compared with.
    pub command: Command,
    /// What the command was answered.
    pub receipt: Receipt,
    /// The time of the unit that kept it.
    pub at: Time,
}
