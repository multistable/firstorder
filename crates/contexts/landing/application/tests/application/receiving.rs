// SPDX-License-Identifier: Apache-2.0
//! Why a delivery was not taken in where a store failed, held here since no test makes each store fail in each way. What becomes of a delivery is held over the program's own stores, in the host's tests, in `tests/engine/engine/arrivals/received.rs`.

use access_application::Failure as Access;
use board_application::{Busy, Failure as Board, Unread};
use firstorder_landing_application::Failure;

/// The forge is asked to send a delivery again after a store was busy or lost, and after no other failure; and each failure's code names the store that failed.
///
/// Scenario: each failure of a taking in is asked for its code, and whether it may pass, each case of the two stores' within it, but the board's store's two ways to be busy, which are one case here.
///
/// Expected behavior:
/// - each has the code that this test writes beside it, where a line of the log that does not read is one that the board's store holds and that does not read, and what access's store failed with in the board's unit is access's;
/// - a store that was busy or lost may pass, and no other may.
#[test]
fn a_store_that_was_busy_or_lost_alone_may_pass() {
    let unread = || "does not read".to_owned();
    let failures = [
        (Failure::Access(Access::Busy), "access_busy", true),
        (Failure::Access(Access::Lost), "access_lost", true),
        (
            Failure::Access(Access::Misused("out of order")),
            "access_misused",
            false,
        ),
        (
            Failure::Access(Access::Corrupt(unread())),
            "access_corrupt",
            false,
        ),
        (
            Failure::Board(Board::Busy(Busy::NotGiven)),
            "board_busy",
            true,
        ),
        (Failure::Board(Board::Lost), "board_lost", true),
        (Failure::Board(Board::Raced), "board_raced", false),
        (
            Failure::Board(Board::Misused("out of order")),
            "board_misused",
            false,
        ),
        (
            Failure::Board(Board::Unread(Unread {
                board: "product".parse().ok(),
                sentence: unread(),
            })),
            "board_corrupt",
            false,
        ),
        (
            Failure::Board(Board::Corrupt(unread())),
            "board_corrupt",
            false,
        ),
        (
            Failure::Board(Board::AnotherStore {
                code: "access_corrupt",
                sentence: unread(),
            }),
            "access_corrupt",
            false,
        ),
    ];

    for (failure, code, passes) in failures {
        assert_eq!((failure.code(), failure.may_pass()), (code, passes));
    }
}
