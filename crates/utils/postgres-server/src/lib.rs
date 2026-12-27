// SPDX-License-Identifier: Apache-2.0
//! A Postgres server on a person's own machine, which decides nothing and knows no part of the program.
//!
//! It says which build of Postgres a machine takes, and what that build's archive must be. It fetches none yet, and starts none.

mod archive;
mod builds;
mod platform;

pub use archive::Archive;
pub use platform::{NoBuild, Platform, Processor, System};
