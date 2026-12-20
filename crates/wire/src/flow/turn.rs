// SPDX-License-Identifier: Apache-2.0
//! A turn's lines: its start, the loss of an attempt, the stop that the program asked of it, and its end.
//!
//! The program writes each of them. A turn ends only by `turn.ended`: an attempt that is lost leaves its turn going on with the next, and the loss that ends a turn is written as its end.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::access::Kind;
use crate::board::Seq;
use crate::flow::{AttemptNumber, SessionNumber, Spend, TurnNumber, UsdMicros};
use crate::sample::Sample;
use crate::{Grows, Open};

/// Why a turn began, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Occasion {
    /// It is the card's first turn of its kind.
    First,
}

impl Grows for Occasion {}

/// How an attempt went without a result, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Loss {
    /// Its pod was lost: the attempt counts against its turn.
    Lost,
    /// Its pod was taken back, to make room for other work: the attempt counts nothing against its turn.
    Preempted,
}

impl Grows for Loss {}

/// How a turn ended, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Ending {
    /// The program asked it to stop, and its attempt is gone.
    Stopped,
    /// It lost more attempts than a turn survives.
    Lost,
}

impl Grows for Ending {}

/// The payload of `turn.started`: a turn began, in a session of its card.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TurnStarted {
    /// The turn.
    pub turn: TurnNumber,
    /// The attempt that began with it.
    pub attempt: AttemptNumber,
    /// The session that it runs in.
    pub session: SessionNumber,
    /// The kind of its session.
    pub kind: Open<Kind>,
    /// Why it began.
    pub occasion: Open<Occasion>,
}

/// The payload of `attempt.lost`: an attempt of a turn went without a result, and the turn goes on with its next attempt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AttemptLost {
    /// The turn.
    pub turn: TurnNumber,
    /// The attempt that went.
    pub attempt: AttemptNumber,
    /// How it went.
    pub how: Open<Loss>,
}

/// The payload of `turn.stopping`: the program asked a turn to stop. The line that led to it is the entry's `cause`.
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
    /// What it cost.
    pub spend: Spend,
    /// The `seq` of the last line that its session is known to have read: where the turn brought a result, the one through which the result says that it read; where it brought none, the one that the session had read before the turn began.
    pub read_through: Seq,
}

impl Sample for TurnStarted {
    fn samples() -> Vec<Self> {
        vec![Self {
            turn: TurnNumber::new(NonZeroU32::MIN),
            attempt: AttemptNumber::new(NonZeroU32::MIN),
            session: SessionNumber::new(NonZeroU32::MIN),
            kind: Kind::Investigate.into(),
            occasion: Occasion::First.into(),
        }]
    }
}

impl Sample for AttemptLost {
    fn samples() -> Vec<Self> {
        vec![Self {
            turn: TurnNumber::new(NonZeroU32::MIN),
            attempt: AttemptNumber::new(NonZeroU32::MIN),
            how: Loss::Preempted.into(),
        }]
    }
}

impl Sample for TurnStopping {
    fn samples() -> Vec<Self> {
        vec![Self {
            turn: TurnNumber::new(NonZeroU32::MIN),
            attempt: AttemptNumber::new(NonZeroU32::MIN).next(),
        }]
    }
}

impl Sample for TurnEnded {
    fn samples() -> Vec<Self> {
        UsdMicros::new(1_250_000)
            .zip(Seq::new(3))
            .map(|(usd_micros, read_through)| Self {
                turn: TurnNumber::new(NonZeroU32::MIN),
                attempt: AttemptNumber::new(NonZeroU32::MIN).next(),
                how: Ending::Stopped.into(),
                spend: Spend { usd_micros },
                read_through,
            })
            .into_iter()
            .collect()
    }
}
