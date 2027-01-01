// SPDX-License-Identifier: Apache-2.0
//! The folds that change a card's role: a move, a close and a reopen.

use std::collections::BTreeMap;

use firstorder_board_domain::{Attempt, Card, Closed, Comment, Decision, Standing};
use serde_json::json;
use wire::Open;
use wire::access::{Caller, Kind, Role as PersonRole};
use wire::board::{
    Addressee, CardClosed, CardMoved, CardReopened, Closing, Grounds, Role, Via, Why,
};
use wire::log::Event;

use super::{card, fold, later, revision};
use crate::fixtures::{ada, at, engineer, id, now, person, reporter, stop, turn};

/// Returns `card.moved` from `from` into `to`, on the mover's own grounds.
fn moved(from: Role, to: Role) -> Event {
    Event::CardMoved(CardMoved {
        from: Open::Known(from),
        to: Open::Known(to),
        grounds: Grounds::Own,
    })
}

/// Returns the card written by hand in `role`, with `decision`, closed where `closed` says.
fn standing(role: Role, decision: Decision, closed: Option<Closed>) -> Card {
    Card {
        role: Open::Known(role),
        decision,
        closed,
        ..card()
    }
}

/// `card.moved` puts the card in its role, closes it in done or dropped and opens it elsewhere, and accepts or declines a card that leaves a role that waits for a yes, whatever was decided before: the last yes or no stands, and a yes on a card that is accepted already keeps its acceptance.
///
/// Scenario: a card that awaits a decision moves from intake into waiting to start, and from intake into dropped; an accepted card moves from working into done; a card closed this morning moves from done into working; a declined card moves from waiting for a yes into waiting to start; a card accepted at the brief's revision 3 moves from intake into waiting to start, and another from intake into dropped.
///
/// Expected behavior:
/// - the first is in waiting to start and accepted with no brief, open;
/// - the second is in dropped and declined, closed by the line's actor, through its door and at its time, with no `how` and no reason;
/// - the third is in done, closed so too, and still accepted;
/// - the fourth is in working and open;
/// - the fifth is in waiting to start and accepted with no brief;
/// - the sixth is in waiting to start and still accepted at revision 3 of the brief;
/// - the seventh is in dropped and declined, closed as the second is;
/// - each is at revision 2.
#[test]
fn card_moved_enters_its_role_and_means_its_act() {
    let accepted = Decision::Accepted {
        brief_revision: None,
    };
    let at_three = Decision::Accepted {
        brief_revision: Some(revision(3)),
    };
    let closed_now = Some(Closed {
        stop: stop(&engineer(), later(), None),
        how: None,
    });
    let morning = Some(Closed {
        stop: stop(&engineer(), at("2026-12-19T09:00:00Z"), None),
        how: Some(Open::Known(Closing::Merged)),
    });
    let cases = [
        (
            standing(Role::Intake, Decision::Awaited, None),
            moved(Role::Intake, Role::WaitingToStart),
            standing(Role::WaitingToStart, accepted, None),
        ),
        (
            standing(Role::Intake, Decision::Awaited, None),
            moved(Role::Intake, Role::Dropped),
            standing(Role::Dropped, Decision::Declined, closed_now.clone()),
        ),
        (
            standing(Role::Working, accepted, None),
            moved(Role::Working, Role::Done),
            standing(Role::Done, accepted, closed_now.clone()),
        ),
        (
            standing(Role::Done, accepted, morning),
            moved(Role::Done, Role::Working),
            standing(Role::Working, accepted, None),
        ),
        (
            standing(Role::WaitingForYes, Decision::Declined, None),
            moved(Role::WaitingForYes, Role::WaitingToStart),
            standing(Role::WaitingToStart, accepted, None),
        ),
        (
            standing(Role::Intake, at_three, None),
            moved(Role::Intake, Role::WaitingToStart),
            standing(Role::WaitingToStart, at_three, None),
        ),
        (
            standing(Role::Intake, at_three, None),
            moved(Role::Intake, Role::Dropped),
            standing(Role::Dropped, Decision::Declined, closed_now),
        ),
    ];

    for (start, line, expected) in cases {
        let folded = fold(Some(start), &engineer(), &line);

        assert_eq!(
            folded,
            Some(Card {
                revision: revision(2),
                ..expected
            }),
            "{line:?}"
        );
    }
}

