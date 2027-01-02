// SPDX-License-Identifier: Apache-2.0
//! What is told of the attempt that a card's turn runs as, beside why the card waits: which it is and where it is, when it was last heard to run, when it is silent, and what its turn does.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::flow::{AttemptNumber, TurnNumber};
use crate::sample::Sample;
use crate::{Grows, Open, Time};

/// What is told of the attempt that a card's turn runs as. It names no pool and nothing that runs there, and says nothing of what the attempt spends.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AttemptTold {
    /// The number of the turn, among the card's.
    pub turn: TurnNumber,
    /// The number of the attempt, among the turn's.
    pub attempt: AttemptNumber,
    /// Where it is.
    pub is: Open<AttemptIs>,
    /// When its turn host last reported. Absent until it has, and where the attempt was asked to go before it had.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reported_at: Option<Time>,
    /// When it is silent, unless a report comes before then: from that time on, nothing says that it still runs. Absent where `reported_at` is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub silent_at: Option<Time>,
    /// What its turn does. Absent where no report has said it, and where the turn's words are held and the reader is not shown them: the answer says nothing of that.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub doing: Option<DoingTold>,
}

/// What a turn does, as its reports say it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DoingTold {
    /// What the last report that says it says: the agent's own words, which nobody has checked.
    pub says: String,
    /// Whether those words hold hidden text. Absent where they hold none.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub says_hides: bool,
    /// Since when its reports say it in the same words.
    pub since: Time,
}

/// Where an attempt that is not gone is, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum AttemptIs {
    /// It is offered to a pool, and none has claimed it.
    Offered,
    /// A pool claimed it, and it has not been heard to run.
    Claimed,
    /// It was heard to run.
    Started,
    /// It was asked to go, and is not known to be gone.
    Leaving,
}

impl Grows for AttemptIs {}

impl Sample for AttemptTold {
    /// Returns what is told of an attempt that runs, whose turn says what it does in words that hide something, and of one that no pool has claimed.
    fn samples() -> Vec<Self> {
        let at = Time::sample();
        let started = Self {
            turn: TurnNumber::FIRST,
            attempt: AttemptNumber::FIRST,
            is: AttemptIs::Started.into(),
            reported_at: Some(at),
            silent_at: Some(at),
            doing: Some(DoingTold {
                says: "Reading the code.\u{e0041}".to_owned(),
                says_hides: true,
                since: at,
            }),
        };
        let offered = Self {
            is: AttemptIs::Offered.into(),
            reported_at: None,
            silent_at: None,
            doing: None,
            ..started.clone()
        };
        vec![started, offered]
    }
}
