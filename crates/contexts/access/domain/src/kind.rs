// SPDX-License-Identifier: Apache-2.0
//! What each kind of session declares: the ceiling of its turns, a table of the program's own until the policy says what each kind may send.

use std::collections::BTreeSet;

use wire::access::{Kind, Permission};

/// What both kinds declare: their card and its board to read; what board's table of commands gives either's turn on its card; and an acceptance and a withdrawal, which a turn does only by citing a person's words.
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
    Permission::CardAccept,
    Permission::CardWithdraw,
];

/// What a build declares beside: a split, a check, its card's proof, and a waiver, which it does only by citing a person's words.
const BUILD: &[Permission] = &[
    Permission::CardSplit,
    Permission::CardCheck,
    Permission::CardProof,
    Permission::CardWaive,
];

/// What an investigation declares beside: a create, on its own card's board. Declaring it and `card.tag`, it is given `card.tag` on that board too, which the tags of its create ask; a build, which declares no create, is given none there. Nothing else opens by it: a turn's `tag` or `untag` goes to a card, any but its own is refused first, and so the only tags that a turn can name on its card's board beyond its own card are a create's.
const INVESTIGATION: &[Permission] = &[Permission::CardCreate];

/// Returns what a session of `kind` declares that its turns may do, which is their ceiling. A personal permission among them is one that a turn asks as the person whose words it cites, so that one that cites nobody is refused it as a person's own act, and never for want of its kind's word.
#[must_use]
pub fn declares(kind: Kind) -> BTreeSet<Permission> {
    let beside = match kind {
        Kind::Build => BUILD,
        Kind::Investigate => INVESTIGATION,
    };
    EITHER.iter().chain(beside).copied().collect()
}
