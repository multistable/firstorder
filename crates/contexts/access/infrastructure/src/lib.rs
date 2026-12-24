// SPDX-License-Identifier: Apache-2.0
//! Access's store on Postgres: an organisation and its members, made in a unit of its own; and the actors, each person by their address and the platform by none, and the tokens of ours, each by its hash alone, written in a unit of the board's store.
//!
//! [`PostgresStore`] meets the port `Store` of `firstorder-access-ports`, its unit a transaction of `firstorder-pg`: the board's store's own, or one that the store begins itself. [`migrate`] brings a database to the shape that the store's queries were described against: each query is checked against that shape as the crate is built, from its description in the crate's folder `.sqlx`, so that a build needs no database.
//!
//! Under the feature `testing`, which only tests turn on, the module `testing` gives the tests of access's application an empty database of access's shape, and its units.

mod failures;
mod history;
mod store;
#[cfg(feature = "testing")]
pub mod testing;

pub use history::{DatabaseRoles, migrate};
pub use store::PostgresStore;
