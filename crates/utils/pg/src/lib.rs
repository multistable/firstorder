// SPDX-License-Identifier: Apache-2.0
//! The plumbing of Postgres: a database and its address, bound to no key or to one, its transactions with the order of their steps, the rows that they hold and their one time, how long a connection waits, the failures that a caller tells apart and the one reading of a failure as a store's, the run of a context's migrations under a history of its own, told the names of the roles that the caller keys, and the reading of whether a history fits them, the catalogue check of the roles that a row rule binds and of the tables that it keeps apart, the reading of what keeps a database's role from serving, and an empty database for each test, taken as the database role that the test names.
//!
//! Each `infrastructure` crate that speaks to Postgres takes its transactions from here, so that the stores of two contexts can write in one.

mod address;
mod bound;
mod catalogue;
mod database;
mod failure;
mod key;
mod migrations;
mod store_database;
mod test_database;
#[cfg(feature = "test-server")]
mod test_server;
mod timeouts;
mod tls;
mod transaction;
mod unready;

pub use address::{Address, Asker, BySocket, Login, Unread};
pub use bound::Bound;
pub use catalogue::{Across, Flaw, Gap, catalogue, keyed, keyed_across};
pub use database::{Database, NoPassword, Password, PasswordSource, Unopened};
pub use failure::{Failure, Reading};
pub use key::{Key, NoKey};
pub use migrations::{
    DatabaseRoles, Fit, Misfit, TOLD, Unfit, Unmigrated, fits, made_roles, migrate, told_declared,
    told_read,
};
pub use store_database::{DatabaseRole, StoreDatabase};
pub use test_database::{NotMade, TestDatabase, Unmade};
#[cfg(feature = "test-server")]
pub use test_server::{Met, TestAuthority, TestServer};
pub use timeouts::Timeouts;
pub use transaction::{Isolation, Transaction};
pub use unready::{Unready, unready};
