// SPDX-License-Identifier: Apache-2.0
//! A turn's events: its start, the loss of an attempt, the stop that the program asked of it, and its end.
//!
//! A turn ends only by `turn.ended`: an attempt that is lost leaves its turn going on with the next, and the loss that ends a turn is said by its end.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::access::{Classification, Kind};
use crate::board::Seq;
use crate::flow::{AttemptNumber, SessionNumber, Spend, TurnNumber, UsdMicros};
use crate::sample::Sample;
use crate::{Grows, Open};

/// Why a turn began, from a set that may grow. A turn begun again after a stop keeps the occasion of the turn that the stop ended; a build that had asked an investigation a question goes on for what became of that.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Occasion {
    /// It is the card's first turn of its kind, but for those that a consult began, which work on a build's question and not on the card.
    First,
    /// It tells the card's reporter that a person declined the card.
    Declined,
    /// The card was opened again after its close.
    Reopened,
    /// News woke its session.
    News,
    /// A build of the card asked an investigation a question, by a consult that stood as the turn began.
    Consulted,
    /// A question that a build of the card asked went unanswered, and a build goes on without an answer.
    Unanswered,
    /// An investigation answered a question that a build of the card asked, by a hand-over, and a build goes on.
    Answered,
}

impl Grows for Occasion {}

/// What took an attempt, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Loss {
    /// Where it ran crashed, or it stopped with nothing asking it to: the attempt counts against its turn.
    Crashed,
    /// Where it ran was taken back, to make room for other work: the attempt counts nothing against its turn.
    Preempted,
    /// It was handed out to run, and never began to: the attempt counts against its turn.
    NeverStarted,
    /// It went with no word of what took it: the attempt counts against its turn.
    Vanished,
    /// It gave up, since it could not reach the program: the attempt counts nothing against its turn.
    Unreachable,
    /// Nothing was heard of it for as long as a claim lasts, and it was then removed: the attempt counts nothing against its turn.
    Lapsed,
}

impl Grows for Loss {}

/// How a turn ended, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Ending {
    /// The program asked it to stop, and its attempt is gone.
    Stopped,
    /// Its attempts were lost past what a turn survives.
    Lost,
    /// It did its work, and ended by itself.
    Completed,
    /// It ran past its limit, counted from when a pool first claimed one of its attempts, whatever became of them.
    OverDeadline,
    /// It could not go on with its work, as where its model refused it.
    Failed,
    /// It took every step that it may take.
    OutOfSteps,
    /// It spent all that it may spend.
    OutOfMoney,
}

impl Grows for Ending {}

/// The payload of `turn.started`: a turn began, in a session of its card, with its first attempt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TurnStarted {
    /// The turn.
    pub turn: TurnNumber,
    /// The session that it runs in.
    pub session: SessionNumber,
    /// The kind of its session.
    pub kind: Open<Kind>,
    /// Why it began.
    pub occasion: Open<Occasion>,
    /// The most restricted data that the policy let its kind read as it began. Absent, the line says nothing of it, as an earlier program wrote each, and it is then what every policy gave the kind: internal data for a build, and restricted data for an investigation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub may_read: Option<Open<Classification>>,
}

/// The payload of `attempt.lost`: an attempt of a turn was lost, whatever took it, and the turn goes on with its next attempt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AttemptLost {
    /// The turn.
    pub turn: TurnNumber,
    /// The attempt that was lost.
    pub attempt: AttemptNumber,
    /// What took it.
    pub how: Open<Loss>,
    /// What this attempt alone had spent when it was last heard of, where that is known. Its turn's end names what the whole turn spent, over all of its attempts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spend: Option<Spend>,
}

/// The payload of `turn.stopping`: the program asked a turn to stop. Its entry's `cause` names the line (of the log) that led to it, where its writer names one: the engine names the line that put the hold on the card, where a hold of turns stops the turn, that of the organisation's pause, where the pause alone does, and none where anything else does.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TurnStopping {
    /// The turn.
    pub turn: TurnNumber,
    /// The attempt that it asked.
    pub attempt: AttemptNumber,
}

/// The payload of `turn.ended`: a turn ended.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TurnEnded {
    /// The turn.
    pub turn: TurnNumber,
    /// Its attempt that ended it.
    pub attempt: AttemptNumber,
    /// How it ended.
    pub how: Open<Ending>,
    /// What the whole turn cost, over all of its attempts.
    pub spend: Spend,
    /// The `seq` of a line (of the log) that its session is known to have read through. Present, the session's read through moves to it, unless a consult began the turn, which then leaves the session where it stood. Absent, the end tells nothing new of what the session read, and it stays where it stood. An end that brought no result names none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_through: Option<Seq>,
}

impl Sample for TurnStarted {
    /// Returns an investigation that may read restricted data; and the same, of which the line does not say what it may read.
    fn samples() -> Vec<Self> {
        let said = Self {
            turn: TurnNumber::new(NonZeroU32::MIN),
            session: SessionNumber::new(NonZeroU32::MIN),
            kind: Kind::Investigate.into(),
            occasion: Occasion::First.into(),
            may_read: Some(Classification::Restricted.into()),
        };
        let unsaid = Self {
            may_read: None,
            ..said.clone()
        };
        vec![said, unsaid]
    }
}

impl Sample for AttemptLost {
    /// Returns a preemption of the first attempt, whose spend is not known, and a lapse of the second, which had spent 75 cents.
    fn samples() -> Vec<Self> {
        let turn = TurnNumber::new(NonZeroU32::MIN);
        let preempted = Self {
            turn,
            attempt: AttemptNumber::FIRST,
            how: Loss::Preempted.into(),
            spend: None,
        };
        let lapsed = UsdMicros::new(750_000).map(|usd_micros| Self {
            turn,
            attempt: AttemptNumber::FIRST.next(),
            how: Loss::Lapsed.into(),
            spend: Some(Spend { usd_micros }),
        });
        [Some(preempted), lapsed].into_iter().flatten().collect()
    }
}

impl Sample for TurnStopping {
    fn samples() -> Vec<Self> {
        vec![Self {
            turn: TurnNumber::new(NonZeroU32::MIN),
            attempt: AttemptNumber::FIRST.next(),
        }]
    }
}

impl Sample for TurnEnded {
    /// Returns a stopped end, which names no line (of the log), and an end of a way that a newer program writes, with a result that read through `seq` 3.
    fn samples() -> Vec<Self> {
        let turn = TurnNumber::new(NonZeroU32::MIN);
        let attempt = AttemptNumber::FIRST.next();
        let spend = |n| UsdMicros::new(n).map(|usd_micros| Spend { usd_micros });
        [
            spend(1_250_000).map(|spend| Self {
                turn,
                attempt,
                how: Ending::Stopped.into(),
                spend,
                read_through: None,
            }),
            spend(0).map(|spend| Self {
                turn,
                attempt,
                how: Open::Unknown("newer".into()),
                spend,
                read_through: Seq::new(3),
            }),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}
