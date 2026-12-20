// SPDX-License-Identifier: Apache-2.0
//! A split's refusal of a card that has not passed the gate, whatever was decided of it.

use std::num::NonZeroU32;

use firstorder_board_domain::{Decision, decide};
use wire::Code;
use wire::access::Role as PersonRole;
use wire::board::{Accept, Command, Move, Reopen, Role, Split};

use super::pieces;
use crate::fixtures::{apply, bug, engineer, given, now, person, reporter};

/// A card in a role that waits for a yes is not split, whatever was decided of it, and the refusal names its role: only a card past the gate is split.
///
/// Scenario: ada accepts the bug in intake, then moves the accepted bug into waiting for a yes. The reporter withdraws another copy of the bug by a move into dropped, and ada reopens it. Ada splits each of the three cards into pieces 101 and 102.
///
/// Expected behavior:
/// - the accepted bug stands in intake, accepted at no brief, and its split is refused `before_acceptance`: "A card in intake is not split: only a card past the gate is.";
/// - the accepted bug moved stands in waiting for a yes, still accepted, and its split is refused `before_acceptance`: "A card in waiting for a yes is not split: only a card past the gate is.";
/// - the reopened bug stands in intake with nothing decided, and its split is refused `before_acceptance` with the sentence of intake.
#[test]
fn a_card_in_a_role_that_waits_for_a_yes_is_not_split_whatever_was_decided() {
    let mut seq = 10;
    let accept = Command::Accept(Accept {
        brief_revision: NonZeroU32::MIN,
        cites: None,
    });
    let to = |role| {
        Command::Move(Move {
            to: role,
            cites: None,
        })
    };
    let reopen = Command::Reopen(Reopen {
        reason: "It came back.".to_owned(),
    });
    let mut step = |card, command: &Command, caller| {
        apply(Some(card), command, &caller, now(), &mut seq)
            .0
            .unwrap()
    };
    let accepted = step(bug().0, &accept, engineer());
    let moved = step(accepted.clone(), &to(Role::WaitingForYes), engineer());
    let withdrawn = step(
        bug().0,
        &to(Role::Dropped),
        person(reporter(), PersonRole::Reporter),
    );
    let reopened = step(withdrawn, &reopen, engineer());
    let split = Command::Split(Split { pieces: pieces() });

    let met: Vec<_> = [accepted, moved, reopened]
        .iter()
        .map(|card| {
            let refused = decide(Some(card), &split, &engineer(), &given(), now()).unwrap_err();
            (
                card.known_role(),
                card.decision,
                refused.code(),
                refused.to_string(),
            )
        })
        .collect();

    let in_intake = "A card in intake is not split: only a card past the gate is.";
    let yes = Decision::Accepted {
        brief_revision: None,
    };
    assert_eq!(
        met,
        [
            (
                Some(Role::Intake),
                yes,
                Code::BeforeAcceptance,
                in_intake.to_owned()
            ),
            (
                Some(Role::WaitingForYes),
                yes,
                Code::BeforeAcceptance,
                "A card in waiting for a yes is not split: only a card past the gate is."
                    .to_owned()
            ),
            (
                Some(Role::Intake),
                Decision::Awaited,
                Code::BeforeAcceptance,
                in_intake.to_owned()
            ),
        ]
    );
}
