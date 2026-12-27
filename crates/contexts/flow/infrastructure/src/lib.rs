// SPDX-License-Identifier: Apache-2.0
//! The flow's store on Postgres: the engine's lease, kept in a unit of its own, and its place in each organisation's feed and each card's due time, kept in a unit of the board's store.
//!
//! [`PostgresStore`] meets the port `Store` of `firstorder-flow-ports` for one organisation, its unit a transaction of `firstorder-pg` bound to that organisation, the one that the board's store of that organisation writes in. [`PostgresCell`] meets the port `Cell` for the whole cell, each call a transaction of its own bound to none, which alone claims and renews the lease, and reads every organisation's places and which organisations hold cards due. [`migrate`] brings a database to the shape that the store's queries were described against: each query is checked against that shape as the crate is built, from its description in the crate's folder `.sqlx`, so that a build needs no database. [`HISTORY`] names the table that keeps which of them a database has run, and [`fits`] reads whether they are all there.

mod cell;
mod columns;
mod failures;
mod fleet;
mod history;
mod places;
mod runs;
mod steps;
mod store;

pub use cell::PostgresCell;
pub use history::{HISTORY, fits, migrate};
pub use store::PostgresStore;
