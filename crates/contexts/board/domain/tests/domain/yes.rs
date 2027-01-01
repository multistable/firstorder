// SPDX-License-Identifier: Apache-2.0
//! A yes and a no, through `decide`: one judgement of a yes, whether a move or `accept` brings it, an agent that never says either, and a tag that says that no one accepts.

#[cfg(test)]
mod after_a_no;
#[cfg(test)]
mod matrix;

use std::num::NonZeroU32;

use firstorder_board_domain::{
    Acceptance, Attempt, Card, Decision, Declared, Given, Setter, TagType, decide, evolve,
};
use serde_json::json;
use wire::access::{Caller, Kind, Role as PersonRole};
use wire::board::{
    Accept, Assignment, CardAccepted, CardAssigned, CardMoved, Command, Decline, Grounds, Holder,
    Move, Role, Tag, TagAdded,
};
use wire::log::Event;
use wire::{Code, Open};

use crate::acts::to;
use crate::fixtures::{
    ada, bug, code_of, decided, declared, engineer, entry, given, grace, id, now, person, reporter,
    turn,
};

/// One judgement of a yes holds for both ways of saying it: a tag that says that no one accepts a card refuses a person's drag and `accept` until a person takes the card over; it refuses no decline.
///
/// Scenario: the bug in intake carries the tag `held`, whose acceptance is no one's. An engineer drags it into waiting to start, accepts it and declines it. Then grace takes the card over, and the engineer drags it and accepts it.
///
/// Expected behavior:
/// - the engineer's drag and `accept` are refused `not_yours`;
/// - the engineer's decline is written;
/// - once grace holds the card, the drag and the `accept` are written.
#[test]
fn a_tag_that_says_no_one_accepts_refuses_every_yes_until_a_person_holds_the_card() {
    let (card, nobody) = accepted_by_no_one();
    let held_by_grace = Card {
        holder: Open::Known(Holder::Person { actor: grace() }),
        ..card.clone()
    };
    let cases = [
        (&card, to(Role::WaitingToStart), "not_yours"),
        (&card, accept(), "not_yours"),
        (&card, decline(), "ok"),
        (&held_by_grace, to(Role::WaitingToStart), "ok"),
        (&held_by_grace, accept(), "ok"),
    ];

    for (on, command, expected) in cases {
        let met = match decide(Some(on), &command, &engineer(), &nobody, now()) {
            Ok(_) => "ok".to_owned(),
            Err(refusal) => json!(refusal.code()).as_str().unwrap().to_owned(),
        };

        assert_eq!(met, expected, "{command:?}");
    }
}

/// A tag that says that no one accepts a card refuses every yes whatever was decided: on a card that carries a yes, and on one that carries a no.
///
/// Scenario: the bug in intake carries the tag `held`, whose acceptance is no one's; one copy is accepted, another declined. An engineer drags each into waiting to start, and accepts each.
///
/// Expected behavior:
/// - on each card, the drag and `accept` are refused `not_yours`: the tag is judged before an `accept` to an accepted card is refused as a duplicate.
#[test]
fn a_tag_that_says_no_one_accepts_refuses_a_yes_whatever_was_decided() {
    let (card, nobody) = accepted_by_no_one();
    let decided_cards = [
        Decision::Accepted {
            brief_revision: None,
        },
        Decision::Declined,
    ]
    .map(|decision| Card {
        decision,
        ..card.clone()
    });

    let met = decided_cards.map(|card| {
        [to(Role::WaitingToStart), accept()].map(|command| {
            decide(Some(&card), &command, &engineer(), &nobody, now())
                .unwrap_err()
                .code()
        })
    });

    assert_eq!(
        met,
        [
            [Code::NotYours, Code::NotYours],
            [Code::NotYours, Code::NotYours]
        ]
    );
}

