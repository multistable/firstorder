// SPDX-License-Identifier: Apache-2.0
//! The board's store on Postgres: the log, its head, the boards, the cards, the policies and the commands' keys, kept by one unit at a time.
//!
//! [`PostgresStore`] meets the port `Store` of `firstorder-board-ports`, its unit a transaction of `firstorder-pg`, so that another context's store writes in the same one. [`migrate`] brings a database to the shape that the store's queries were described against: each query is checked against that shape as the crate is built, from its description in the crate's folder `.sqlx`, so that a build needs no database.

mod facts;
mod failures;
mod history;
mod keys;
mod lines;
mod log;
mod policies;
mod reads;
mod steps;
mod store;

pub use history::migrate;
pub use store::PostgresStore;
