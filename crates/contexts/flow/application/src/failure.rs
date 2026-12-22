// SPDX-License-Identifier: Apache-2.0
//! Why a use case of the flow did not do what it was asked: the board's store failed, or the flow's.

/// Why a use case of the flow did not do what it was asked, as the store that failed says it: each case carries its store's failure as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The board's store failed: beginning or finishing the unit, reading its time, or reading the feed.
    Board(board_application::Failure),
    /// The flow's store failed.
    Flow(flow_ports::Failure),
}
