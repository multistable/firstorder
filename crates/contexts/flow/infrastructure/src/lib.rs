// SPDX-License-Identifier: Apache-2.0
//! The flow's store on Postgres: the engine's lease, its place in the feed and each card's due time, kept in a unit of the board's store.
//!
//! [`PostgresStore`] meets the port `Store` of `firstorder-flow-ports`, its unit a transaction of `firstorder-pg`, the one that the board's store writes in. [`migrate`] brings a database to the shape that the store's queries were described against: each query is checked against that shape as the crate is built, from its description in the crate's folder `.sqlx`, so that a build needs no database.

mod columns;
mod failures;
mod fleet;
mod history;
mod runs;
mod steps;
mod store;

pub use history::migrate;
pub use store::PostgresStore;
