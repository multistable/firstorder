// SPDX-License-Identifier: Apache-2.0
//! What an arrival of an organisation's inbox tells, [`Arrived`], of an attempt or by a delivery (of the forge); and the bodies of an attempt's arrivals: what the inbox holds of an attempt that a pool claimed, of one that was heard to run, of one that has ended, of one that is gone, and of one that its runner (of a pool) returned, until the engine takes it.
//!
//! The arrival's kind says which of them a body is, so no body names its kind: [`Arrived`] reads the two together, and writes the body of each. Who keeps an arrival and who takes it may be programs of two releases: a reader takes a field that it does not know for no fault, and keeps a loss or an ending that it does not know as it came.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::Open;
use crate::board::{CardId, Seq};
use crate::flow::{
    AttemptNumber, AttemptRef, Ending, Loss, RunnerId, Spend, TurnNumber, UsdMicros,
};
use crate::landing::DeliveryArrival;
use crate::object::Id;
use crate::sample::Sample;

/// What an arrival tells, its kind and its body as one value: a closed set, so that who takes an arrival judges each kind that there is. Who keeps a delivery writes its arrival from this value; who keeps what is told of an attempt gives the kind and the body apart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Arrived {
    /// It tells of an attempt, by any kind of [`AttemptArrival`]'s.
    Attempt(AttemptArrival),
    /// It is a delivery (of the forge): `delivery`.
    Delivery(DeliveryArrival),
}

impl Arrived {
    /// Reads `body`, that of an arrival of the kind that `kind` writes. None where this program knows no such kind.
    ///
    /// # Errors
    ///
    /// The reader's, where the body is not of its kind's shape.
    pub fn read(kind: &str, body: &str) -> serde_json::Result<Option<Self>> {
        if kind == "delivery" {
            return Ok(Some(Self::Delivery(serde_json::from_str(body)?)));
        }
        Ok(AttemptArrival::read(kind, body)?.map(Self::Attempt))
    }

    /// Returns its body, as the inbox holds it, which [`Arrived::read`] reads by its kind.
    #[must_use]
    pub fn body(&self) -> String {
        let body = match self {
            Self::Attempt(AttemptArrival::Claimed(claimed)) => json!(claimed),
            Self::Attempt(AttemptArrival::Started(started)) => json!(started),
            Self::Attempt(AttemptArrival::Ended(ended)) => json!(ended),
            Self::Attempt(AttemptArrival::Gone(gone)) => json!(gone),
            Self::Attempt(AttemptArrival::Return(returned)) => json!(returned),
            Self::Delivery(delivery) => json!(delivery),
        };
        body.to_string()
    }
}

/// What an arrival tells of an attempt, by the arrival's kind: a closed set, so that who takes an arrival judges each kind that there is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AttemptArrival {
    /// A pool claimed it: `claimed`.
    Claimed(ClaimedArrival),
    /// It was heard to run: `started`.
    Started(StartedArrival),
    /// What ran it says that it has ended: `ended`.
    Ended(EndedArrival),
    /// It is gone from its pool: `gone`.
    Gone(GoneArrival),
    /// Its runner (of a pool) handed it back: `return`.
    Return(ReturnArrival),
}

impl AttemptArrival {
    /// Reads `body`, that of an arrival of the kind that `kind` writes. None where no arrival of an attempt that this program knows is of that kind.
    ///
    /// # Errors
    ///
    /// The reader's, where the body is not of its kind's shape.
    pub fn read(kind: &str, body: &str) -> serde_json::Result<Option<Self>> {
        Ok(Some(match kind {
            "claimed" => Self::Claimed(serde_json::from_str(body)?),
            "started" => Self::Started(serde_json::from_str(body)?),
            "ended" => Self::Ended(serde_json::from_str(body)?),
            "gone" => Self::Gone(serde_json::from_str(body)?),
            "return" => Self::Return(serde_json::from_str(body)?),
            _ => return Ok(None),
        }))
    }

    /// Returns the attempt that the arrival tells of.
    #[must_use]
    pub const fn attempt_ref(&self) -> AttemptRef {
        match self {
            Self::Claimed(claimed) => claimed.attempt_ref(),
            Self::Started(started) => started.attempt_ref(),
            Self::Ended(ended) => ended.attempt_ref(),
            Self::Gone(gone) => gone.attempt_ref(),
            Self::Return(returned) => returned.attempt_ref(),
        }
    }
}

/// The body of an arrival of the kind `claimed`: a pool claimed an attempt, by one of its runners (of a pool).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ClaimedArrival {
    /// The attempt's card.
    pub card: CardId,
    /// Its turn.
    pub turn: TurnNumber,
    /// The attempt.
    pub attempt: AttemptNumber,
    /// The pool that claimed it, by its id.
    pub pool: Id,
    /// The runner (of a pool) that made the call.
    pub runner: RunnerId,
}

/// The body of an arrival of the kind `started`: an attempt was heard to run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StartedArrival {
    /// The attempt's card.
    pub card: CardId,
    /// Its turn.
    pub turn: TurnNumber,
    /// The attempt.
    pub attempt: AttemptNumber,
}

/// The body of an arrival of the kind `ended`: what ran the attempt says that it has ended, so that nothing of it runs. Who takes one holds it against its card's turn, and against nothing else. So who keeps one takes the attempt from the attempt's token, and never from the request; asks that a pool has claimed that attempt; refuses a spend that does not read; names no line (of the log) past the last that the program gave that attempt; and takes no ending but those that it knows, and never `lost`, which is the program's word alone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EndedArrival {
    /// The attempt's card.
    pub card: CardId,
    /// Its turn.
    pub turn: TurnNumber,
    /// The attempt.
    pub attempt: AttemptNumber,
    /// How it ended, as what ran it says. What that makes of its turn is the engine's to judge.
    pub how: Open<Ending>,
    /// What this attempt alone had spent, and nothing of what the turn's attempts before it had, since the program adds those.
    pub spend: Spend,
    /// The last line (of the log) about the card that its session read, by its `seq`. Absent where it does not say.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_through: Option<Seq>,
}

