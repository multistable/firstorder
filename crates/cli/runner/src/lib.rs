// SPDX-License-Identifier: Apache-2.0
//! The runner of a pool: it claims attempts, starts each that it can where its pool runs turns, and hands back what it cannot run.
//!
//! [`Runner::run`] registers a runner and goes round until something ends it, and [`Runner::round`] is one round: what was lost is returned, one `claim` is made, and its answer is acted on. What it starts an attempt from is its [`Orders`]: the work order that the engine signed, checked by an [`OrderKey`], where it was given one. The program that it calls stands behind [`ProgramCalls`], which [`ProgramOverHttp`] makes over HTTP, and the place where the pool runs turns behind [`Launcher`]. [`Cluster`] is what a runner asks of a cluster, for the attempts that run in one. Under the feature `suite`, `suite` holds every launcher to what [`Launcher`] says. Under the feature `testing`, `testing` holds what stands in for each of the three in a test, and for a cluster.

mod calls;
mod cluster;
mod http;
mod launcher;
mod machine;
mod orders;
mod rounds;
mod runner;
#[cfg(feature = "suite")]
pub mod suite;
#[cfg(feature = "testing")]
pub mod testing;

pub use calls::{ProgramCalls, Unanswered};
pub use cluster::{
    Cluster, ClusterFailure, ClusterPool, JobSeen, JobSession, JobUid, Making, Removal, SecretFiles,
};
pub use http::ProgramOverHttp;
pub use launcher::{Held, Launcher, LauncherFailure, Standing};
pub use machine::{Ending, MachineLauncher, Process, Program, SUPERVISOR, Waits, supervise};
pub use orders::{OrderKey, Orders};
pub use rounds::{Finished, Went, Word};
pub use runner::{Halt, Outcome, Runner, Unremoved, Unstarted, WhyUnstarted};
