// SPDX-License-Identifier: Apache-2.0
//! The flow's rules, as pure functions: how a card's log folds into its run, how much of every budget above it a turn may spend, where a turn's attempt is, whether it is live and what the loss of an attempt makes of its turn, which line (of the log) each thing that happens to a turn writes, what a pool's call makes of its attempts and of the offers (of an attempt) that wait for its slots, and in which order those go, when a claim lapses and a turn reaches its limit, which lines (of the log) are news, the step that a card's run, its situation and the time decide next, with its reason, and what the attempts that the store keeps make of it, why a card waits, on whom and since when, told from that same decision, and what is told of the attempt of its turn beside that, when a card's pulls are read again, what a try makes of an effect (an act owed outside), and when what fails is tried again. Beside them stand the values that the flow keeps of a pool, of an attempt, of an effect and of an organisation's pause.
//!
//! Nothing here reads a clock, the network, a file or randomness: every fact comes as a value, and what a turn did comes from its card's log.

mod attempt;
mod begin;
mod due;
mod lease;
mod loss;
mod news;
mod pool;
mod run;
mod said;
mod session;
mod share;
mod situation;
mod step;
mod turn;

pub use attempt::{Afterwards, Attempt, ClaimLine, KeptAttempt, LoggedAttempt, NotLive, live};
pub use begin::Begin;
pub use due::{
    AGAIN_AT_LEAST_SECONDS, AGAIN_AT_MOST_SECONDS, DELIVERIES_GATHER_SECONDS, EffectId, EffectKey,
    EffectKind, KeptEffect, Looked, READ_EVERY_MINUTES, Standing, TOLD_AFTER_SECONDS, TRY_SECONDS,
    again_at, due_a_read, next_read,
};
pub use lease::{LEASE_SECONDS, Lease, LeaseNumber, RENEW_SECONDS};
pub use loss::{AfterLoss, counts, judge_loss};
pub use news::{GATHERS_AT_MOST_SECONDS, GATHERS_FOR_SECONDS, News, Wake, news};
pub use pool::{
    ClaimedAttempt, GoneAttempt, JudgedClaim, KeptPool, LAPSES_AFTER_MINUTES, Listing, Pause, Pool,
    Proof, Queued, Runner, SILENT_AFTER_MINUTES, Slots, claim_order, free_slots, judge_claim,
    lapses_at, pool_audience,
};
pub use run::{AfterConsult, Follow, Follows, Owed, Run, fold};
pub use session::Session;
pub use share::{Balance, Balances, Level, Share, allowance, share};
pub use situation::{
    AfterSignoff, AgentState, AskedOf, CardState, Decided, Detail, Gate, HandedOnFor, KeptDoing,
    Known, Logged, PoolHeard, Reason, Reported, Situation, Told, Unlogged, Unsaid, Why, told, why,
};
pub use step::{JudgedStep, Judgement, Step, judge, judge_step};
pub use turn::{
    Ended, GoneLine, Phase, Running, StopLine, TURN_MINUTES, Turn, claim_line, ended_line,
    gone_line, heard_line, limit_line, lost_line, start_line, stop_line,
};