/// Returns the bug in intake carrying the tag `held`, and the given facts whose policy says of that tag that no one accepts a card that carries it.
fn accepted_by_no_one() -> (Card, Given) {
    let mut nobody = given();
    let held = Declared {
        acceptance: Some(Acceptance::Nobody),
        ..declared()
    };
    nobody.tags.insert("held".parse().unwrap(), held);
    let mut card = bug().0;
    card.tags.insert(
        "held".parse().unwrap(),
        TagAdded {
            tag: "held".parse().unwrap(),
            plain: false,
            reason: None,
        },
    );
    (card, nobody)
}

/// Returns an acceptance at the first revision of the brief.
fn accept() -> Command {
    Command::Accept(Accept {
        brief_revision: NonZeroU32::MIN,
    })
}

/// Returns a decline at the first revision of the brief.
fn decline() -> Command {
    Command::Decline(Decline {
        brief_revision: NonZeroU32::MIN,
        reason: "Not ours to fix.".to_owned(),
    })
}

/// Returns what `command` by `caller` writes on the bug in intake, and the decision of the card that it folds into; or the code of its refusal.
fn met(command: &Command, caller: &Caller) -> Result<(Vec<Event>, Decision), Code> {
    decided(&bug().0, command, caller).map(|(events, folded)| (events, folded.decision))
}

/// Returns an engineer's laptop.
fn laptop() -> Caller {
    Caller::Laptop {
        actor: ada(),
        role: PersonRole::Engineer,
    }
}

/// One yes is judged alike whether it comes as a move or as `accept`, and each writes its own event: an owner says yes as an engineer does, by their role, whether or not the round robin lists them, and a reporter does not; a laptop's session and a turn never say yes.
///
/// Scenario: on the bug in intake, an owner who is not among the round robin's engineers accepts the card, by a move into waiting to start and by `accept`; so do the reporter, an engineer's laptop and a build's turn, both ways.
///
/// Expected behavior:
/// - the owner's move writes `card.moved` on their own grounds and `card.assigned` of ada by the round robin; their `accept`, `card.accepted` at no brief, citing nothing; each folds into a card accepted at no brief;
/// - the reporter is refused `not_yours`, both ways;
/// - the laptop is refused `person_only`, both ways;
/// - the turn's move is refused `person_acceptance`, and its `accept` `person_only`.
#[test]
fn one_yes_is_judged_alike_by_a_move_and_by_accept() {
    let owner = person(id(5), PersonRole::Owner);
    let the_reporter = person(reporter(), PersonRole::Reporter);
    let build = turn(Kind::Build, Attempt::Live);
    let yes = Decision::Accepted {
        brief_revision: None,
    };
    let moved = Event::CardMoved(CardMoved {
        from: Open::Known(Role::Intake),
        to: Open::Known(Role::WaitingToStart),
        grounds: Grounds::Own,
    });
    let assigned = Event::CardAssigned(CardAssigned {
        engineer: ada(),
        how: Open::Known(Assignment::RoundRobin),
    });
    let accepted = Event::CardAccepted(CardAccepted {
        brief_revision: None,
        cites: None,
    });

    let [owners, others @ ..] = [&owner, &the_reporter, &laptop(), &build].map(|caller| {
        [
            met(&to(Role::WaitingToStart), caller),
            met(&accept(), caller),
        ]
    });

    assert_eq!(
        owners,
        [Ok((vec![moved, assigned], yes)), Ok((vec![accepted], yes))]
    );
    assert_eq!(
        others,
        [
            [Err(Code::NotYours), Err(Code::NotYours)],
            [Err(Code::PersonOnly), Err(Code::PersonOnly)],
            [Err(Code::PersonAcceptance), Err(Code::PersonOnly)],
        ]
    );
}

