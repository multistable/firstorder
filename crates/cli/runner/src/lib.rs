// SPDX-License-Identifier: Apache-2.0
//! The runner of a pool: it claims attempts, starts each that it can where its pool runs turns, and hands back what it cannot run.
//!
//! [`Runner::run`] registers a runner and goes round until something ends it, and [`Runner::round`] is one round: what was lost is returned, one `claim` is made, and its answer is acted on. What it starts an attempt from is its [`Orders`]: the work order that the engine signed, where it was given the key to check one by. The program that it calls stands behind [`ProgramCalls`], which [`ProgramOverHttp`] makes over HTTP, and the place where the pool runs turns behind [`Launcher`]. [`MachineLauncher`] runs them as processes of a machine, and [`ClusterLauncher`] as Jobs of a cluster, which it asks through [`Cluster`]. Under the feature `suite`, `suite` holds every launcher to what [`Launcher`] says. Under the feature `testing`, `testing` holds what stands in for each of the three in a test, and for a cluster.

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

pub use calls::{PoolCall, ProgramCalls, Unanswered};
pub use cluster::{
    AttemptSeen, Cluster, ClusterFailure, ClusterLauncher, ClusterPool, JobSeen, JobSession,
    JobUid, KindSession, Making, PoolSeen, Removal, SecretFiles, Sessions, Toleration, Unbegun,
};
pub use http::ProgramOverHttp;
pub use launcher::{Held, Launcher, LauncherFailure, Removed, Standing};
pub use machine::{Ending, MachineLauncher, Process, Program, SUPERVISOR, Waits, supervise};
pub use orders::Orders;
pub use rounds::{Finished, Went, Word};
pub use runner::{Halt, Outcome, PoolName, Runner, Unremoved, Unstarted};
