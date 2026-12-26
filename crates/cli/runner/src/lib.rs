// SPDX-License-Identifier: Apache-2.0
//! The runner of a pool: it claims attempts, starts each where its pool runs turns, and hands back what it cannot run.
//!
//! [`Runner`] makes one `claim` and acts on its answer. The program that it calls stands behind [`PoolCalls`], and the place where the pool runs turns behind [`Launcher`]. Under the feature `testing`, `testing` holds what stands in for each in a test.

mod calls;
mod launcher;
mod runner;
#[cfg(feature = "testing")]
pub mod testing;

pub use calls::{PoolCalls, Unanswered};
pub use launcher::{Launcher, LauncherFailure};
pub use runner::{Next, Outcome, Runner, Unremoved, Unstarted, WhyUnstarted};
