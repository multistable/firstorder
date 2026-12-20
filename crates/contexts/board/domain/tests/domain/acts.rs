// SPDX-License-Identifier: Apache-2.0
//! The acts that a move means, through `decide`: a drag into done closes, a drag into waiting to start accepts and a drag into dropped declines, each judged as its act, and the yes and the no that `accept` and `decline` give.

use firstorder_board_domain::{Acceptance, Card, Decision, Declared, decide};
use wire::Code;
use wire::Open;
use wire::access::{Caller, Role as PersonRole};
use wire::board::Entry;
use wire::board::{
    Assignment, CardAssigned, CardMoved, Command, Event, Grounds, Move, Role, TagAdded,
};

use crate::fixtures::{
    ada, apply, bug, declared, engineer, given, in_role, now, person, refused, reporter,
};

/// Returns a move into `to`, citing nothing.
pub(crate) fn to(to: Role) -> Command {
    Command::Move(Move { to, cites: None })
}

/// Returns the events of `entries`, in order.
fn events(entries: Vec<Entry>) -> Vec<Event> {
    entries.into_iter().map(|line| line.event).collect()
}

/// A drag writes `card.moved`, and `card.assigned` beside it where it gives the card an engineer, but never its act's own event; it is judged as the act that it means: a drag into done closes the card by its role, a drag into waiting to start accepts it, and a laptop never accepts or declines.
///
/// Scenario: an engineer drags the bug from working into done; the engineer drags the bug, which has no engineer, from intake into waiting to start; the reporter drags it from working into done; an engineer's laptop drags it from intake into waiting to start, and into dropped.
///
/// Expected behavior:
/// - the drag into done writes `card.moved` from working into done on their own grounds, and nothing else, and the card is then closed, with no `how`;
/// - the drag into waiting to start writes `card.moved` from intake into waiting to start on their own grounds, then `card.assigned` of the engineer as its mover, and no `card.accepted`; the card is then accepted with no brief, and the engineer is its engineer;
/// - the reporter is refused `not_yours`;
/// - the laptop is refused `person_only` both times.
#[test]
fn a_drag_writes_its_move_and_any_assignment_and_is_judged_as_its_act() {
    let working = in_role(&bug().0, Role::Working);
    let laptop = Caller::Laptop {
        actor: ada(),
        role: PersonRole::Engineer,
    };
    let mut seq = 10;

    let (done, closing) = apply(Some(working), &to(Role::Done), &engineer(), now(), &mut seq);
    let (accepted, accepting) = apply(
        Some(bug().0),
        &to(Role::WaitingToStart),
        &engineer(),
        now(),
        &mut seq,
    );

    let moved = |from, to| {
        Event::CardMoved(CardMoved {
            from: Open::Known(from),
            to: Open::Known(to),
            grounds: Grounds::Own,
        })
    };
    assert_eq!(events(closing), [moved(Role::Working, Role::Done)]);
    assert_eq!(done.unwrap().closed.unwrap().how, None);
    assert_eq!(
        events(accepting),
        [
            moved(Role::Intake, Role::WaitingToStart),
            Event::CardAssigned(CardAssigned {
                engineer: ada(),
                how: Open::Known(Assignment::Mover),
            }),
        ]
    );
    let accepted = accepted.unwrap();
    assert_eq!(
        (accepted.decision, accepted.engineer),
        (
            Decision::Accepted {
                brief_revision: None
            },
            Some(ada())
        )
    );
    let reporter = person(reporter(), PersonRole::Reporter);
    assert_eq!(
        refused(&to(Role::Done), &reporter, Role::Working, &given()),
        Code::NotYours
    );
    assert_eq!(
        refused(&to(Role::WaitingToStart), &laptop, Role::Intake, &given()),
        Code::PersonOnly
    );
    assert_eq!(
        refused(&to(Role::Dropped), &laptop, Role::Intake, &given()),
        Code::PersonOnly
    );
}

/// A tag that says that no one accepts a card refuses a drag that would accept it, until a person takes the card over.
///
/// Scenario: the bug carries the tag `held`, whose acceptance is no one's, and an engineer drags it from intake into waiting to start.
///
/// Expected behavior:
/// - the drag is refused `not_yours`.
#[test]
fn a_tag_that_says_no_one_accepts_refuses_a_drag_that_accepts() {
    let mut nobody = given();
    let held = Declared {
        acceptance: Some(Acceptance::Nobody),
        ..declared()
    };
    nobody.tags.insert("held".parse().unwrap(), held);
    let card = Card {
        tags: [(
            "held".parse().unwrap(),
            TagAdded {
                name: "held".parse().unwrap(),
                plain: false,
            },
        )]
        .into(),
        ..bug().0
    };

    let accept = decide(
        Some(&card),
        &to(Role::WaitingToStart),
        &engineer(),
        &nobody,
        now(),
    );

    assert_eq!(accept.unwrap_err().code(), Code::NotYours);
}