/// Neither a turn nor a laptop's session declines a card, by a move into dropped or by `decline`: a no is a person's own.
///
/// Scenario: on the bug in intake, a build's turn and an engineer's laptop each move it into dropped, and send `decline`.
///
/// Expected behavior:
/// - the turn's move is refused `person_column`, and its `decline` `person_only`;
/// - the laptop is refused `person_only`, both ways.
#[test]
fn neither_a_turn_nor_a_laptop_declines() {
    let build = turn(Kind::Build, Attempt::Live);

    let refused = [&build, &laptop()]
        .map(|caller| [met(&to(Role::Dropped), caller), met(&decline(), caller)]);

    assert_eq!(
        refused,
        [
            [Err(Code::PersonColumn), Err(Code::PersonOnly)],
            [Err(Code::PersonOnly), Err(Code::PersonOnly)],
        ]
    );
}

/// Returns the kinds of what `command` by `caller` writes on `card`, decided with `given`, and the card that they fold into; or the code of its refusal.
fn step(
    card: &Card,
    command: &Command,
    caller: &Caller,
    given: &Given,
) -> Result<(Vec<&'static str>, Card), Code> {
    let written =
        decide(Some(card), command, caller, given, now()).map_err(|refused| code_of(&refused))?;
    let kinds = written.iter().map(|line| line.event.kind()).collect();
    let folded = written
        .iter()
        .zip(20_u64..)
        .fold(card.clone(), |card, (line, seq)| {
            evolve(Some(card), &entry(seq, caller, now(), &line.event)).unwrap()
        });
    Ok((kinds, folded))
}

/// A tag's setter sets all that the tag carries, as the policy declares it, its word on the type's gate and on who accepts among it: board holds a caller to the policy's setters without judging them. So a kind of turn that the policy names a setter of a tag that says that a bug waits for no yes lifts the gate by adding it, and one that it names a setter of a tag that says that no one accepts stops every yes.
///
/// Scenario: the board's bugs wait for a yes; the tag `quick` says that a bug waits for none, and `held` that no one accepts; a build's turns set both. On the bug in intake, the turn moves it into working; it tags it `quick`, then moves it into working again. On the bug in intake, the turn tags it `held`, and an engineer then accepts it.
///
/// Expected behavior:
/// - the first move is refused `before_acceptance`;
/// - the tag writes `tag.added`, and the second move writes `card.moved` and `card.assigned`, and leaves the card in working with nothing decided;
/// - the tag `held` writes `tag.added`, and the engineer's `accept` is refused `not_yours`.
#[test]
fn a_tags_setter_sets_its_word_on_the_gate_and_on_who_accepts() {
    let mut given = given();
    let build = turn(Kind::Build, Attempt::Live);
    let quick = Declared {
        setters: vec![Setter::Kind(Kind::Build)],
        card_type: Some(TagType {
            is: "bug".parse().unwrap(),
            gated: Some(false),
        }),
        ..declared()
    };
    let held = Declared {
        setters: vec![Setter::Kind(Kind::Build)],
        acceptance: Some(Acceptance::Nobody),
        ..declared()
    };
    given.tags.insert("quick".parse().unwrap(), quick);
    given.tags.insert("held".parse().unwrap(), held);
    let tag = |id: &str| {
        Command::Tag(Tag {
            tag: id.parse().unwrap(),
        })
    };
    let working = Command::Move(Move { to: Role::Working });
    let waiting = bug().0;

    let before = step(&waiting, &working, &build, &given).map(|(kinds, _)| kinds);
    let (tagged, quick_card) = step(&waiting, &tag("quick"), &build, &given).unwrap();
    let (begun, begun_card) = step(&quick_card, &working, &build, &given).unwrap();
    let (stopped, held_card) = step(&waiting, &tag("held"), &build, &given).unwrap();
    let accepted = step(&held_card, &accept(), &engineer(), &given).map(|(kinds, _)| kinds);

    assert_eq!(before, Err(Code::BeforeAcceptance));
    assert_eq!(tagged, ["tag.added"]);
    assert_eq!(begun, ["card.moved", "card.assigned"]);
    assert_eq!(
        (begun_card.known_role(), begun_card.decision),
        (Some(Role::Working), Decision::Awaited)
    );
    assert_eq!(stopped, ["tag.added"]);
    assert_eq!(accepted, Err(Code::NotYours));
}
