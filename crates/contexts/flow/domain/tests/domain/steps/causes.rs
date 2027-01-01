// SPDX-License-Identifier: Apache-2.0
//! The cause of a stop: the line (of the log) that put on the card the hold that stops its turn, and none where something of the card's else stops it. That of a stop by its organisation's pause alone is in `steps`.

use firstorder_flow_domain::{Situation, Step};
use wire::Open;
use wire::access::Kind;
use wire::board::{Role, TagAdded, TagId, TagRemoved};
use wire::flow::{Ending, Occasion};
use wire::log::Event;

use crate::fixtures::{
    Log, at, attempt, begun, claimed, declined, ended, held, next_step, paused, person, sample,
    seq, situation, started, stopping, turn,
};

/// Returns the line (of the log) that puts the tag `id` on the card in effect.
fn added(id: &str) -> Event {
    Event::TagAdded(TagAdded {
        tag: id.parse().unwrap(),
        plain: false,
        reason: None,
    })
}

/// Returns the line (of the log) that puts the tag `id` on the card plain, as one that no policy declares.
fn added_plain(id: &str) -> Event {
    Event::TagAdded(TagAdded {
        tag: id.parse().unwrap(),
        plain: true,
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

/// A hold of turns that is put on a card where it stands already stops nothing twice: a turn that stops by it goes on stopping.
///
/// Scenario: a build's turn is begun and claimed at noon; `paused` is added to its card, and the turn is asked to stop; and `paused` is added again, as a second person's pause adds it. The card is asked its step a minute after noon, before the second line of the tag and after it.
///
/// Expected behavior:
/// - both times it waits until four hours after noon, the limit of the turn, and asks nothing to stop.
#[test]
fn a_hold_put_on_again_while_it_stands_stops_no_turn_twice() {
    let asked = Log::default()
        .program(started(1, 1, Kind::Build))
        .program(claimed(1, 1))
        .person(0, added("paused"))
        .program(stopping(1, 1));
    let again = asked.clone().person(0, added("paused"));
    let card = held_by(Role::Working, &["paused"]);

    let steps = [asked, again].map(|log| next_step(&log.run(), &card, at(60)));

    let until = Some(at(4 * 3_600));
    assert_eq!(steps, [Step::Wait { until }, Step::Wait { until }]);
}

/// A stop by a hold of turns names the line (of the log) that put the hold's tag on the card in effect, the first that did since the tag was last off it, and of several holds the earliest; and a stop for anything else names none.
///
/// Scenario: a build's turn goes, by the line 1. On one card `heavy`, which holds nothing, is added by the line 2 and `paused` by the line 3; on one `zeal` is added by the line 2 and `paused` by the line 3, and both hold its turns, in the order of their ids, `paused` first; on one `paused` is added by the line 2, removed by the line 3 and added again by the line 4; on one `paused` is added by the line 2 and again, as a second person's pause adds it, by the line 3; on one `paused` is added plain by the line 2, which holds nothing, and in effect by the line 3; and on one of a paused organisation `paused` is added by the line 2. A card whose turns `paused` holds, by the line 2, is held by a person too, and one is done too. Each is asked its step a minute after noon.
///
/// Expected behavior:
/// - each stops the turn 1 at its first attempt;
/// - the first names the line 3; the second the line 2; the third the line 4; the fourth the line 2; the fifth the line 3; and the sixth the line 2, and not the one that paused the organisation;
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
            with(&[added("zeal"), added("paused")]),
            working(&["paused", "zeal"]),
            Some(2),
        ),
        (
            "put on again",
            with(&[added("paused"), removed("paused"), added("paused")]),
            working(&["paused"]),
            Some(4),
        ),
        (
            "put on by a second person too",
            with(&[added("paused"), added("paused")]),
            working(&["paused"]),
            Some(2),
        ),
        (
            "given effect after it was put on plain",
            with(&[added_plain("paused"), added("paused")]),
            working(&["paused"]),
            Some(3),
        ),
        (
            "in a paused organisation",
            with(&[added("paused")]),
            paused(working(&["paused"])),
            Some(2),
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
