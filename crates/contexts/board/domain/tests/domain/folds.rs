// SPDX-License-Identifier: Apache-2.0
//! What each kind of entry folds into: one test for each of the board's 30 kinds, a consult's and a hand-over's in `consults`, and one over the flow's, each a card written by hand, one line, and the card that the fold must give, written by hand too; the replay of whole logs; an old log, whose lines cite a person's words; what a list of cards tells of a card, as its lines fold; which of its asks an act settles; and whom each of its asks waits for.

#[cfg(test)]
mod card;
#[cfg(test)]
mod cited;
#[cfg(test)]
mod consults;
#[cfg(test)]
mod listed;
#[cfg(test)]
mod marks;
#[cfg(test)]
mod replay;
#[cfg(test)]
mod roles;
#[cfg(test)]
mod settled;
#[cfg(test)]
mod turns;
#[cfg(test)]
mod waits;
#[cfg(test)]
mod words;

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use firstorder_board_domain::{Card, Decision, MayRead, evolve};
use wire::access::Caller;
use wire::board::{Holder, Priority, Role};
use wire::log::Event;
use wire::{Open, Time};

use crate::fixtures::{at, card_id, entry, reporter};

/// The time of the line that each test folds: an hour after the tests' noon.
pub(crate) fn later() -> Time {
    at("2026-12-19T13:00:00Z")
}

/// Returns the revision `n`.
pub(crate) fn revision(n: u32) -> NonZeroU32 {
    NonZeroU32::new(n).unwrap()
}

/// The card that each fold starts from, written by hand: the reporter's bug, which they own, number 7 on the board `fo`, through `direct`, in intake, held by the program, with nothing on it, at its first revision.
pub(crate) fn card() -> Card {
    Card {
        id: card_id(),
        board: "fo".parse().unwrap(),
        number: revision(7),
        title: "The export drops the last line".to_owned(),
        body: String::new(),
        card_type: Some("bug".parse().unwrap()),
        priority: Priority::try_from(0).unwrap(),
        reporter: reporter(),
        creator: reporter(),
        channel: "direct".parse().unwrap(),
        owner: reporter(),
        engineer: None,
        holder: Open::Known(Holder::Program),
        taken: None,
        role: Open::Known(Role::Intake),
        from: None,
        revision: revision(1),
        decision: Decision::Awaited,
        closed: None,
        pieces: Vec::new(),
        tags: BTreeMap::new(),
        pauses: Vec::new(),
        links: BTreeMap::new(),
        comments: BTreeMap::new(),
        files: BTreeMap::new(),
        asks: BTreeMap::new(),
        consults: BTreeMap::new(),
        checks: Vec::new(),
        proof: None,
        brief: None,
        turns: BTreeMap::new(),
        began_under: MayRead::OF_NO_TURN,
    }
}

/// Folds `event`, written by `by` at [`later`], into `card`.
pub(crate) fn fold(card: Option<Card>, by: &Caller, event: &Event) -> Option<Card> {
    evolve(card, &entry(2, by, later(), event))
}
