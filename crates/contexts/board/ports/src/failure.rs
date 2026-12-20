// SPDX-License-Identifier: Apache-2.0
//! Why a store did not do what it was asked.

/// Why a store did not do what it was asked, from a closed set: each case says what its caller does next. A unit that met one before [`Store::finish`](crate::Store::finish) wrote nothing; a connection lost during it leaves it unknown whether the unit was kept.
///
/// A failure that the database itself reports is read into the case that it is: one that may pass is [`Failure::Busy`], and a store whose shape is missing [`Failure::Corrupt`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// A lock was not given in time, the database broke the tie between two units, or it reported a failure of its own that may pass. The caller may run the command again.
    Busy,
    /// The connection was lost, and with it the unit. Lost before [`Store::finish`](crate::Store::finish), the unit wrote nothing, and the caller may run the command again; lost during it, whether the unit was kept is unknown, so the caller does not run the command again by itself, and says that it does not know whether the command was kept.
    Lost,
    /// Another unit kept the same new thing first: a policy, or a card of the same id that it created on another board. Two units cannot race for anything else, since a card is created under its board's lock. It shows at the call that writes the new thing, never at [`Store::finish`](crate::Store::finish). The caller runs the command once more, and then finds what the other unit kept.
    Raced,
    /// The caller broke the port's order, as the sentence says: a lock out of order, a lock after the time was read, or a line on a card that the unit did not name by [`Store::lock`](crate::Store::lock), or on one that the store does not hold. The caller refuses with `bug`.
    Misused(&'static str),
    /// What the store holds, or would write, breaks a bound of its shape, as the sentence says: a number past its bound, a line that does not read, or a part of the store's shape that is missing. The caller refuses with `bug`.
    Corrupt(String),
}
