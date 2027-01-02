// SPDX-License-Identifier: Apache-2.0
//! The moves that read the card's check `signoff`, which is the one fact of the card's sign-off: an agent's from working into landing, and the platform's for `signed_off`.

use firstorder_board_domain::{Attempt, Card, decide};
use serde_json::json;
use wire::access::Kind;
use wire::board::{
    CardMoved, Check, CheckState, Command, Grounds, Move, Proof, Role, SIGNOFF, Subject, Why,
};
use wire::log::Event;
use wire::{Code, Open};

use crate::fixtures::{
    accepted, ada, apply, bug, code_of, engineer, given, in_role, now, platform_decided, turn,
};

/// Returns what a build's move into landing writes on `card`, or the code and the sentence of its refusal.
fn into_landing(card: &Card) -> Result<Vec<Event>, (Code, String)> {
    let build = turn(Kind::Build, Attempt::Live);
    let to = Command::Move(Move { to: Role::Landing });
    decide(Some(card), &to, &build, &given(), now())
        .map(|lines| lines.into_iter().map(|line| line.event).collect())
        .map_err(|refused| (code_of(&refused), refused.to_string()))
}

/// Returns `card` with the check `name` of the card set to `state` by ada, its engineer, as the log folds it: the check `signoff` is the card's engineer's to set, or an owner's.
fn checked(card: Card, name: &str, state: CheckState) -> Card {
    let check = Command::Check(Check {
        check: name.parse().unwrap(),
        subject: Subject::Card,
        state,
        detail: None,
        url: None,
    });
    let mut seq = 10;
    apply(Some(card), &check, &engineer(), now(), &mut seq)
        .0
        .unwrap()
}

/// Returns the bug, ada its engineer, by its sign-off: with none; with one that is open, which she set pending; and with one that passed.
pub(super) fn by_signoff() -> [Card; 3] {
    let none = Card {
        engineer: Some(ada()),
        ..bug().0
    };
    let open = checked(none.clone(), SIGNOFF, CheckState::Pending);
    let passed = checked(open.clone(), SIGNOFF, CheckState::Passed);
    [none, open, passed]
}

/// A card's sign-off is open while its check `signoff` stands in a state that settles none, and never where the card has no such check.
///
/// Scenario: the bug, ada its engineer, with no check; with the check `ci` pending; and with the check `signoff` pending, failed, rejected and passed.
///
/// Expected behavior:
/// - it is open pending, failed and rejected, and in no other case.
#[test]
fn a_cards_sign_off_is_open_until_it_is_settled() {
    let card = Card {
        engineer: Some(ada()),
        ..bug().0
    };
    let signs = |state| checked(card.clone(), SIGNOFF, state).signoff_open();

    assert!(!card.signoff_open());
    assert!(!checked(card.clone(), "ci", CheckState::Pending).signoff_open());
    assert_eq!(
        [
            CheckState::Pending,
            CheckState::Failed,
            CheckState::Rejected,
            CheckState::Passed,
        ]
        .map(signs),
        [true, true, true, false]
    );
}

/// An agent's move from working into landing reads the card's check `signoff`: while it stands pending, failed or rejected the move is refused `person_signoff`, and once it passed, or where the card has none, the move is made. A check of another name holds nothing of it.
///
/// Scenario: the bug in working, gated and accepted, ada its engineer, is moved into landing by a build's turn: with no check; with the check `ci` pending; with the check `signoff` that its engineer set pending, then failed, then rejected; and with it passed.
///
/// Expected behavior:
/// - with no check, with `ci` pending, and with `signoff` passed, the move writes `card.moved` from working into landing, on the turn's own grounds;
/// - with `signoff` pending, failed or rejected, the move is refused `person_signoff`: "The card's work waits for a person's sign-off, which no agent gives: a move into landing needs it."
#[test]
fn an_agents_move_into_landing_waits_on_the_cards_check_signoff() {
    let working = Card {
        engineer: Some(ada()),
        ..in_role(&accepted(bug().0), Role::Working)
    };
    let open = [
        CheckState::Pending,
        CheckState::Failed,
        CheckState::Rejected,
    ];

    let unchecked = into_landing(&working);
    let other = into_landing(&checked(working.clone(), "ci", CheckState::Pending));
    let waiting: Vec<_> = open
        .into_iter()
        .map(|state| into_landing(&checked(working.clone(), SIGNOFF, state)))
        .collect();
    let passed = into_landing(&checked(
        checked(working, SIGNOFF, CheckState::Pending),
        SIGNOFF,
        CheckState::Passed,
    ));

    let moved = Ok(vec![Event::CardMoved(CardMoved {
        from: Open::Known(Role::Working),
        to: Open::Known(Role::Landing),
        grounds: Grounds::Own,
    })]);
    let refused = Err((
        Code::PersonSignoff,
        "The card's work waits for a person's sign-off, which no agent gives: a move into landing needs it.".to_owned(),
    ));
    assert_eq!(unchecked, moved);
    assert_eq!(other, moved);
    assert_eq!(waiting, [refused.clone(), refused.clone(), refused]);
    assert_eq!(passed, moved);
}

/// A card's proof is no leave to land: a run that passed stands in the place of no sign-off.
///
/// Scenario: the bug in working, ada its engineer, whose check `signoff` she set pending, holds the proof that a build's turn gave, of one repository, whose run passed; the turn moves it into landing.
///
/// Expected behavior:
/// - the card holds the proof;
/// - the move is refused `person_signoff`.
#[test]
fn a_proof_that_passed_lets_no_turn_into_landing_before_the_sign_off() {
    let working = Card {
        engineer: Some(ada()),
        ..in_role(&bug().0, Role::Working)
    };
    let pending = checked(working, SIGNOFF, CheckState::Pending);
    let passed = json!([{
        "repository": "acme/app",
        "said": {"ran": {
            "commit": "4b825dc642cb6eb9a060e54bf8d69288fbee4904",
            "command": "cargo test",
            "ended": "passed",
        }},
    }]);
    let proof = Command::Proof(Proof {
        entries: serde_json::from_value(passed.clone()).unwrap(),
    });
    let build = turn(Kind::Build, Attempt::Live);

    let (proven, _) = apply(Some(pending), &proof, &build, now(), &mut 20);
    let proven = proven.unwrap();
    let met = into_landing(&proven);

    let held = proven.proof.map(|proof| json!(proof.entries));
    assert_eq!(held, Some(passed));
    assert_eq!(met.map_err(|(code, _)| code), Err(Code::PersonSignoff));
}

/// The platform's move for `signed_off` follows a sign-off that stands, as its others follow what they name: it signs nothing off.
///
/// Scenario: the platform moves each card of [`by_signoff`], accepted and awaiting its sign-off, into landing for `signed_off`.
///
/// Expected behavior:
/// - with no sign-off, and with one that is open, the move is refused `person_signoff`;
/// - with one that passed, the card is in landing.
#[test]
fn the_platform_lands_for_signed_off_only_what_a_person_signed_off() {
    let met = by_signoff().map(|card| {
        let waiting = in_role(&accepted(card), Role::AwaitingSignoff);
        platform_decided(&waiting, Role::Landing, Why::SignedOff)
            .map(|(_, landed)| landed.known_role())
    });

    let refused = Err(Code::PersonSignoff);
    assert_eq!(met, [refused, refused, Ok(Some(Role::Landing))]);
}
