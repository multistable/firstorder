// SPDX-License-Identifier: Apache-2.0
//! An organisation's pause: a person's word that the whole organisation's work stops. While it stands no claim hands out an attempt, the engine offers none, and each turn that runs is stopped.

use wire::Time;
use wire::board::{ActorId, Seq};

/// A pause that stands, until it is resumed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pause {
    /// Since when the organisation is paused.
    pub since: Time,
    /// Who paused it.
    pub by: ActorId,
    /// Why, in their own words. None where they gave no reason.
    pub why: Option<String>,
    /// Its line (of the log), `org.paused`, by its number: what the line that stops each turn names as its cause.
    pub line: Seq,
}
