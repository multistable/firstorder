// SPDX-License-Identifier: Apache-2.0
//! The flow's store, as a port: the engine's lease, its place in the feed and each card's due time, written in a unit of the board's store.
//!
//! A database meets [`Store`] in an `infrastructure`; the application and the processes above call it. Nothing here knows a database, and the suite that every store is held to is the feature `suite`.

mod failure;
mod store;
#[cfg(feature = "suite")]
pub mod suite;

pub use failure::Failure;
pub use store::{NOT_ITS_ORGANISATIONS, Store};
