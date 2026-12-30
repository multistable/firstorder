// SPDX-License-Identifier: Apache-2.0
//! The bodies of an attempt's arrivals: what an organisation's inbox holds of an attempt that a pool claimed, of one that is gone, and of one that its runner (of a pool) returned, until the engine takes it.
//!
//! The arrival's kind says which of the three a body is, so no body names its kind. Who keeps an arrival and who takes it may be programs of two releases: a reader takes a field that it does not know for no fault, and keeps a loss that it does not know as it came.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Open;
use crate::board::CardId;
use crate::flow::{AttemptNumber, AttemptRef, Loss, RunnerId, TurnNumber};
use crate::object::Id;
use crate::sample::Sample;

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
