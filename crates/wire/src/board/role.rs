// SPDX-License-Identifier: Apache-2.0
//! The role of a column: what a column means to the program, whatever an install names it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Grows;

/// What a column means to the program, from a set that may grow. Every rule is written against the role, and a board has one column for each.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Where a card comes in, before anyone sorts it.
    Intake,
    /// Where a card's brief waits for a person to accept the card or decline it.
    WaitingForYes,
    /// Where an accepted card waits for its work to begin.
    WaitingToStart,
    /// Where a card's work is done.
    Working,
    /// Where a card waits on a person.
    NeedsPerson,
    /// Where a card's work waits for a person's sign-off.
    AwaitingSignoff,
    /// Where a card's work is merged.
    Landing,
    /// Where a card ends once its work is done.
    Done,
    /// Where a card ends that no one will work on.
    Dropped,
}

impl Role {
    /// Every role, in the order of the board's columns, as the command line offers them to choose from.
    pub const ALL: [Self; 9] = [
        Self::Intake,
        Self::WaitingForYes,
        Self::WaitingToStart,
        Self::Working,
        Self::NeedsPerson,
        Self::AwaitingSignoff,
        Self::Landing,
        Self::Done,
        Self::Dropped,
    ];
}

impl Grows for Role {}
