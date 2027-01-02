// SPDX-License-Identifier: Apache-2.0
//! The flow's shapes: the events of a card's turns and their attempts, of its hand-on, of its pulls and of an effect of its that keeps failing, and those of an organisation's pause, with how the organisation stands, as it is told; the numbers, the amount and the ids that they name; the four calls of a pool, with the work order that a `claim` hands out; what a turn host reports, is answered, and says of the end of its attempt; the bodies of an attempt's arrivals, which the inbox holds; the one sum of what an arrival tells, by its kind; the values of a pool's sessions, which its chart writes as one file; and why a card waits, as it is told, with the attempt of its turn beside it.
//!
//! Each file holds one concept: its values, the payloads of its events, and their samples. The log's one sum of events, in [`log`](crate::log), holds each payload as a case of its own.

mod arrival;
mod attempt;
mod effect;
mod hand;
mod numbers;
mod order;
mod organisation;
mod pool;
mod pull;
mod report;
mod sessions;
mod spend;
mod turn;
mod why;

pub use arrival::{
    Arrived, AttemptArrival, ClaimedArrival, EndedArrival, GoneArrival, ReturnArrival,
    StartedArrival,
};
pub use attempt::{AttemptClaimed, AttemptStarted, RunnerId};
pub use effect::{EffectFailed, OwedAct};
pub use hand::CardHandedOn;
pub use numbers::{AttemptNumber, SessionNumber, TurnNumber};
pub use order::{
    ConversationStart, EarlierAttempt, OrderLimits, OrderRepository, OrderSession, OrderVersion,
    SignedOrder, TagRunner, WorkOrder,
};
pub use organisation::{OrgPaused, OrgResumed, OrganisationState, StandingPause};
pub use pool::{
    Acknowledged, AttemptRef, AttemptToken, ClaimAnswer, ClaimCall, Claims, HandedClaim,
    HandedOrder, NotActive, RegisterCall, RetireCall, ReturnAnswer, ReturnCall, ReturnedLoss,
    RunnerBuild, RunnerVersion, WhyNeverStarted,
};
pub use pull::{PullClosed, PullMerged, PullOpened};
pub use report::{Doing, EndCall, ReportAnswer, ReportCall, ToldEnding};
pub use sessions::{PoolSessions, SessionKind, SessionKinds, SessionToleration};
pub use spend::{Spend, UsdMicros};
pub use turn::{AttemptLost, Ending, Loss, Occasion, TurnEnded, TurnStarted, TurnStopping};
pub use why::{
    AttemptIs, AttemptTold, CardWhy, DoingTold, PolicyRow, Since, StateCode, Station, WaitsOn,
};
