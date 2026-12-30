// SPDX-License-Identifier: Apache-2.0
//! Why the flow's store did not do what it was asked.

/// Why the flow's store did not do what it was asked, from a closed set: each case says what its caller does next. A unit that met one wrote nothing, unless the unit is finished after it, which a caller never does: it drops the unit. A connection lost while a unit finishes leaves it unknown whether the unit was kept, and a call that finishes a unit of its own, as each of [`Cell`](crate::Cell)'s does, may meet that.
///
/// A failure that the database itself reports is read into the case that it is: a lock or a connection not given in time is [`Failure::Busy`], a connection that went, or a new one whose login the database refuses, or to a database that is no longer there, is [`Failure::Lost`], and every other failure that the database reports is [`Failure::Corrupt`], with its code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// A lock or a connection was not given in time. The caller may try again, in a new unit, where it may pass.
    Busy,
    /// The connection was lost, and with it the unit, which wrote nothing where it was lost before the unit finished; lost while a call finished a unit of its own, it leaves it unknown whether that unit was kept, and [`Cell::claim`](crate::Cell::claim), [`Cell::renew`](crate::Cell::renew) and [`Cell::give_back`](crate::Cell::give_back) say what may then stand. The caller may try again, in a new unit.
    Lost,
    /// The lease is another engine's: one claimed a lease after this engine's ran out. The caller drops the unit, which wrote nothing, and acts no more until it claims a lease again.
    Superseded,
    /// The caller broke the port's order, as the sentence says: a call that needs the fence in a unit that was not fenced, a lock out of order, or the engine's place moved back. The caller refuses with `bug`.
    Misused(&'static str),
    /// What the store holds breaks a bound of its shape, as the sentence says: a number or a time past its bound, or a part of the store's shape that is missing; or the database failed in a way that no other case names, and the sentence says its code. The caller refuses with `bug`.
    Corrupt(String),
}
