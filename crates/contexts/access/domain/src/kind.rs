// SPDX-License-Identifier: Apache-2.0
//! What each kind of session declares: the ceiling of its turns, a table of the program's own until the policy says what each kind may send.

use std::collections::BTreeSet;

use wire::access::{Kind, Permission};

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

/// Returns what a session of `kind` declares that its turns may do, which is their ceiling. No personal permission is among them, since a person's own act is never a turn's.
#[must_use]
pub fn declares(kind: Kind) -> BTreeSet<Permission> {
    let beside = match kind {
        Kind::Build => BUILD,
        Kind::Investigate => INVESTIGATION,
    };
    EITHER.iter().chain(beside).copied().collect()
}
