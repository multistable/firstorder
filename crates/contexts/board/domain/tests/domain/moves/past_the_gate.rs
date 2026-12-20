// SPDX-License-Identifier: Apache-2.0
//! An agent's move into accepted work of a card that has not passed the gate, whatever was decided of it.

use firstorder_board_domain::{Attempt, Decision, decide};
use wire::Code;
use wire::access::Kind;
use wire::board::{Command, Move, Role};

use crate::fixtures::{given, now, short_of_the_gate, turn};

/// An agent moves no card out of a role that waits for a yes into accepted work, whatever was decided of it, and the refusal names the two roles: only a card past the gate is moved there.
///
/// Scenario: the three copies of the bug of [`short_of_the_gate`]: accepted in intake, accepted and moved into waiting for a yes, and reopened after its reporter withdrew it. A build's turn moves each into working, citing nothing.
///
/// Expected behavior:
/// - the accepted bug in intake is refused `before_acceptance`: "A card in intake is not moved into working by an agent: only a card past the gate is.";
/// - the accepted bug in waiting for a yes is refused `before_acceptance`: "A card in waiting for a yes is not moved into working by an agent: only a card past the gate is.";
/// - the reopened bug, with nothing decided, is refused `before_acceptance` with the sentence of intake.
#[test]
fn an_agent_moves_no_card_short_of_the_gate_into_work_whatever_was_decided() {
    let into_working = Command::Move(Move {
        to: Role::Working,
        cites: None,
    });
    let build = turn(Kind::Build, Attempt::Live);

    let met: Vec<_> = short_of_the_gate()
        .iter()
        .map(|card| {
            let refused = decide(Some(card), &into_working, &build, &given(), now()).unwrap_err();
            (card.decision, refused.code(), refused.to_string())
        })
        .collect();

    let from_intake =
        "A card in intake is not moved into working by an agent: only a card past the gate is.";
    let yes = Decision::Accepted {
        brief_revision: None,
    };
    assert_eq!(
        met,
        [
            (yes, Code::BeforeAcceptance, from_intake.to_owned()),
            (
                yes,
                Code::BeforeAcceptance,
                "A card in waiting for a yes is not moved into working by an agent: only a card past the gate is."
                    .to_owned()
            ),
            (
                Decision::Awaited,
                Code::BeforeAcceptance,
                from_intake.to_owned()
            ),
        ]
    );
}
