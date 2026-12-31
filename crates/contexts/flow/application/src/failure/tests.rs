// SPDX-License-Identifier: Apache-2.0
//! Which failures of a use case may pass, held here since no test makes each store fail in each way.

use access_application::Failure as Access;
use board_application::Failure as Board;
use flow_ports::Failure as Flow;
use wire::board::CardId;
use wire::{Code, Refusal};

use super::Failure;

/// The caller of a use case makes its call again after a failure that may pass, and after no other.
///
/// Scenario: each failure of a use case is asked whether it may pass, each case of the three stores' within it, but the board's store's two ways to be busy, which are one case here.
///
/// Expected behavior:
/// - a store that was busy or lost may pass, and so may a busy head of the log;
/// - no other may: a call out of order, what does not read, a race or a claim superseded, a disagreement, an actor, a token or a signature not to be had, and a panic.
#[test]
fn a_store_that_was_busy_or_lost_alone_may_pass() {
    let refusal = Refusal::new(Code::Stale, "The card has moved on.");
    let failures = [
        Failure::Board(Board::Busy(board_application::Busy::NotGiven)),
        Failure::Board(Board::Lost),
        Failure::HeadBusy,
        Failure::Flow(Flow::Busy),
        Failure::Flow(Flow::Lost),
        Failure::Access(Access::Busy),
        Failure::Access(Access::Lost),
        Failure::Board(Board::Raced),
        Failure::Board(Board::Misused("out of order")),
        Failure::Board(Board::Unread(board_application::Unread {
            board: None,
            sentence: "does not read".to_owned(),
        })),
        Failure::Board(Board::Corrupt("does not read".to_owned())),
        Failure::Flow(Flow::Superseded),
        Failure::Flow(Flow::Misused("out of order")),
        Failure::Flow(Flow::Corrupt("does not read".to_owned())),
        Failure::Access(Access::Misused("out of order")),
        Failure::Access(Access::Corrupt("does not read".to_owned())),
        Failure::NoSuchCard(CardId::numbered(1)),
        Failure::Refused(Box::new(refusal)),
        Failure::NoActor,
        Failure::NoToken,
        Failure::NoSignature,
        Failure::Panicked,
    ];

    let passing: Vec<_> = failures
        .iter()
        .filter(|failure| failure.may_pass())
        .map(Failure::code)
        .collect();

    assert_eq!(
        passing,
        [
            "board_busy",
            "board_lost",
            "board_head_busy",
            "flow_busy",
            "flow_lost",
            "access_busy",
            "access_lost"
        ]
    );
}
