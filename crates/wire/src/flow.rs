// SPDX-License-Identifier: Apache-2.0
//! The flow's shapes: the events of a card's turns and their attempts, of its hand-on and of its pulls, and the numbers and the amount that they name; a pool's calls, and the work order that a claim hands its runner (of a pool).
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

pub use attempt::{AttemptClaimed, AttemptStarted};
pub use hand::CardHandedOn;
pub use numbers::{AttemptNumber, SessionNumber, TurnNumber};
pub use order::{
    EarlierAttempt, Limits, OrderRepository, OrderSession, OrderVersion, Signature, Start,
    TagRunner, WorkOrder,
};
pub use pool::{
    AttemptRef, AttemptToken, Build, Claim, Claimed, Claims, Done, HandedClaim, NotActive,
    Register, Retire, Return, Returned, ReturnedLoss, RunnerId, Version,
};
pub use pull::{PullClosed, PullMerged, PullOpened};
pub use spend::{Spend, UsdMicros};
pub use turn::{AttemptLost, Ending, Loss, Occasion, TurnEnded, TurnStarted, TurnStopping};
