// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

/// A stand-in for the crate that reaches the database.
mod pg {
    /// A cell's database, bound to no organisation.
    pub(crate) struct Database;
}

/// What moves cards.
struct Mover {
    // The fault: a cell's database is kept as a field.
    _database: pg::Database,
}

fn main() {
    let _: Option<Mover> = None;
}
