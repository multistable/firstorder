// SPDX-License-Identifier: Apache-2.0
//! The board's store on Postgres: the log, its head, the boards, the cards, the policies and what is kept of their objects, the commands' keys and the inbox, kept by one unit at a time.
//!
//! [`PostgresStore`] meets the ports `Store` and `Inbox` of `firstorder-board-ports`, its unit a transaction of `firstorder-pg`, so that another context's store writes in the same one. [`PostgresCell`] meets its port `Cell`, the cell's side, on a database bound to no organisation. [`migrate`] brings a database to the shape that the store's queries were described against, but one that [`migratable`] says that it refuses, and [`fits`] reads whether it is there, writing nothing: each query is checked against that shape as the crate is built, from its description in the crate's folder `.sqlx`, so that a build needs no database. [`HISTORY`] names the table that keeps which of them a database has run, and [`DIGESTS`] the one that refuses.
//!
//! Under the feature `testing`, which only tests turn on, the module `testing` gives the store's own tests and those of the contexts above and of the host an empty database of the board's shape, and the means to end a process of theirs in the middle of a unit.

mod cell;
mod facts;
mod failures;
mod history;
mod inbox;
mod keys;
mod lines;
mod links;
mod log;
mod policies;
mod reads;
mod steps;
mod store;
#[cfg(feature = "testing")]
pub mod testing;

pub use cell::PostgresCell;
pub use history::{DIGESTS, HISTORY, NotMigrated, fits, migratable, migrate};
pub use store::PostgresStore;
