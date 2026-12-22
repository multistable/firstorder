// SPDX-License-Identifier: Apache-2.0
//! Why a use case of the flow did not do what it was asked: the board's store failed, or the flow's, or the two disagree.

use wire::Refusal;
use wire::board::CardId;

/// Why a use case of the flow did not do what it was asked: each case of a store's failure carries it as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The board's store failed: beginning or finishing the unit, reading its time, or reading the feed.
    Board(board_application::Failure),
    /// The flow's store failed.
    Flow(flow_ports::Failure),
    /// The flow's store holds a due time for a card that the board does not hold.
    NoSuchCard(CardId),
    /// The board refused the platform's move that it offered on the card in the same unit: the offer and the board's decision disagree. Out of reach while board's offer holds, since the move is sent as offered and the card stays locked from the offer's reading to the move.
    Refused(Box<Refusal>),
}
