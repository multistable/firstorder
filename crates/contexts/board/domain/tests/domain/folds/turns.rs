// SPDX-License-Identifier: Apache-2.0
//! The folds of the flow's lines (of the log) about a card: each counts a revision, and changes nothing else of the card, but a turn's start, which the card keeps by the turn's number, and that a consult went unanswered, whose fold is in `consults`.

use std::collections::{BTreeMap, BTreeSet};

use firstorder_board_domain::{Card, evolve};
use wire::Sample;
use wire::access::Caller;
use wire::board::Seq;
use wire::flow::{TurnNumber, TurnStarted};
use wire::log::Event;

use super::{card, fold, later, revision};
use crate::fixtures::{entry, id};

/// A line of the flow's but a turn's start and a consult's, `attempt.lost`, `turn.stopping`, `turn.ended`, `card.handed_on`, `pull.opened`, `pull.merged`, `pull.closed`, `attempt.claimed`, `attempt.started` or `effect.failed`, counts a revision and changes nothing else of the card.
///
/// Scenario: each sample line of the flow's kinds is written by the program itself and folded into the card as it was.
///
/// Expected behavior:
/// - the samples hold each of those kinds;
/// - after each line, the card is as it was, at revision 2.
#[test]
fn a_line_of_the_flows_counts_a_revision_alone() {
    let flows = [
        "attempt.lost",
        "turn.stopping",
        "turn.ended",
        "card.handed_on",
        "pull.opened",
        "pull.merged",
        "pull.closed",
        "attempt.claimed",
        "attempt.started",
        "effect.failed",
    ];
    let program = Caller::Platform { actor: id(9) };
    let mut kinds = BTreeSet::new();

    for event in Event::samples() {
        let kind = event.kind();
        if !flows.contains(&kind) {
            continue;
        }

        assert_eq!(
            fold(Some(card()), &program, &event),
            Some(Card {
                revision: revision(2),
                ..card()
            }),
            "{kind}"
        );
        kinds.insert(kind);
    }
    assert_eq!(kinds, BTreeSet::from(flows));
}

/// A card keeps the line that each of its turns began by, under the turn's number, so that what a turn writes names it.
///
/// Scenario: the program writes the start of the card's first turn as the line 2, and then that of its second.
///
/// Expected behavior:
/// - the card is as it was, one revision on for each, and holds under each number the line of its start.
#[test]
fn a_card_keeps_the_line_that_each_of_its_turns_began_by() {
    let program = Caller::Platform { actor: id(9) };
    let first = TurnStarted::samples().swap_remove(0);
    let second = TurnStarted {
        turn: first.turn.next(),
        ..first.clone()
    };

    let mut begun = Some(card());
    for (seq, started) in [(2, &first), (3, &second)] {
        let started = Event::TurnStarted(started.clone());
        begun = evolve(begun, &entry(seq, &program, later(), &started));
    }

    let line = |n: u64| -> Seq { serde_json::from_value(n.into()).unwrap() };
    let turns: BTreeMap<TurnNumber, Seq> =
        BTreeMap::from([(first.turn, line(2)), (second.turn, line(3))]);
    assert_eq!(
        begun,
        Some(Card {
            revision: revision(3),
            turns,
            ..card()
        })
    );
}
