// SPDX-License-Identifier: Apache-2.0
//! What stands in for the two parts outside a runner in a test: [`ProgramOfAPool`], for the program that answers a pool's calls, and [`LauncherInMemory`], for where the pool runs turns. Each keeps what it was asked. The crate hands them up under the feature `testing`.

mod launcher;
mod program;

/// What a test makes the launcher in memory fail at, which the suite's clauses make every launcher fail at.
pub use crate::suite::Fault;
pub use launcher::{Act, LauncherInMemory};
pub use program::{Call, Play, ProgramOfAPool};
