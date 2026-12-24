// SPDX-License-Identifier: Apache-2.0
//! The plumbing of Postgres, which decides nothing and knows no part of the program: a database and its address, bound to no key or to one, its transactions with the order of their steps and their one time, how long a connection waits, the failures that a caller tells apart and the one reading of a failure as a store's, the run of a context's migrations under a history of its own and the reading of whether a history fits them, and an empty database for each test, which the migrations' role owns and a role that the test names reaches.
//!
//! Each `infrastructure` crate that speaks to Postgres takes its transactions from here, so that the stores of two contexts can write in one.

mod address;
mod bound;
mod database;
mod failure;
mod key;
mod migrations;
mod test_database;
mod timeouts;
mod transaction;

pub use address::{Address, Asker, Unread};
pub use bound::Bound;
pub use database::Database;
pub use failure::{Failure, Reading};
pub use key::{Key, NoKey};
pub use migrations::{Fit, Unmigrated, fits, migrate};
pub use test_database::{NotMade, TestDatabase};
pub use timeouts::Timeouts;
pub use transaction::Transaction;
