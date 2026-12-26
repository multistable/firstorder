// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

/// A stand-in for the crate that reaches the database.
mod pg {
    /// A cell's database, bound to no organisation.
    pub(crate) struct Database;

    /// A database that is bound to one organisation.
    pub(crate) struct Bound;
}

// The fault: a cell's database is given another name, in a list of names.
use pg::{Bound, Database as Cell};

/// Moves a card.
fn moved(_cell: &Cell, _bound: &Bound) {}

fn main() {
    let _ = moved;
}
