// SPDX-License-Identifier: Apache-2.0
//! What the lines that the engine follows make due, held here since no test through a store can choose them: a line that names no card, which makes none due, is written at an organisation's making, before every card's, at a write of its settings, and as a member of it first signs in, and one of a newer program's kind or shape is written by none of this program's, nor one that is unread.

use std::num::{NonZeroU16, NonZeroU32};
use std::slice;

use board_application::Fed;
use wire::Sample;
use wire::board::{CardId, Seq, Spot};
use wire::flow::{OrgPaused, OrgResumed};
use wire::log::{Entry, Event};

use super::{Owed, owed};

/// Returns the card whose id is numbered `n`.
fn card(n: u8) -> CardId {
    CardId::numbered(n.into())
}

/// Returns the line numbered `seq`, about `card` where one is given, and about none where none is.
fn line(seq: u64, card: Option<CardId>) -> Fed {
    let mut entry = Entry::samples().swap_remove(0);
    entry.seq = number(seq);
    entry.spot = card.map(|card| Spot {
        card,
        revision: NonZeroU32::MIN,
    });
    Fed::Line(Box::new(entry))
}

/// Returns the line numbered `seq` that says `event` of the organisation, and names no card.
fn of_the_organisation(seq: u64, event: Event) -> Fed {
    let mut entry = Entry::samples().swap_remove(0);
    entry.seq = number(seq);
    entry.spot = None;
    entry.event = event;
    Fed::Line(Box::new(entry))
}

/// Returns the line numbered `seq` that a newer program wrote, of `kind`, about `card` where one is given.
fn newer(seq: u64, kind: &str, card: Option<CardId>) -> Fed {
    Fed::Newer {
        seq: number(seq),
        card,
        kind: kind.to_owned(),
        v: NonZeroU16::MIN,
    }
}

/// Returns the line's number `seq`.
fn number(seq: u64) -> Seq {
    Seq::new(seq).unwrap()
}

/// Each line that names a card makes it due, whatever its kind; a line that names none makes none due; and the place moves past the last line, whichever it is.
///
/// Scenario: lines 1 to 4 are about card 1, no card, card 2 in a kind that a newer program wrote, and card 1 again; then line 5, about no card, comes last; then line 6, a newer program's, names no card.
///
/// Expected behavior:
/// - lines 1 to 4 make cards 1, 2 and 1 due, and the place moves through line 4;
/// - lines 1 to 5 make the same cards due, and the place moves through line 5;
/// - line 6 alone makes none due, and the place moves through it;
/// - no line makes none due, and the place stays;
/// - none of them says that the organisation was paused or resumed.
#[test]
fn each_line_that_names_a_card_makes_it_due_and_the_last_moves_the_place() {
    let lines = [
        line(1, Some(card(1))),
        line(2, None),
        newer(3, "card.weighed", Some(card(2))),
        line(4, Some(card(1))),
        line(5, None),
    ];
    let due = |cards: &[u8], through: Option<u64>| Owed {
        cards: cards.iter().map(|n| card(*n)).collect(),
        paused: false,
        resumed: false,
        through: through.map(number),
    };

    assert_eq!(owed(&lines[..4]), due(&[1, 2, 1], Some(4)));
    assert_eq!(owed(&lines), due(&[1, 2, 1], Some(5)));
    let last = newer(6, "card.weighed", None);
    assert_eq!(owed(&[last]), due(&[], Some(6)));
    assert_eq!(owed(&[]), due(&[], None));
}

/// A line that pauses the organisation, or resumes it, is told by its kind, in whatever shape it was written and though it is unread, beside the other lines of the same follow; and it names no card.
///
/// Scenario: line 1 pauses the organisation, and line 2 resumes it, each as this program writes it; line 3 pauses it and line 4 resumes it, each in a shape of a newer program's; line 5 pauses it and line 6 resumes it, each unread. Each is followed alone; then the lines 1 and 2 are followed with line 7, about card 1.
///
/// Expected behavior:
/// - each pause alone says that the organisation was paused, and each resume alone that it was resumed, and none makes a card due by its name;
/// - the three together say both, and make the card 1 due.
#[test]
fn a_line_that_pauses_the_organisation_or_resumes_it_is_told_by_its_kind() {
    let unread = |seq, kind: &str| Fed::Unread {
        seq: number(seq),
        card: None,
        kind: kind.to_owned(),
    };
    let paused = Event::OrgPaused(OrgPaused { reason: None });
    let resumed = Event::OrgResumed(OrgResumed { reason: None });
    let lines = [
        of_the_organisation(1, paused),
        of_the_organisation(2, resumed),
        newer(3, "org.paused", None),
        newer(4, "org.resumed", None),
        unread(5, "org.paused"),
        unread(6, "org.resumed"),
    ];
    let said = |paused, resumed, through| Owed {
        cards: vec![],
        paused,
        resumed,
        through: Some(number(through)),
    };

    let alone = lines.each_ref().map(|line| owed(slice::from_ref(line)));
    let [first, second, ..] = lines;
    let together = owed(&[first, second, line(7, Some(card(1)))]);

    let expected = [
        said(true, false, 1),
        said(false, true, 2),
        said(true, false, 3),
        said(false, true, 4),
        said(true, false, 5),
        said(false, true, 6),
    ];
    assert_eq!(alone, expected);
    let both = Owed {
        cards: vec![card(1)],
        ..said(true, true, 7)
    };
    assert_eq!(together, both);
}
