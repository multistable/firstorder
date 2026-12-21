// SPDX-License-Identifier: Apache-2.0
//! A split's refusal of a card that has not passed the gate, whatever was decided of it.

use firstorder_board_domain::{Decision, decide};
use wire::Code;
use wire::board::{Command, Role, Split};

use super::pieces;
use crate::fixtures::{code_of, engineer, given, now, short_of_the_gate};

/// A card in a role that waits for a yes is not split, whatever was decided of it, and the refusal names its role: only a card past the gate is split.
///
/// Scenario: the three copies of the bug of [`short_of_the_gate`]: accepted in intake, accepted and moved into waiting for a yes, and reopened after its reporter withdrew it. Ada splits each into pieces 101 and 102.
///
/// Expected behavior:
/// - the accepted bug stands in intake, accepted at no brief, and its split is refused `before_acceptance`: "A card in intake is not split: only a card past the gate is.";
/// - the accepted bug moved stands in waiting for a yes, still accepted, and its split is refused `before_acceptance`: "A card in waiting for a yes is not split: only a card past the gate is.";
/// - the reopened bug stands in intake with nothing decided, and its split is refused `before_acceptance` with the sentence of intake.
#[test]
fn a_card_in_a_role_that_waits_for_a_yes_is_not_split_whatever_was_decided() {
    let split = Command::Split(Split { pieces: pieces() });

    let met: Vec<_> = short_of_the_gate()
        .iter()
        .map(|card| {
            let refused = decide(Some(card), &split, &engineer(), &given(), now()).unwrap_err();
            (
                card.known_role(),
                card.decision,
                code_of(&refused),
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
