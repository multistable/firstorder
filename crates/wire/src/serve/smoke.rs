// SPDX-License-Identifier: Apache-2.0
//! What `smoke` says of each step of its card's walk, what it answers once the walk is whole, and how far a walk came that failed.

use schemars::JsonSchema;
use serde::Serialize;

use crate::Sample;
use crate::board::{CardId, Seq};
use crate::flow::{AttemptNumber, TurnNumber};
use crate::object::Id;

/// A step of a card's walk, from the card's creation to the end of its turn and its close, in the order that `smoke` waits for them, from a set that may grow. A line of the log says each, and nothing else passes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    /// The card was created.
    Created,
    /// The engine began the card's first turn.
    Begun,
    /// The pool that the command named claimed the turn's first attempt.
    Claimed,
    /// That attempt was heard to run.
    Started,
    /// The turn ended completed, by that attempt, with nothing spent.
    Ended,
    /// The command closed the card.
    Closed,
}

/// A step that a card's walk took: the line of the log that says it, and when that line was written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Walked {
    /// The step.
    pub step: Step,
    /// The number of the line that says it.
    pub seq: Seq,
    /// How many milliseconds after the card's creation the line was written, by the database's clock.
    pub after_ms: u32,
}

/// What `smoke` answers once its card's walk is whole.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Smoke {
    /// The card that the command created, and closed.
    pub card: CardId,
    /// The card's turn that was walked: its first.
    pub turn: TurnNumber,
    /// The turn's attempt that was walked: its first.
    pub attempt: AttemptNumber,
    /// The pool that claimed the attempt, which is the one that the command named.
    pub pool: Id,
    /// Each step, in the walk's order.
    pub steps: Vec<Walked>,
}

/// How far a walk came that failed: the `details` of the refusal `smoke_failed`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Unfinished {
    /// The card that the command created.
    pub card: CardId,
    /// Each step that was seen, in the walk's order.
    pub steps: Vec<Walked>,
    /// The number of the line by which the command closed the card, as the server answered it. Absent where the server did not answer that it closed the card, which may be open still.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closed: Option<Seq>,
}

impl Sample for Walked {
    /// Returns every step of a whole walk, in its order.
    fn samples() -> Vec<Self> {
        let steps = [
            (Step::Created, 7, 0),
            (Step::Begun, 9, 40),
            (Step::Claimed, 10, 1_870),
            (Step::Started, 11, 2_310),
            (Step::Ended, 14, 9_450),
            (Step::Closed, 15, 10_520),
        ];
        steps
            .into_iter()
            .filter_map(|(step, seq, after_ms)| {
                Some(Self {
                    step,
                    seq: Seq::new(seq)?,
                    after_ms,
                })
            })
            .collect()
    }
}

impl Sample for Smoke {
    fn samples() -> Vec<Self> {
        vec![Self {
            card: CardId::numbered(1),
            turn: TurnNumber::FIRST,
            attempt: AttemptNumber::FIRST,
            pool: Id::named("default"),
            steps: Walked::samples(),
        }]
    }
}

impl Sample for Unfinished {
    /// Returns a walk whose turn began and was claimed by no pool, and whose card was closed; and the same one where the server did not answer that it closed the card.
    fn samples() -> Vec<Self> {
        let steps: Vec<Walked> = Walked::samples().into_iter().take(2).collect();
        [Seq::new(10), None]
            .map(|closed| Self {
                card: CardId::numbered(1),
                steps: steps.clone(),
                closed,
            })
            .to_vec()
    }
}
