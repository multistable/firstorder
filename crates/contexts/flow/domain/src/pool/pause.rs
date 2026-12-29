// SPDX-License-Identifier: Apache-2.0
//! An organisation's pause: a person's word that the whole organisation's work stops. It holds back what the engine offers and what a claim hands out, and nothing that runs is stopped by it yet.

use wire::Time;
use wire::board::ActorId;

/// A pause that stands, until it is resumed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pause {
    /// Since when the organisation is paused.
    pub since: Time,
    /// Who paused it.
    pub by: ActorId,
    /// Why, in their own words.
    pub why: String,
}
