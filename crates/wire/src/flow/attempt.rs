// SPDX-License-Identifier: Apache-2.0
//! An attempt's own lines: a pool claimed it, and it was heard to run. Each names its turn and its attempt, and its entry names the card.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::flow::{AttemptNumber, RunnerId, TurnNumber};
use crate::object::Id;
use crate::sample::Sample;

/// The payload of `attempt.claimed`: a pool claimed an attempt of a turn, by one of its runners (of a pool).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AttemptClaimed {
    /// The turn.
    pub turn: TurnNumber,
    /// The attempt that was claimed.
    pub attempt: AttemptNumber,
    /// The pool that claimed it, by its id.
    pub pool: Id,
    /// The runner (of a pool) that made the call.
    pub runner: RunnerId,
}

/// The payload of `attempt.started`: an attempt of a turn was heard to run, by the first report of its host.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AttemptStarted {
    /// The turn.
    pub turn: TurnNumber,
    /// The attempt that was heard to run.
    pub attempt: AttemptNumber,
}

impl Sample for AttemptClaimed {
    fn samples() -> Vec<Self> {
        vec![Self {
            turn: TurnNumber::FIRST,
            attempt: AttemptNumber::FIRST.next(),
            pool: Id::named("default"),
            runner: RunnerId::named("runner-7f9c"),
        }]
    }
}

impl Sample for AttemptStarted {
    fn samples() -> Vec<Self> {
        vec![Self {
            turn: TurnNumber::FIRST,
            attempt: AttemptNumber::FIRST.next(),
        }]
    }
}
