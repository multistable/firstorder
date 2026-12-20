// SPDX-License-Identifier: Apache-2.0
//! The acts that a move means, through `decide`: a drag into done closes, a drag into waiting to start accepts and a drag into dropped declines, each judged as its act, and the yes and the no that `accept` and `decline` give.

use std::num::NonZeroU32;

use firstorder_board_domain::{
    Acceptance, Attempt, Author, Card, Decision, Declared, Given, decide,
};
use serde_json::json;
use wire::access::{Caller, Kind, Role as PersonRole};
use wire::board::{
    Accept, Assignment, CardAccepted, CardAssigned, CardDeclined, CardMoved, Check, CheckState,
    CheckWaived, Command, Comment, Decline, Entry, Event, Grounds, Move, Role, Subject, TagAdded,
    Waive,
};
use wire::{Code, Open};

use crate::fixtures::{
    ada, apply, bug, declared, engineer, given, id, in_role, now, person, refused, reporter, turn,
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

/// Returns the bug in intake with three comments: 31 by an owner who is not among the round robin's engineers, 32 by the reporter and 33 by the engineer ada.
fn commented() -> Card {
    let mut seq = 1;
    let mut card = Some(bug().0);
    let authors = [
        (31, person(id(5), PersonRole::Owner)),
        (32, person(reporter(), PersonRole::Reporter)),
        (33, engineer()),
    ];
    for (n, author) in authors {
        let said = Command::Comment(Comment {
            comment: id(n),
            body: "Go ahead with it.".to_owned(),
            to: None,
            private: None,
            reply_to: None,
        });
        card = apply(card, &said, &author, now(), &mut seq).0;
    }
    card.unwrap()
}

/// Returns what `command` by `caller`, citing words of the sort `by`, meets on `card`: `ok` where it is written, else its refusal's code.
fn met(card: &Card, command: &Command, caller: &Caller, by: Author) -> String {
    let given = Given {
        cited: Some(by),
        ..given()
    };
    match decide(Some(card), command, caller, &given, now()) {
        Ok(_) => "ok".to_owned(),
        Err(refusal) => json!(refusal.code()).as_str().unwrap().to_owned(),
    }
}

/// One yes, or one no, is judged alike whether it comes as a move or as `accept` or `decline`: an owner's words count as an engineer's by their role, whether or not the round robin lists them, and a laptop's session never says yes or no, citing or not.
///
/// Scenario: the bug in intake carries an owner's comment, the reporter's and an engineer's. A build's turn cites the owner's words, then the reporter's, to accept the card, by a move into waiting to start and by `accept`; it cites the reporter's to decline it, by a move into dropped and by `decline`. An engineer's laptop cites the engineer's words to accept and to decline the card, both ways.
///
/// Expected behavior:
/// - the turn citing the owner accepts, both ways;
/// - the turn citing the reporter to accept is refused `not_an_engineer`, both ways;
/// - the turn citing the reporter to decline declines, both ways;
/// - the laptop is refused `person_only`, all four ways.
#[test]
fn one_yes_is_judged_alike_by_a_move_and_by_accept() {
    let card = commented();
    let build = turn(Kind::Build, Attempt::Live);
    let laptop = Caller::Laptop {
        actor: ada(),
        role: PersonRole::Engineer,
    };
    let first = NonZeroU32::MIN;
    let moving = |to, n| {
        Command::Move(Move {
            to,
            cites: Some(id(n)),
        })
    };
    let accept = |n| {
        Command::Accept(Accept {
            brief_revision: first,
            cites: Some(id(n)),
        })
    };
    let decline = |n| {
        Command::Decline(Decline {
            brief_revision: first,
            cites: Some(id(n)),
            reason: "The reporter withdrew it.".to_owned(),
        })
    };
    let owner = Author::Person(PersonRole::Owner);
    let reporters = Author::Person(PersonRole::Reporter);
    let engineers = Author::Person(PersonRole::Engineer);
    let cases = [
        (
            &build,
            moving(Role::WaitingToStart, 31),
            accept(31),
            owner,
            "ok",
        ),
        (
            &build,
            moving(Role::WaitingToStart, 32),
            accept(32),
            reporters,
            "not_an_engineer",
        ),
        (
            &build,
            moving(Role::Dropped, 32),
            decline(32),
            reporters,
            "ok",
        ),
        (
            &laptop,
            moving(Role::WaitingToStart, 33),
            accept(33),
            engineers,
            "person_only",
        ),
        (
            &laptop,
            moving(Role::Dropped, 33),
            decline(33),
            engineers,
            "person_only",
        ),
    ];

    for (caller, as_a_move, as_an_act, by, expected) in cases {
        let moved = met(&card, &as_a_move, caller, by);
        let acted = met(&card, &as_an_act, caller, by);

        assert_eq!(
            (moved.as_str(), acted.as_str()),
            (expected, expected),
            "{as_an_act:?}"
        );
    }
}

/// Returns the bug of [`commented`], carrying the check `lint` as a build's turn set it, failing.
fn failing_lint() -> Card {
    let mut seq = 10;
    let failing = Command::Check(Check {
        check: "lint".parse().unwrap(),
        subject: Subject::Card,
        state: CheckState::Failed,
        detail: None,
        url: None,
    });
    let build = turn(Kind::Build, Attempt::Live);
    apply(Some(commented()), &failing, &build, now(), &mut seq)
        .0
        .unwrap()
}

/// Returns a move into working, an acceptance, a decline and a waiver of `lint`, each citing comment `n`.
fn cited_acts(n: u128) -> [Command; 4] {
    let first = NonZeroU32::MIN;
    [
        Command::Move(Move {
            to: Role::Working,
            cites: Some(id(n)),
        }),
        Command::Accept(Accept {
            brief_revision: first,
            cites: Some(id(n)),
        }),
        Command::Decline(Decline {
            brief_revision: first,
            cites: Some(id(n)),
            reason: "Not ours to fix.".to_owned(),
        }),
        Command::Waive(Waive {
            check: "lint".parse().unwrap(),
            subject: Subject::Card,
            reason: "It runs in the nightly job.".to_owned(),
            cites: Some(id(n)),
        }),
    ]
}

/// A person acts by their own right: a comment that they cite must stand on the card, and is never written as the grounds of their act.
///
/// Scenario: the bug in intake carries the engineer's comment 33 and the check `lint`, which a build's turn set failing. The engineer moves it into working, accepts it, declines it and waives `lint`, each citing comment 33, then each citing comment 99, which is not on the card.
///
/// Expected behavior:
/// - citing comment 33, the move writes `card.moved` on the engineer's own grounds, the acceptance `card.accepted` and the waiver `check.waived`, each with no citation, and the decline `card.declined` with none;
/// - citing comment 99, each of the four is refused `not_on_card`.
#[test]
fn a_persons_citation_must_stand_on_the_card_and_their_grounds_are_their_own() {
    let card = failing_lint();
    let written = |command: &Command| -> Vec<Event> {
        decide(Some(&card), command, &engineer(), &given(), now())
            .unwrap()
            .into_iter()
            .map(|line| line.event)
            .collect()
    };
    let [moving, accepting, declining, waiving] = cited_acts(33);

    assert_eq!(
        written(&moving),
        [Event::CardMoved(CardMoved {
            from: Open::Known(Role::Intake),
            to: Open::Known(Role::Working),
            grounds: Grounds::Own,
        })]
    );
    assert_eq!(
        written(&accepting),
        [Event::CardAccepted(CardAccepted {
            brief_revision: None,
            cites: None,
        })]
    );
    assert_eq!(
        written(&declining),
        [Event::CardDeclined(CardDeclined {
            brief_revision: None,
            cites: None,
            reason: "Not ours to fix.".to_owned(),
        })]
    );
    assert_eq!(
        written(&waiving),
        [Event::CheckWaived(CheckWaived {
            check: "lint".parse().unwrap(),
            subject: Open::Known(Subject::Card),
            reason: "It runs in the nightly job.".to_owned(),
            cites: None,
        })]
    );
    for command in cited_acts(99) {
        let refused = decide(Some(&card), &command, &engineer(), &given(), now());

        assert_eq!(refused.unwrap_err().code(), Code::NotOnCard, "{command:?}");
    }
}
