// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

use pg::Database;

/// A stand-in for the crate that reaches the database.
mod pg {
    /// A cell's database, bound to no organisation.
    pub(crate) struct Database;
}

/// What one organisation keeps.
struct PostgresStore;

impl PostgresStore {
    /// Returns the store on `_database`.
    // The fault: the store is made from a cell's database, by its bare name.
    fn new(_database: Database) -> Self {
        Self
    }
}

fn main() {
    let _ = PostgresStore::new;
}
