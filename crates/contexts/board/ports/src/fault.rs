// SPDX-License-Identifier: Apache-2.0
//! Why a store did not do what it was asked.

/// Why a store did not do what it was asked, from a closed set: each case says what its caller does next. A unit that met one writes nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    /// A lock was not given in time, or the database broke the tie between two units. The caller refuses with `busy`, and the same command with the same key may be sent again.
    Busy,
    /// The connection was lost, and with it the unit. The caller refuses with `busy`: the unit wrote nothing, so the same key may be sent again.
    Lost,
    /// Another unit kept the same new thing first: the same key, the same card, or the same number on a board. The caller runs the command once more, and then finds the receipt or the card that the other unit kept.
    Raced,
    /// The caller broke the port's order, as the sentence says: a lock out of order, a lock after the time was read, or a line on a card that the unit did not lock. The caller refuses with `bug`.
    Misused(&'static str),
    /// What the store holds, or would write, breaks a bound of its shape, as the sentence says: a number past its bound, or a line that does not read. The caller refuses with `bug`, and nothing is written.
    Corrupt(String),
}
