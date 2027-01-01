// SPDX-License-Identifier: Apache-2.0
//! The folds of the flow's lines (of the log) about a card: each counts a revision, and changes nothing else of the card, but a turn's start, which the card keeps by the turn's number, with the most restricted data that a turn of its kind began under, and that a consult went unanswered, whose fold is in `consults`.

use std::collections::{BTreeMap, BTreeSet};

use firstorder_board_domain::{Card, MayRead, evolve};
use serde_json::json;
use wire::Sample;
use wire::access::{Caller, Classification};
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
/// Scenario: the program writes the start of the card's first turn, an investigation's that may read restricted data, as the line 2, and then that of its second, alike.
///
/// Expected behavior:
/// - the card is as it was, one revision on for each, and holds under each number the line of its start, with what an investigation's began under.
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
            began_under: MayRead {
                build: Classification::Public,
                investigate: Classification::Restricted,
            },
            ..card()
        })
    );
}

/// A card keeps, for each kind of session, the most restricted data that its turns of that kind began under, which a later turn that began under less takes nothing from: so a policy that is lowered opens nothing on a card where one began while it might read private data.
///
/// Scenario: turns start on a card, each of a kind and under what its line says: none; an investigation under restricted data and then one under internal data; one under internal data and then one under confidential data; an investigation, and a build, whose line says nothing, as an older release wrote it; an investigation whose line names a classification, and a turn whose line names a kind, that this release does not know; and a build and an investigation, each under internal data.
///
/// Expected behavior:
/// - the card keeps what this test writes beside each: public data, the least, for a kind of which no turn began; restricted data for the investigation whose line says nothing or what is not known, and internal data for such a build; and nothing of the turn of a kind that is not known.
#[test]
fn a_card_keeps_the_most_restricted_that_the_turns_of_each_kind_began_under() {
    let public = Classification::Public;
    let internal = Classification::Internal;
    let confidential = Classification::Confidential;
    let restricted = Classification::Restricted;
    let investigates = |class: Classification| (json!("investigate"), json!(class));
    let program = Caller::Platform { actor: id(9) };

    for (starts, build, investigate) in [
        (Vec::new(), public, public),
        (
            vec![investigates(restricted), investigates(internal)],
            public,
            restricted,
        ),
        (
            vec![investigates(internal), investigates(confidential)],
            public,
            confidential,
        ),
        (
            vec![(json!("investigate"), json!(null))],
            public,
            restricted,
        ),
        (vec![(json!("build"), json!(null))], internal, public),
        (
            vec![(json!("investigate"), json!("secret"))],
            public,
            restricted,
        ),
        (vec![(json!("review"), json!(restricted))], public, public),
        (
            vec![(json!("build"), json!(internal)), investigates(internal)],
            internal,
            internal,
        ),
    ] {
        let begun = starts.iter().fold(card(), |card, (kind, class)| {
            let started = TurnStarted {
                kind: serde_json::from_value(kind.clone()).unwrap(),
                may_read: serde_json::from_value(class.clone()).unwrap(),
                ..TurnStarted::samples().swap_remove(0)
            };
            fold(Some(card), &program, &Event::TurnStarted(started)).unwrap()
        });

        let kept = MayRead { build, investigate };
        assert_eq!(begun.began_under, kept, "{starts:?}");
    }
}
