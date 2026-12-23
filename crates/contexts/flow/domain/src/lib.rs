// SPDX-License-Identifier: Apache-2.0
//! The flow's rules, as pure functions: how a card's log folds into its run, what the loss of an attempt makes of its turn, which lines (of the log) are news, the step that a card's run, its situation and the time decide next, and when a card's pulls are read again.
//!
//! Nothing here reads a clock, the network, a file or randomness: every fact comes as a value, and what a turn did comes from its card's log.

mod begin;
mod lease;
mod loss;
mod news;
mod reads;
mod run;
mod said;
mod session;
mod situation;
mod step;
mod turn;

pub use begin::Begin;
pub use lease::{LEASE_SECONDS, Lease, LeaseNumber, RENEW_SECONDS};
pub use loss::{AfterLoss, judge_loss};
pub use news::{GATHERS_AT_MOST_SECONDS, GATHERS_FOR_SECONDS, News, Wake, news};
pub use reads::{Looked, READ_EVERY_MINUTES, due_a_read, next_read};
pub use run::{Follow, Follows, Owed, Run, fold};
pub use session::Session;
pub use situation::{Decided, Gate, Situation};
pub use step::{Step, next_step};
pub use turn::{Ended, Phase, Running, Turn};
