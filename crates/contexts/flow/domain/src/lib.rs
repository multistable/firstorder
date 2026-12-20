// SPDX-License-Identifier: Apache-2.0
//! The flow's rules, as pure functions: how the lines of a card's log fold into its run, and what the loss of an attempt makes of its turn.
//!
//! Nothing here reads a clock, the network, a file or randomness: every fact comes as a value, and the lines that the program writes of a turn come from its log.

mod loss;
mod run;
mod session;
mod turn;

pub use loss::{AfterLoss, judge_loss};
pub use run::{Run, fold};
pub use session::Session;
pub use turn::{Ended, Phase, Running, Turn};
