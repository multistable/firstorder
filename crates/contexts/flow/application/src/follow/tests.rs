// SPDX-License-Identifier: Apache-2.0
//! What the lines that the engine follows make due, held here since no store keeps a line about the install yet: the board's store keeps each line on a card, so a test through it cannot show one.

use std::num::{NonZeroU16, NonZeroU32};
use std::str::FromStr;

use board_application::Fed;
use wire::Sample;
use wire::board::{CardId, Seq, Spot};
use wire::log::Entry;

use super::owed;

/// Returns the card whose id ends in `n`.
fn card(n: u8) -> CardId {
    CardId::from_str(&format!("00000000-0000-0000-0000-{n:012}")).unwrap()
}

/// Returns the line numbered `seq`, about `card` where one is given, and about the install where none is.
fn line(seq: u64, card: Option<CardId>) -> Fed {
    let mut entry = Entry::samples().swap_remove(0);
    entry.seq = number(seq);
    entry.spot = card.map(|card| Spot {
        card,
        revision: NonZeroU32::MIN,
    });
    Fed::Line(Box::new(entry))
}

/// Returns the line numbered `seq` that a newer program wrote, about `card` where one is given.
fn newer(seq: u64, card: Option<CardId>) -> Fed {
    Fed::Newer {
        seq: number(seq),
        card,
        kind: "card.weighed".to_owned(),
        v: NonZeroU16::MIN,
    }
}

/// Returns the line's number `seq`.
fn number(seq: u64) -> Seq {
    Seq::new(seq).unwrap()
}

/// Each line that names a card makes it due, whatever its kind; a line about the install makes none due; and the place moves past the last line, whichever it is.
///
/// Scenario: lines 1 to 4 are about card 1, the install, card 2 in a kind that a newer program wrote, and card 1 again; then line 5, about the install, comes last; then line 6, a newer program's, names no card.
///
/// Expected behavior:
/// - lines 1 to 4 make cards 1, 2 and 1 due, and the place moves through line 4;
/// - lines 1 to 5 make the same cards due, and the place moves through line 5;
/// - line 6 alone makes none due, and the place moves through it;
/// - no line makes none due, and the place stays.
#[test]
fn each_line_that_names_a_card_makes_it_due_and_the_last_moves_the_place() {
    let lines = [
        line(1, Some(card(1))),
        line(2, None),
        newer(3, Some(card(2))),
        line(4, Some(card(1))),
        line(5, None),
    ];

    let cards = vec![card(1), card(2), card(1)];
    assert_eq!(owed(&lines[..4]), (cards.clone(), Some(number(4))));
    assert_eq!(owed(&lines), (cards, Some(number(5))));
    assert_eq!(owed(&[newer(6, None)]), (vec![], Some(number(6))));
    assert_eq!(owed(&[]), (vec![], None));
}
