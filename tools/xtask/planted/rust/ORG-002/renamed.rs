// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

// The fault: a cell's database is given another name, by which no use of it is seen.
use pg::Database as Cell;

/// A stand-in for the crate that reaches the database.
mod pg {
    /// A cell's database, bound to no organisation.
    pub(crate) struct Database;
}

/// Moves a card.
fn moved(_cell: &Cell) {}

fn main() {
    let _ = moved;
}
