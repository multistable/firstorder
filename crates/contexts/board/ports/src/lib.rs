// SPDX-License-Identifier: Apache-2.0
//! The board's store, as a port: what keeps the log, the cards, the policies and the receipts of the commands' keys, and how a caller writes in one unit of the store.
//!
//! A database meets [`Store`] in an `infrastructure`; the application and the contexts above call it. Nothing here knows a database, and the suite that every store is held to, with the store that twists one call of another for the tests of a store's callers, is the feature `suite`.

mod chained;
mod facts;
mod failure;
mod lines;
mod policies;
mod receipts;
mod store;
#[cfg(feature = "suite")]
pub mod suite;

pub use chained::{Chained, LineAsKept};
pub use facts::{Facts, Wanted};
pub use failure::Failure;
pub use lines::{Fed, Followed, Line, Read, Replay};
pub use policies::KeptPolicy;
pub use receipts::KeptReceipt;
pub use store::{Locking, NOT_ITS_ORGANISATIONS, Store};
