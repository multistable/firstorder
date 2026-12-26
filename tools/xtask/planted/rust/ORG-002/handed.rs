// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

use pg::Database;

/// A stand-in for the crate that reaches the database.
mod pg {
    /// A cell's database, bound to no organisation.
    pub(crate) struct Database;
}

/// Moves a card.
// The fault: a function that no list names is handed a cell's database.
fn moved(_database: &Database) {}

fn main() {
    let _ = moved;
}
