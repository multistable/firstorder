// SPDX-License-Identifier: Apache-2.0
//! Which failures of a use case may pass, and by whose code one of access's store is told, held here since no test makes each store fail in each way.

use access_application::Failure as Access;
use board_application::{Failure as Board, access_failed};
use flow_ports::Failure as Flow;
use wire::board::CardId;
use wire::{Code, Refusal};

use super::Failure;

/// What access's store holds and cannot read is told by one code, whether a pool's call asked that store itself or the board did, in the unit in which the engine works.
///
/// Scenario: a failure of access's store that does not read is asked for its code as the flow's own, and as the board hands it on.
///
/// Expected behavior:
/// - both are `access_corrupt`, and neither may pass.
#[test]
fn what_accesss_store_cannot_read_has_one_code_whoever_asked_for_it() {
    let corrupt = || Access::Corrupt("does not read".to_owned());
    for failure in [
        Failure::Access(corrupt()),
        Failure::Board(access_failed(corrupt())),
    ] {
        assert_eq!(
            (failure.code(), failure.may_pass()),
            ("access_corrupt", false)
        );
    }
}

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
        Failure::Board(Board::AnotherStore {
            code: "access_corrupt",
            sentence: "does not read".to_owned(),
        }),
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
