// SPDX-License-Identifier: Apache-2.0
//! An organisation's pause: a person's word that no pool of it is handed an attempt.

use wire::Time;
use wire::board::ActorId;

/// A pause that stands, until it is lifted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pause {
    /// Since when the organisation is paused.
    pub since: Time,
    /// Who paused it.
    pub by: ActorId,
    /// Why, in their own words.
    pub why: String,
}
