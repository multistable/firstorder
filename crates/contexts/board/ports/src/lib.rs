// SPDX-License-Identifier: Apache-2.0
//! The board's store, as a port: what keeps the log, the cards, the policies and the receipts of the commands' keys, and how a caller writes in one unit of the store; the inbox, which the same store keeps in the same units; and the cell's side, which reads every organisation's head and the newest number of its inbox.
//!
//! A database meets [`Store`] and [`Inbox`], of one organisation, and [`Cell`], of the whole cell, in an `infrastructure`; the application and the contexts above call them. Nothing here knows a database, and the suite that every store is held to, with the store that twists one call of another for the tests of a store's callers, is the feature `suite`.

mod cell;
mod chained;
mod facts;
mod failure;
mod inbox;
mod lines;
mod objects;
mod policies;
mod receipts;
mod store;
#[cfg(feature = "suite")]
pub mod suite;

pub use cell::Cell;
pub use chained::{Chained, LineAsKept};
pub use facts::{Facts, Wanted};
pub use failure::{Busy, Failure, Unread};
pub use inbox::{Arrival, ArrivalKind, ArrivalNumber, Inbox, KeptArrival, TraceContext};
pub use lines::{
    CardNamed, Counted, Fed, Followed, KeptAsk, KeptCard, Line, ListReader, ListedAsks,
    ListedCards, Paged, Read, Replay, UnreadLine, WithLines,
};
pub use objects::{KeptObject, PolicyAndObject, PolicyAndObjects};
pub use policies::KeptPolicy;
pub use receipts::KeptReceipt;
pub use store::{Locking, NOT_ITS_ORGANISATIONS, Store};
