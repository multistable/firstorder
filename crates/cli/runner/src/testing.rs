// SPDX-License-Identifier: Apache-2.0
//! What stands in for the parts outside a runner in a test: [`ProgramOfAPool`], for the program that answers a pool's calls, and [`LauncherInMemory`], for where the pool runs turns, each of which keeps what it was asked; and [`EngineKey`], for the key that signs the work orders. The crate hands them up under the feature `testing`.

mod engine;
mod launcher;
mod program;

/// What a test makes the launcher in memory fail at, which the suite's clauses make every launcher fail at.
pub use crate::suite::Fault;
pub use engine::EngineKey;
pub use launcher::{Act, LauncherInMemory};
pub use program::{Call, Play, ProgramOfAPool};
