// SPDX-License-Identifier: Apache-2.0
//! No fault: a tests' database and the roles of a database are other types than a cell's database.

use std::process::ExitCode;

/// A stand-in for the crate that reaches the database.
mod pg {
    /// A database of a test's own.
    #[derive(Default)]
    pub(crate) struct TestDatabase;

    /// The roles that a database is used by.
    pub(crate) struct DatabaseRoles {
        /// The role that owns the tables.
        pub(crate) owner: String,
    }
}

/// Returns whether `roles` name an owner of the tables of `_test`.
const fn owned(_test: &pg::TestDatabase, roles: &pg::DatabaseRoles) -> bool {
    !roles.owner.is_empty()
}

fn main() -> ExitCode {
    let owner = std::env::args().nth(1).unwrap_or_default();
    let test = pg::TestDatabase::default();
    ExitCode::from(u8::from(owned(&test, &pg::DatabaseRoles { owner })))
}
