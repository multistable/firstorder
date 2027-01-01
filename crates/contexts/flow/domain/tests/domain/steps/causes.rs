// SPDX-License-Identifier: Apache-2.0
//! The cause of a stop: the line (of the log) that put on the card the hold that stops its turn, and none where something else stops it.

use firstorder_flow_domain::{Situation, Step};
use wire::Open;
use wire::access::Kind;
use wire::board::{Role, TagAdded, TagId, TagRemoved};
use wire::flow::{Ending, Occasion};
use wire::log::Event;

use crate::fixtures::{
    Log, at, attempt, begun, declined, ended, held, next_step, person, sample, seq, situation,
    started, turn,
};

/// Returns the line (of the log) that puts the tag `id` on the card.
fn added(id: &str) -> Event {
    Event::TagAdded(TagAdded {
        tag: id.parse().unwrap(),
        plain: false,
        reason: None,
    })
}

/// Returns the line (of the log) that takes the tag `id` off the card.
fn removed(id: &str) -> Event {
    Event::TagRemoved(TagRemoved {
        tag: id.parse().unwrap(),
        reason: None,
    })
}

/// Returns the situation of a card in `role` whose turns the tags `ids` hold.
fn held_by(role: Role, ids: &[&str]) -> Situation {
    let ids = ids.iter().map(|id| id.parse::<TagId>().unwrap());
    Situation {
        turns_held_by: ids.collect(),
        ..situation(role)
    }
}

/// A turn that tells a decline is stopped by a hold of turns alone, though its card is closed, and its stop names the line (of the log) that put the hold's tag on the card.
///
/// Scenario: a card is investigated, by the lines 1 and 2, and declined, by the line 3, which drops it; the turn 2, which tells the decline, goes, by the line 4; and `paused`, which holds the card's turns, is added by the line 5. The card is asked its step a minute after noon.
///
/// Expected behavior:
/// - it stops the turn 2 at its first attempt, and names the line 5.
#[test]
fn a_hold_that_stops_the_telling_of_a_decline_is_named_on_its_closed_card() {
    let telling = Log::default()
        .program(started(1, 1, Kind::Investigate))
        .program(ended(1, 1, Ending::Completed))
        .person(0, sample("card.declined"))
        .program(begun(2, 1, Kind::Investigate, Occasion::Declined))
        .person(0, added("paused"));

    assert_eq!(
        next_step(&telling.run(), &held(declined(Role::Dropped)), at(60)),
        Step::Stop {
            turn: turn(2),
            attempt: attempt(1),
            cause: Some(seq(5)),
        }
    );
}

/// A stop by a hold of turns names the line (of the log) that put the hold's tag on the card, the last that did, and of several holds the earliest; and a stop for anything else names none.
///
/// Scenario: a build's turn goes, by the line 1. On one card `heavy`, which holds nothing, is added by the line 2 and `paused` by the line 3; on one `quarantined` is added by the line 2 and `paused` by the line 3, and both hold its turns, in the order of their ids, `paused` first; on one `paused` is added by the line 2, removed by the line 3 and added again by the line 4. A card whose turns `paused` holds, by the line 2, is held by a person too, and one is done too. Each is asked its step a minute after noon.
///
/// Expected behavior:
/// - each stops the turn 1 at its first attempt;
/// - the first names the line 3; the second the line 2; and the third the line 4;
/// - the card that a person holds, and the one that is done, name none.
#[test]
fn a_stop_names_the_line_that_put_on_the_hold_that_stops_the_turn() {
    let going = Log::default().program(started(1, 1, Kind::Build));
    let with = |events: &[Event]| {
        let log = events.iter().cloned();
        log.fold(going.clone(), |log, event| log.person(0, event))
    };
    let working = |ids| held_by(Role::Working, ids);
    let taken = Situation {
        holder: Open::Known(person()),
        ..working(&["paused"])
    };
    let cases = [
        (
            "beside a tag that holds nothing",
            with(&[added("heavy"), added("paused")]),
            working(&["paused"]),
            Some(3),
        ),
        (
            "beside an earlier hold",
            with(&[added("quarantined"), added("paused")]),
            working(&["paused", "quarantined"]),
            Some(2),
        ),
        (
            "put on again",
            with(&[added("paused"), removed("paused"), added("paused")]),
            working(&["paused"]),
            Some(4),
        ),
        (
            "on a card that a person took",
            with(&[added("paused")]),
            taken,
            None,
        ),
        (
            "on a done card",
            with(&[added("paused")]),
            held_by(Role::Done, &["paused"]),
            None,
        ),
    ];

    for (name, log, situation, cause) in cases {
        assert_eq!(
            next_step(&log.run(), &situation, at(60)),
            Step::Stop {
                turn: turn(1),
                attempt: attempt(1),
                cause: cause.map(seq),
            },
            "{name}"
        );
    }
}
