// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

/// A stand-in for the crate that reaches the database.
mod pg {
    /// A database that is bound to one organisation.
    pub(crate) struct Bound;
}

/// An organisation's id.
struct OrganisationId;

/// What one organisation keeps.
struct PostgresStore;

impl PostgresStore {
    /// Returns the store on `_database`.
    // The fault: the store takes an organisation beside its database, which may be another's.
    fn new(_database: pg::Bound, _id: OrganisationId) -> Self {
        Self
    }
}

fn main() {
    let _ = PostgresStore::new;
}