/// The reporter's move of their card into dropped withdraws it, their own or a turn's that cites their words: it closes the card, and decides nothing; a turn's move that cites anyone else's words declines it. The platform's moves decide nothing, whatever their reason.
///
/// Scenario: a card that awaits a decision, with the reporter's comment 32 and ada's comment 33, moves from intake into dropped: by its reporter, on their own grounds; by a build's turn citing comment 32; by the platform, because the reporter withdrew it; by a build's turn citing comment 33; and by the platform, because a person declined it.
///
/// Expected behavior:
/// - after each it is in dropped, closed by whoever moved it, through their door and at the line's time, with no `how`, at revision 2;
/// - after the turn's move citing comment 33 it is declined, and after each other it still awaits a decision.
#[test]
fn the_reporters_move_into_dropped_withdraws_the_card_whoever_brings_it() {
    let said = |author| Comment {
        author,
        via: Open::Known(Via::Page),
        at: now(),
        reply_to: None,
        to: Open::Known(Addressee::Everyone),
        private: false,
        body: "Drop it.".to_owned(),
        revision: revision(1),
        standing: Standing::Stands,
    };
    let start = Card {
        comments: BTreeMap::from([(id(32), said(reporter())), (id(33), said(ada()))]),
        ..standing(Role::Intake, Decision::Awaited, None)
    };
    let dropped = |grounds| {
        Event::CardMoved(CardMoved {
            from: Open::Known(Role::Intake),
            to: Open::Known(Role::Dropped),
            grounds,
        })
    };
    let platform = Caller::Platform { actor: id(70) };
    let build = turn(Kind::Build, Attempt::Live);
    let the_reporter = person(reporter(), PersonRole::Reporter);
    let ended = |decision, by: &Caller| Card {
        revision: revision(2),
        ..Card {
            role: Open::Known(Role::Dropped),
            decision,
            closed: Some(Closed {
                stop: stop(by, later(), None),
                how: None,
            }),
            ..start.clone()
        }
    };

    let own = fold(
        Some(start.clone()),
        &the_reporter,
        &moved(Role::Intake, Role::Dropped),
    );
    let relayed = fold(
        Some(start.clone()),
        &build,
        &dropped(Grounds::Cited(id(32))),
    );
    let said = |why| dropped(Grounds::Platform(Open::Known(why)));
    let recorded = fold(Some(start.clone()), &platform, &said(Why::Withdrawn));
    let declined = fold(
        Some(start.clone()),
        &build,
        &dropped(Grounds::Cited(id(33))),
    );
    let by_the_platform = fold(Some(start.clone()), &platform, &said(Why::Declined));

    let waits = |by| Some(ended(Decision::Awaited, by));
    assert_eq!(own, waits(&the_reporter));
    assert_eq!(relayed, waits(&build));
    assert_eq!(recorded, waits(&platform));
    assert_eq!(declined, Some(ended(Decision::Declined, &build)));
    assert_eq!(by_the_platform, waits(&platform));
}

/// `card.closed` puts the card in the role that its `how` names and closes it with that `how`; a `how` that this program does not know closes it in its role.
///
/// Scenario: a working card is closed as merged; another as not planned; another with a `how` that a newer program wrote.
///
/// Expected behavior:
/// - the first is in done, closed as merged, by the line's actor, through its door, at its time and for its words;
/// - the second is in dropped, closed as not planned;
/// - the third stays working, closed with the `how` as it came;
/// - each is at revision 2, its decision untouched.
#[test]
fn card_closed_enters_the_role_that_its_how_names() {
    let unknown: Open<Closing> = serde_json::from_value(json!("archived")).unwrap();
    let closed = |how: Open<Closing>| {
        Event::CardClosed(CardClosed {
            how,
            words: Some("Shipped.".to_owned()),
        })
    };
    let at_later = |how| {
        Some(Closed {
            stop: stop(&engineer(), later(), Some("Shipped.")),
            how: Some(how),
        })
    };
    let cases = [
        (Open::Known(Closing::Merged), Role::Done),
        (Open::Known(Closing::NotPlanned), Role::Dropped),
        (unknown, Role::Working),
    ];

    for (how, role) in cases {
        let start = standing(Role::Working, Decision::Awaited, None);

        let folded = fold(Some(start), &engineer(), &closed(how.clone()));

        assert_eq!(
            folded,
            Some(Card {
                revision: revision(2),
                ..standing(role, Decision::Awaited, at_later(how.clone()))
            }),
            "{how:?}"
        );
    }
}

/// `card.reopened` takes a card that was done back to working, and one that was dropped back to intake; each keeps its decision, since a reopen unsets nothing, and both are open again.
///
/// Scenario: an accepted card closed in done is reopened; a declined card closed in dropped is reopened.
///
/// Expected behavior:
/// - the first is in working, open and still accepted;
/// - the second is in intake, open and still declined;
/// - each is at revision 2.
#[test]
fn card_reopened_takes_done_to_working_and_dropped_to_intake() {
    let accepted = Decision::Accepted {
        brief_revision: None,
    };
    let closed = Some(Closed {
        stop: stop(&engineer(), at("2026-12-19T09:00:00Z"), None),
        how: None,
    });
    let reopened = Event::CardReopened(CardReopened {
        reason: "It came back.".to_owned(),
    });
    let cases = [
        (
            standing(Role::Done, accepted, closed.clone()),
            standing(Role::Working, accepted, None),
        ),
        (
            standing(Role::Dropped, Decision::Declined, closed),
            standing(Role::Intake, Decision::Declined, None),
        ),
    ];

    for (start, expected) in cases {
        let folded = fold(Some(start), &engineer(), &reopened);

        assert_eq!(
            folded,
            Some(Card {
                revision: revision(2),
                ..expected
            })
        );
    }
}
