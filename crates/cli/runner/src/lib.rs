// SPDX-License-Identifier: Apache-2.0
//! The runner of a pool: it claims attempts, and starts each that it can where its pool runs turns.
//!
//! [`Runner`] makes one `claim` and acts on its answer. It is designed to hand back to the program what it cannot run, and today it tells its caller alone. The program that it calls stands behind [`PoolCalls`], and the place where the pool runs turns behind [`Launcher`]. Under the feature `testing`, `testing` holds what stands in for each in a test.

mod calls;
mod launcher;
mod runner;
#[cfg(feature = "testing")]
pub mod testing;

pub use calls::{PoolCalls, Unanswered};
pub use launcher::{Launcher, LauncherFailure};
pub use runner::{Next, Outcome, Runner, Unremoved, Unstarted, WhyUnstarted};
