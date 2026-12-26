// SPDX-License-Identifier: Apache-2.0
//! No fault: a store is made from an organisation's database, and another function of it takes an organisation.

use std::process::ExitCode;

/// A stand-in for the crate that reaches the database.
mod pg {
    /// A database that is bound to one organisation.
    pub(crate) struct Bound {
        /// The organisation's key.
        pub(crate) key: String,
    }
}

/// An organisation's id.
struct OrganisationId(String);

/// What one organisation keeps.
struct PostgresStore {
    /// The organisation's database.
    database: pg::Bound,
}

impl PostgresStore {
    /// Returns the store of the organisation that `database` is bound to.
    const fn new(database: pg::Bound) -> Self {
        Self { database }
    }

    /// Returns whether the store is the organisation's of the id `id`.
    fn is_of(&self, id: &OrganisationId) -> bool {
        self.database.key == id.0
    }
}

fn main() -> ExitCode {
    let mut words = std::env::args();
    let key = words.next().unwrap_or_default();
    let store = PostgresStore::new(pg::Bound { key });
    let id = OrganisationId(words.next().unwrap_or_default());
    ExitCode::from(u8::from(store.is_of(&id)))
}
