// SPDX-License-Identifier: Apache-2.0
//! The lines of a card's turn, as a context above gives them to an act on the card: a closed set, so that no line of the board's own can be given so.

use board_domain::Written;
use wire::board::{CardId, ConsultUnanswered, Seq};
use wire::flow::{
    AttemptClaimed, AttemptLost, AttemptStarted, CardHandedOn, TurnEnded, TurnStarted, TurnStopping,
};
use wire::log::Event;

/// A line of a card's turn, by what it says. Which of them is owed is flow's to say: the board writes each as it is given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TurnLine {
    /// The turn began: `turn.started`.
    Started(TurnStarted),
    /// A pool claimed an attempt of it: `attempt.claimed`.
    Claimed(AttemptClaimed),
    /// An attempt of it was heard to run: `attempt.started`.
    Heard(AttemptStarted),
    /// An attempt of it was lost, and the turn goes on: `attempt.lost`.
    Lost(AttemptLost),
    /// The program asked it to stop: `turn.stopping`.
    Stopping {
        /// What the line says.
        line: TurnStopping,
        /// The line (of the log) that led to the stop, where one did.
        cause: Option<Seq>,
    },
    /// The turn ended: `turn.ended`.
    Ended(TurnEnded),
    /// The card is handed on, as the end of its turn owes: `card.handed_on`.
    HandedOn(CardHandedOn),
    /// No investigation answers a consult of the card's: `consult.unanswered`.
    Unanswered(ConsultUnanswered),
}

impl TurnLine {
    /// Returns what the line writes on `card`, with its cause, which a stop alone may have.
    pub(super) fn on(&self, card: CardId) -> (Written, Option<Seq>) {
        let (event, cause) = match self {
            Self::Started(line) => (Event::TurnStarted(line.clone()), None),
            Self::Claimed(line) => (Event::AttemptClaimed(line.clone()), None),
            Self::Heard(line) => (Event::AttemptStarted(*line), None),
            Self::Lost(line) => (Event::AttemptLost(line.clone()), None),
            Self::Stopping { line, cause } => (Event::TurnStopping(line.clone()), *cause),
            Self::Ended(line) => (Event::TurnEnded(line.clone()), None),
            Self::HandedOn(line) => (Event::CardHandedOn(line.clone()), None),
            Self::Unanswered(line) => (Event::ConsultUnanswered(line.clone()), None),
        };
        (Written { card, event }, cause)
    }
}
