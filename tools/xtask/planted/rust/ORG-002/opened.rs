// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

/// A stand-in for the crate that reaches the database.
mod pg {
    /// A cell's database, bound to no organisation.
    #[derive(Default)]
    pub(crate) struct Database;
}

fn main() {
    // The fault: a cell's database is opened by its path, and its type is written nowhere.
    let _ = pg::Database::default();
}
