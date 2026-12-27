// SPDX-License-Identifier: Apache-2.0
//! Why a store did not do what it was asked.

/// Why a store did not do what it was asked, from a closed set: each case says what its caller does next. A unit that met one before [`Store::finish`](crate::Store::finish) wrote nothing; a connection lost during it leaves it unknown whether the unit was kept.
///
/// A failure that the database itself reports is read into the case that it is: a lock or a connection not given in time is [`Failure::Busy`], a connection that went is [`Failure::Lost`], a card of an id that another unit kept first is [`Failure::Raced`], and every other failure that the database reports is [`Failure::Corrupt`], with its code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// A lock or a connection was not given in time. The caller may run the command again, in a new unit, where it may pass.
    Busy,
    /// The connection was lost, and with it the unit. Lost before [`Store::finish`](crate::Store::finish), the unit wrote nothing, and the caller may run the command again; lost during it, whether the unit was kept is unknown, so the caller does not run the command again by itself, and says that it does not know whether the command was kept.
    Lost,
    /// Another unit kept a card of the same id first, on another board. Two units cannot race for anything else, since a card is created under its board's lock, and a policy is kept under the policy's, where a second unit waits and then reads what the first kept. It shows at the call that writes the new thing, never at [`Store::finish`](crate::Store::finish). The caller runs the command once more, and then finds what the other unit kept.
    Raced,
    /// The caller broke the port's order, or gave a line that has no canonical text, as the sentence says: a lock out of order, as the policy's after any other; the policy's, a key's, a board's or a card's lock after the time was read; a policy, or anything of an object, kept without the policy's lock, after a lock that comes after it, or after the time was read; a line on a card that the unit did not name by [`Store::lock`](crate::Store::lock), or on one that the store does not hold; or an arrival taken that the inbox does not hold or that a unit has taken. The caller refuses with `bug`.
    Misused(&'static str),
    /// What the store holds, or would write, breaks a bound of its shape, as the sentence says: a number past its bound, a line that does not read, or a part of the store's shape that is missing; or the system gave no random bytes for a line's salt; or the database failed in a way that no other case names, and the sentence says its code. The caller refuses with `bug`.
    Corrupt(String),
}
