// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

/// A stand-in for the crate that reaches the database.
mod pg {
    /// A cell's database, bound to no organisation.
    pub(crate) struct Database;
}

/// What one organisation keeps of its cards, under a name of the type `N`.
struct CardStore<N>(N);

impl<N> CardStore<N> {
    /// Returns the store on `_database`.
    // The fault: a store of a type with parameters is made from a cell's database, by its path and by reference.
    fn new(name: N, _database: &pg::Database) -> Self {
        Self(name)
    }
}

fn main() {
    let _ = CardStore::<String>::new;
}
