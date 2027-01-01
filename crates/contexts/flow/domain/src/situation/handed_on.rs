// SPDX-License-Identifier: Apache-2.0
//! Why a card is handed on: the one list of the ends of a turn that owe a hand-on, each with the words that say it, which the line `card.handed_on` and whoever asks why the card waits are both told.

use wire::Open;
use wire::flow::Ending;

/// What ended the turn that a card is handed on for, one for each end that owes a hand-on, as law 11 says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandedOnFor {
    /// Its attempts were lost past what a turn survives.
    Lost,
    /// It ran past its limit (of a turn).
    OverDeadline,
    /// It could not go on with its work.
    Failed,
    /// It took every step that it may take.
    OutOfSteps,
    /// It spent all that it may spend.
    OutOfMoney,
    /// It ended in a way that a newer program wrote. Nothing of it is guessed.
    Unknown,
}

impl HandedOnFor {
    /// Returns what a turn that ended as `how` hands its card on for, or none where such an end owes no hand-on.
    #[must_use]
    pub const fn of(how: &Open<Ending>) -> Option<Self> {
        match how {
            Open::Known(Ending::Lost) => Some(Self::Lost),
            Open::Known(Ending::OverDeadline) => Some(Self::OverDeadline),
            Open::Known(Ending::Failed) => Some(Self::Failed),
            Open::Known(Ending::OutOfSteps) => Some(Self::OutOfSteps),
            Open::Known(Ending::OutOfMoney) => Some(Self::OutOfMoney),
            Open::Unknown(_) => Some(Self::Unknown),
            Open::Known(Ending::Stopped | Ending::Completed) => None,
        }
    }

    /// Returns the sentence that says it to a person.
    #[must_use]
    pub const fn says(self) -> &'static str {
        match self {
            Self::Lost => "The card's agents were lost too many times.",
            Self::OverDeadline => "The agent ran out of time.",
            Self::Failed => "The agent could not go on with the work.",
            Self::OutOfSteps => "The agent did all that it may do in one go.",
            Self::OutOfMoney => "The agent spent all that it may spend in one go.",
            Self::Unknown => "The agent ended in a way that this program does not know.",
        }
    }
}
