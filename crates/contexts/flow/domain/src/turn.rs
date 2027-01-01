// SPDX-License-Identifier: Apache-2.0
//! A card's turn, as its run keeps it: one runs, going or stopping, or none does and the last one ended as it says. Each of a turn's events moves it as the table of the flow's page says, matched by the turn's state first. Which line each thing that happens to it writes is in `lines`.

mod lines;

use wire::board::Seq;
use wire::flow::{
    AttemptClaimed, AttemptLost, AttemptNumber, AttemptStarted, Ending, Occasion, SessionNumber,
    TurnEnded, TurnNumber, TurnStarted, TurnStopping, UsdMicros,
};
use wire::{Open, Time};

use crate::attempt::LoggedAttempt;
use crate::loss::counts;

pub use lines::{
    GoneLine, StopLine, claim_line, ended_line, gone_line, heard_line, limit_line, lost_line,
    start_line, stop_line,
};

/// How many minutes a turn may run, from its first claim, before it reaches its limit.
pub const TURN_MINUTES: u32 = 240;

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
    /// The `seq` of its start, which was begun on the lines (of the log) before it: the last line that the program knows its attempts were given.
    pub start: Seq,
    /// Its attempt that runs now.
    pub attempt: AttemptNumber,
    /// Where that attempt is, as the card's log has it, and whether the line of its claim is written.
    pub is: LoggedAttempt,
    /// The session that it runs in.
    pub session: SessionNumber,
    /// Why it began, as its start says.
    pub occasion: Open<Occasion>,
    /// When it asked: as it began, or when the turn did that it was begun again in the place of.
    pub asked: Time,
    /// How many of its lost attempts count against it. A loss taken in a way that this program does not know is not counted.
    pub counted: u32,
    /// What its lost attempts had spent, as their losses say: the sum of the spends that they name. Its end names what the whole turn spent.
    pub spent: UsdMicros,
    /// When a pool first claimed one of its attempts, or none while none was claimed.
    pub first_claim: Option<Time>,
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
    /// The session that it ran in.
    pub session: SessionNumber,
    /// Why it began, as its start said.
    pub occasion: Open<Occasion>,
    /// How it ended, as its end says.
    pub how: Open<Ending>,
    /// When it asked, where a stop ended it before any pool claimed it, so that the turn that is begun again in its place loses no place in the queue; else none.
    pub unclaimed_since: Option<Time>,
}

impl Ended {
    /// Returns whether it was an answering turn: the investigation's that a consult began.
    pub(crate) fn answers_a_consult(&self) -> bool {
        is_answering(&self.occasion)
    }
}

/// Returns whether a turn that began for `occasion` is an answering turn.
pub(crate) fn is_answering(occasion: &Open<Occasion>) -> bool {
    *occasion == Open::Known(Occasion::Consulted)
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
    /// `attempt.claimed`.
    Claimed(&'a AttemptClaimed),
    /// `attempt.started`.
    Heard(&'a AttemptStarted),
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
    /// Returns the turn after `event`, the line (of the log) `seq`, written `at`, and what the event did to it: the turn's state is matched first, and the event inside it. A turn that the event begins asked at `asked`. An event that the state has no row for, or that names another turn or another attempt, leaves the turn as it was.
    pub(crate) fn after(
        self,
        event: TurnEvent<'_>,
        seq: Seq,
        at: Time,
        asked: Time,
    ) -> (Self, Moved<'_>) {
        match self {
            Self::Settled(ended) => match event {
                TurnEvent::Started(started) => (
                    Self::Running(Running {
                        turn: started.turn,
                        start: seq,
                        attempt: AttemptNumber::FIRST,
                        is: LoggedAttempt::Offered,
                        session: started.session,
                        occasion: started.occasion.clone(),
                        asked,
                        counted: 0,
                        spent: UsdMicros::default(),
                        first_claim: None,
                        phase: Phase::Going,
                    }),
                    Moved::Began(started),
                ),
                TurnEvent::Lost(_)
                | TurnEvent::Stopping(_)
                | TurnEvent::Ended(_)
                | TurnEvent::Claimed(_)
                | TurnEvent::Heard(_) => (Self::Settled(ended), Moved::Within),
            },
            Self::Running(running) => running.after(event, at),
        }
    }
}

impl Running {
    /// Returns when the turn reaches its limit: `TURN_MINUTES` after its first claim, or none while no pool has claimed it, so that an attempt that waits, offered, is never ended by time.
    #[must_use]
    pub fn limit(&self) -> Option<Time> {
        self.first_claim
            .map(|claimed| claimed.plus_seconds(TURN_MINUTES * 60))
    }

    /// Returns whether an event that names `turn` and `attempt` names this turn and its attempt that runs now.
    fn named(&self, turn: TurnNumber, attempt: AttemptNumber) -> bool {
        self.turn == turn && self.attempt == attempt
    }

    /// Returns the turn after `event`, a line (of the log) written `at`, while this one runs. A claim of its attempt that runs is its first claim where none was before.
    fn after(self, event: TurnEvent<'_>, at: Time) -> (Turn, Moved<'_>) {
        match event {
            TurnEvent::Claimed(claimed) if self.named(claimed.turn, claimed.attempt) => {
                let next = Self {
                    is: self.is.claimed(),
                    first_claim: self.first_claim.or(Some(at)),
                    ..self
                };
                (Turn::Running(next), Moved::Within)
            }
            TurnEvent::Heard(heard) if self.named(heard.turn, heard.attempt) => {
                let next = Self {
                    is: self.is.started(),
                    ..self
                };
                (Turn::Running(next), Moved::Within)
            }
            TurnEvent::Lost(lost) if self.named(lost.turn, lost.attempt) => {
                let counts = match lost.how {
                    Open::Known(how) => u32::from(counts(how)),
                    Open::Unknown(_) => 0,
                };
                let spent = lost
                    .spend
                    .as_ref()
                    .map_or(UsdMicros::default(), |spend| spend.usd_micros);
                let next = Self {
                    attempt: self.attempt.next(),
                    is: LoggedAttempt::Offered,
                    counted: self.counted.saturating_add(counts),
                    spent: self.spent.saturating_add(spent),
                    ..self
                };
                (Turn::Running(next), Moved::Within)
            }
            TurnEvent::Stopping(stopping) if self.named(stopping.turn, stopping.attempt) => {
                let next = Self {
                    is: self.is.leaving(),
                    phase: Phase::Stopping,
                    ..self
                };
                (Turn::Running(next), Moved::Within)
            }
            TurnEvent::Ended(ended) if self.named(ended.turn, ended.attempt) => (
                Turn::Settled(Some(Ended {
                    turn: ended.turn,
                    session: self.session,
                    occasion: self.occasion,
                    how: ended.how.clone(),
                    unclaimed_since: (self.first_claim.is_none()
                        && ended.how == Open::Known(Ending::Stopped))
                    .then_some(self.asked),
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
            | TurnEvent::Ended(_)
            | TurnEvent::Claimed(_)
            | TurnEvent::Heard(_) => (Turn::Running(self), Moved::Within),
        }
    }
}
