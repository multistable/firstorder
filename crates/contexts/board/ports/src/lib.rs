// SPDX-License-Identifier: Apache-2.0
//! The board's store, as a port: what keeps the log, the cards, the receipts and the policies, and how a caller writes in one unit of the store.
//!
//! A database meets [`Store`] in an `infrastructure`; the application and the contexts above call it. Nothing here knows a database, and the suite that every store is held to is the feature `suite`.

mod facts;
mod fault;
mod lines;
mod policies;
mod receipts;
mod store;
#[cfg(feature = "suite")]
pub mod suite;

pub use facts::{Facts, Wanted};
pub use fault::Fault;
pub use lines::{Fed, Followed, Line, Read, Replayed};
pub use policies::KeptPolicy;
pub use receipts::{Kept, Keyed};
pub use store::Store;
