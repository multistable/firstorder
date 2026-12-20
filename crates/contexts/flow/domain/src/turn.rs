// SPDX-License-Identifier: Apache-2.0
//! A card's turn, as its run keeps it: one runs, going or stopping, or none does and the last one ended as it says. Each of a turn's events moves it as the table of the flow's page says, matched by the turn's state first.

use wire::Open;
use wire::board::Seq;
use wire::flow::{
    AttemptLost, AttemptNumber, Ending, Loss, Occasion, SessionNumber, TurnEnded, TurnNumber,
    TurnStarted, TurnStopping, UsdMicros,
};
use wire::log::Event;

/// A card's turn: one that runs, or how the last one ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Turn {
    /// No turn runs: how the last one ended, or none where no turn ever ran.
    Settled(Option<Ended>),
    /// A turn runs.
    Running(Running),
}

impl Default for Turn {
    /// Returns the turn of a card on which no turn ever ran.
    fn default() -> Self {
        Self::Settled(None)
    }
}

/// What holds of a turn that runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Running {
    /// The turn.
    pub turn: TurnNumber,
    /// Its attempt that runs now.
    pub attempt: AttemptNumber,
    /// The session that it runs in.
    pub session: SessionNumber,
    /// Why it began, as its start says.
    pub occasion: Open<Occasion>,
    /// How many of its attempts crashed. A preempted attempt, and one taken in a way that this program does not know, is not counted.
    pub crashes: u32,
    /// Whether the program asked it to stop.
    pub phase: Phase,
}

/// Where a turn that runs stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Nothing has asked it to stop.
    Going,
    /// The program asked it to stop, and it has not ended.
    Stopping,
}

/// How a turn ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ended {
    /// The turn.
    pub turn: TurnNumber,
    /// How it ended, as its end says.
    pub how: Open<Ending>,
}

/// An event of a turn, as the run reads it.
#[derive(Clone, Copy, Debug)]
pub(crate) enum TurnEvent<'a> {
    /// `turn.started`.
    Started(&'a TurnStarted),
    /// `attempt.lost`.
    Lost(&'a AttemptLost),
    /// `turn.stopping`.
    Stopping(&'a TurnStopping),
    /// `turn.ended`.
    Ended(&'a TurnEnded),
}

impl<'a> TurnEvent<'a> {
    /// Returns the turn's event that `event` is, or none for an event of the board's, which says nothing of a turn.
    pub(crate) const fn of(event: &'a Event) -> Option<Self> {
        match event {
            Event::TurnStarted(started) => Some(Self::Started(started)),
            Event::AttemptLost(lost) => Some(Self::Lost(lost)),
            Event::TurnStopping(stopping) => Some(Self::Stopping(stopping)),
            Event::TurnEnded(ended) => Some(Self::Ended(ended)),
            Event::CardCreated(_)
            | Event::CardEdited(_)
            | Event::CardMoved(_)
            | Event::CardAccepted(_)
            | Event::CardDeclined(_)
            | Event::CardClosed(_)
            | Event::CardReopened(_)
            | Event::CardSplit(_)
            | Event::CardTaken(_)
            | Event::CardHandedBack(_)
            | Event::CardAssigned(_)
            | Event::CommentAdded(_)
            | Event::CommentEdited(_)
            | Event::CommentWithdrawn(_)
            | Event::NoteAdded(_)
            | Event::TagAdded(_)
            | Event::TagRemoved(_)
            | Event::LinkAdded(_)
            | Event::LinkRemoved(_)
            | Event::FileAttached(_)
            | Event::AskPut(_)
            | Event::AskShown(_)
            | Event::AskAnswered(_)
            | Event::AskWithdrawn(_)
            | Event::CheckSet(_)
            | Event::CheckWaived(_) => None,
        }
    }
}

/// What an event did to the turn, which the run's sessions follow.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Moved<'a> {
    /// A turn began in the session that its start names, of the kind that it names.
    Began(&'a TurnStarted),
    /// The turn that ran in `session` ended, naming the line (of the log) that the session read through, or none.
    Settled {
        /// The session that it ran in.
        session: SessionNumber,
        /// The line (of the log) that its end says that the session read through, or none where the end names none.
        read_through: Option<Seq>,
        /// What its end says that it cost.
        spend: UsdMicros,
    },
    /// The event moved the turn within its run, or not at all.
    Within,
}

impl Turn {
    /// Returns the turn after `event`, and what the event did to it: the turn's state is matched first, and the event inside it. An event that the state has no row for, or that names another turn or another attempt, leaves the turn as it was.
    pub(crate) fn after(self, event: TurnEvent<'_>) -> (Self, Moved<'_>) {
        match self {
            Self::Settled(ended) => match event {
                TurnEvent::Started(started) => (
                    Self::Running(Running {
                        turn: started.turn,
                        attempt: AttemptNumber::FIRST,
                        session: started.session,
                        occasion: started.occasion.clone(),
                        crashes: 0,
                        phase: Phase::Going,
                    }),
                    Moved::Began(started),
                ),
                TurnEvent::Lost(_) | TurnEvent::Stopping(_) | TurnEvent::Ended(_) => {
                    (Self::Settled(ended), Moved::Within)
                }
            },
            Self::Running(running) => running.after(event),
        }
    }
}

impl Running {
    /// Returns whether an event that names `turn` and `attempt` names this turn and its attempt that runs now.
    fn named(&self, turn: TurnNumber, attempt: AttemptNumber) -> bool {
        self.turn == turn && self.attempt == attempt
    }

    /// Returns the turn after `event`, while this one runs.
    fn after(self, event: TurnEvent<'_>) -> (Turn, Moved<'_>) {
        match event {
            TurnEvent::Lost(lost) if self.named(lost.turn, lost.attempt) => {
                let counts = match lost.how {
                    Open::Known(Loss::Crashed) => 1,
                    Open::Known(Loss::Preempted) | Open::Unknown(_) => 0,
                };
                let next = Self {
                    turn: self.turn,
                    attempt: self.attempt.next(),
                    session: self.session,
                    occasion: self.occasion,
                    crashes: self.crashes.saturating_add(counts),
                    phase: self.phase,
                };
                (Turn::Running(next), Moved::Within)
            }
            TurnEvent::Stopping(stopping) if self.named(stopping.turn, stopping.attempt) => {
                let next = Self {
                    turn: self.turn,
                    attempt: self.attempt,
                    session: self.session,
                    occasion: self.occasion,
                    crashes: self.crashes,
                    phase: Phase::Stopping,
                };
                (Turn::Running(next), Moved::Within)
            }
            TurnEvent::Ended(ended) if self.named(ended.turn, ended.attempt) => (
                Turn::Settled(Some(Ended {
                    turn: ended.turn,
                    how: ended.how.clone(),
                })),
                Moved::Settled {
                    session: self.session,
                    read_through: ended.read_through,
                    spend: ended.spend.usd_micros,
                },
            ),
            TurnEvent::Started(_)
            | TurnEvent::Lost(_)
            | TurnEvent::Stopping(_)
            | TurnEvent::Ended(_) => (Turn::Running(self), Moved::Within),
        }
    }
}