/// The body of an arrival of the kind `gone`: a call of its pool that names every attempt that the pool holds does not name the attempt, so that nothing of it runs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GoneArrival {
    /// The attempt's card.
    pub card: CardId,
    /// Its turn.
    pub turn: TurnNumber,
    /// The attempt.
    pub attempt: AttemptNumber,
    /// What took it. Absent where it went as its stopping turn asked, for which no loss is written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub how: Option<Open<Loss>>,
}

/// The body of an arrival of the kind `return`: its runner (of a pool) handed the attempt back, so that nothing of it runs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReturnArrival {
    /// The attempt's card.
    pub card: CardId,
    /// Its turn.
    pub turn: TurnNumber,
    /// The attempt.
    pub attempt: AttemptNumber,
    /// What took it, as its runner (of a pool) said.
    pub how: Open<Loss>,
}

impl ClaimedArrival {
    /// Returns the attempt that was claimed.
    #[must_use]
    pub const fn attempt_ref(&self) -> AttemptRef {
        AttemptRef {
            card: self.card,
            turn: self.turn,
            attempt: self.attempt,
        }
    }
}

impl StartedArrival {
    /// Returns the attempt that was heard to run.
    #[must_use]
    pub const fn attempt_ref(&self) -> AttemptRef {
        AttemptRef {
            card: self.card,
            turn: self.turn,
            attempt: self.attempt,
        }
    }
}

impl EndedArrival {
    /// Returns the attempt that has ended.
    #[must_use]
    pub const fn attempt_ref(&self) -> AttemptRef {
        AttemptRef {
            card: self.card,
            turn: self.turn,
            attempt: self.attempt,
        }
    }
}

impl GoneArrival {
    /// Returns the attempt that is gone.
    #[must_use]
    pub const fn attempt_ref(&self) -> AttemptRef {
        AttemptRef {
            card: self.card,
            turn: self.turn,
            attempt: self.attempt,
        }
    }
}

impl ReturnArrival {
    /// Returns the attempt that was handed back.
    #[must_use]
    pub const fn attempt_ref(&self) -> AttemptRef {
        AttemptRef {
            card: self.card,
            turn: self.turn,
            attempt: self.attempt,
        }
    }
}

impl Sample for Arrived {
    /// Returns each sample of the body of each kind.
    fn samples() -> Vec<Self> {
        let attempts = [
            each(AttemptArrival::Claimed),
            each(AttemptArrival::Started),
            each(AttemptArrival::Ended),
            each(AttemptArrival::Gone),
            each(AttemptArrival::Return),
        ];
        let deliveries = DeliveryArrival::samples().into_iter().map(Self::Delivery);
        attempts
            .into_iter()
            .flatten()
            .map(Self::Attempt)
            .chain(deliveries)
            .collect()
    }
}

/// Returns each sample of the body `T` as what an arrival tells of an attempt, by the case `told`.
fn each<T: Sample>(told: fn(T) -> AttemptArrival) -> Vec<AttemptArrival> {
    T::samples().into_iter().map(told).collect()
}

impl Sample for ClaimedArrival {
    fn samples() -> Vec<Self> {
        vec![Self {
            card: CardId::numbered(1),
            turn: TurnNumber::FIRST,
            attempt: AttemptNumber::FIRST.next(),
            pool: Id::named("default"),
            runner: RunnerId::named("runner-7f9c"),
        }]
    }
}

impl Sample for StartedArrival {
    fn samples() -> Vec<Self> {
        vec![Self {
            card: CardId::numbered(1),
            turn: TurnNumber::FIRST,
            attempt: AttemptNumber::FIRST.next(),
        }]
    }
}

impl Sample for EndedArrival {
    /// Returns an attempt whose turn's work is done, which read through `seq` 3, and one that ended in a way that a newer program writes, which names no line (of the log).
    fn samples() -> Vec<Self> {
        let spend = |n| UsdMicros::new(n).map(|usd_micros| Spend { usd_micros });
        [
            (Ending::Completed.into(), spend(1_250_000), Seq::new(3)),
            (Open::Unknown("newer".into()), spend(0), None),
        ]
        .into_iter()
        .filter_map(|(how, spend, read_through)| {
            Some(Self {
                card: CardId::numbered(1),
                turn: TurnNumber::FIRST,
                attempt: AttemptNumber::FIRST.next(),
                how,
                spend: spend?,
                read_through,
            })
        })
        .collect()
    }
}

impl Sample for GoneArrival {
    /// Returns an attempt that vanished, and one that went as its stopping turn asked.
    fn samples() -> Vec<Self> {
        [Some(Loss::Vanished.into()), None]
            .into_iter()
            .map(|how| Self {
                card: CardId::numbered(1),
                turn: TurnNumber::FIRST,
                attempt: AttemptNumber::FIRST.next(),
                how,
            })
            .collect()
    }
}

impl Sample for ReturnArrival {
    /// Returns an attempt that crashed, and one lost in a way that a newer program writes.
    fn samples() -> Vec<Self> {
        [Loss::Crashed.into(), Open::Unknown("newer".into())]
            .into_iter()
            .map(|how| Self {
                card: CardId::numbered(1),
                turn: TurnNumber::FIRST,
                attempt: AttemptNumber::FIRST.next(),
                how,
            })
            .collect()
    }
}
