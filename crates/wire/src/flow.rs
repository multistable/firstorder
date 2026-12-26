// SPDX-License-Identifier: Apache-2.0
//! The flow's shapes: the events of a card's turns and their attempts, of its hand-on and of its pulls, and the numbers, the amount and the ids that they name; and the call `claim` of a pool, with the work order that it hands out.
//!
//! Each file holds one concept: its values, the payloads of its events, and their samples. The log's one sum of events, in [`log`](crate::log), holds each payload as a case of its own.

mod attempt;
mod hand;
mod numbers;
mod order;
mod pool;
mod pull;
mod spend;
mod turn;

pub use attempt::{AttemptClaimed, AttemptStarted, RunnerId};
pub use hand::CardHandedOn;
pub use numbers::{AttemptNumber, SessionNumber, TurnNumber};
pub use order::{
    ConversationStart, EarlierAttempt, OrderLimits, OrderRepository, OrderSession, OrderVersion,
    TagRunner, WorkOrder,
};
pub use pool::{
    AttemptRef, AttemptToken, ClaimAnswer, ClaimCall, Claims, HandedClaim, HandedOrder, NotActive,
    RunnerBuild, RunnerVersion,
};
pub use pull::{PullClosed, PullMerged, PullOpened};
pub use spend::{Spend, UsdMicros};
pub use turn::{AttemptLost, Ending, Loss, Occasion, TurnEnded, TurnStarted, TurnStopping};
