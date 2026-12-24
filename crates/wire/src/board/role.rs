// SPDX-License-Identifier: Apache-2.0
//! The role of a column: what a column means to the program, whatever an install names it.

use std::str::FromStr;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{Code, Grows, Refusal};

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
    pub const ALL: &[Self] = &[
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

    /// Returns the role's name, as the published language writes it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Intake => "intake",
            Self::WaitingForYes => "waiting_for_yes",
            Self::WaitingToStart => "waiting_to_start",
            Self::Working => "working",
            Self::NeedsPerson => "needs_person",
            Self::AwaitingSignoff => "awaiting_signoff",
            Self::Landing => "landing",
            Self::Done => "done",
            Self::Dropped => "dropped",
        }
    }
}

impl FromStr for Role {
    type Err = Refusal;

    /// Reads the role of `name`, as the published language writes it: the one whose [`name`](Role::name) it is.
    fn from_str(name: &str) -> Result<Self, Refusal> {
        Self::ALL
            .iter()
            .copied()
            .find(|role| role.name() == name)
            .ok_or_else(|| Refusal::new(Code::Usage, &format!("`{name}` is no role's name.")))
    }
}

impl Grows for Role {}
