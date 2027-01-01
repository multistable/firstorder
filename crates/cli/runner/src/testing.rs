// SPDX-License-Identifier: Apache-2.0
//! What stands in for the parts outside a runner in a test: [`ProgramOfAPool`], for the program that answers a pool's calls, [`LauncherInMemory`], for where the pool runs turns, and [`ClusterInMemory`], for a cluster, each of which keeps what it was asked; [`EngineKey`], for the key that signs the work orders; and [`sessions`], for what a chart gives the sessions of a cluster. The crate hands them up under the feature `testing`.

mod cluster;
mod engine;
mod launcher;
mod program;
mod sessions;

/// A request that the cluster in memory was asked.
pub use crate::cluster::Asked;
/// What a test makes the launcher in memory fail at, which the suite's clauses make every launcher fail at.
pub use crate::suite::Fault;
pub use cluster::{ClusterInMemory, ClusterPlay};
pub use engine::EngineKey;
pub use launcher::{Act, LauncherInMemory};
pub use program::{Call, Play, ProgramOfAPool};
pub use sessions::sessions;
