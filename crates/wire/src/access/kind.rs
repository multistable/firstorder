// SPDX-License-Identifier: Apache-2.0
//! The kinds of session, and what each declares: the ceiling of its turns, a table of the program's own until the policy says what each kind may send.
//!
//! It stands here as data, and judges nobody: access's check reads it of a turn that asks, and the contract of the API says by it which commands a turn is always refused.

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Permission;
use crate::open::Grows;

/// A kind of session: what a session may read and do, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A session that changes code, and reads no confidential data.
    Build,
    /// A session that may read production, and changes nothing.
    Investigate,
}

impl Grows for Kind {}

/// What both kinds declare: their card and its board to read; and what board's table of commands gives either's turn on its card.
const EITHER: &[Permission] = &[
    Permission::CardRead,
    Permission::BoardRead,
    Permission::CardMove,
    Permission::CardComment,
    Permission::CardNote,
    Permission::CardTag,
    Permission::CardLink,
    Permission::CardAttach,
    Permission::CardAsk,
];

/// What a build declares beside: a split, a check, and its card's proof.
const BUILD: &[Permission] = &[
    Permission::CardSplit,
    Permission::CardCheck,
    Permission::CardProof,
];

/// What an investigation declares beside: a create, on its own card's board. Declaring it and `card.tag`, it is given `card.tag` on that board too, which the tags of its create ask; a build, which declares no create, is given none there. Nothing else opens by it: a turn's `tag` or `untag` goes to a card, any but its own is refused first, and so the only tags that a turn can name on its card's board beyond its own card are a create's.
const INVESTIGATION: &[Permission] = &[Permission::CardCreate];

impl Kind {
    /// Every kind, each once.
    pub const ALL: [Self; 2] = [Self::Build, Self::Investigate];

    /// Returns what a session of the kind declares that its turns may do, which is their ceiling. No personal permission is among them, since a person's own act is never a turn's.
    #[must_use]
    pub fn declares(self) -> BTreeSet<Permission> {
        let beside = match self {
            Self::Build => BUILD,
            Self::Investigate => INVESTIGATION,
        };
        EITHER.iter().chain(beside).copied().collect()
    }
}
