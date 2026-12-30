// SPDX-License-Identifier: Apache-2.0
//! Why a store did not do what it was asked.

/// Why a store did not do what it was asked, from a closed set: each case says what its caller does next. A unit that met one writes nothing of access's, whatever the board's store makes of the unit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// A lock or a connection was not given in time. The caller may try again, in a new unit, where it may pass.
    Busy,
    /// The connection was lost, and with it the unit.
    Lost,
    /// The caller broke the port's order, as the sentence says: a token, a member's binding or a browser's sign-in kept, the members read, or every sign-in of a member ended, in a unit that has not locked the tokens by [`Store::lock_tokens`](crate::Store::lock_tokens), a grant kept or revoked in one that has not locked the grants by [`Store::lock_grants`](crate::Store::lock_grants), a request to sign in to another organisation than the store's, or a unit that is not bound to the store's organisation, by the sentence [`NOT_ITS_ORGANISATIONS`](crate::NOT_ITS_ORGANISATIONS). The caller refuses with `bug`.
    Misused(&'static str),
    /// What the store holds, or would write, breaks a bound of its shape, as the sentence says: a row that does not read, an id that another address holds, a token, a grant, a request to sign in or a browser's sign-in kept twice, an identity that another member is bound to, or a grant, a binding or a browser's sign-in of an actor who is no member; or the database failed in a way that no other case names, and the sentence says its code. The caller refuses with `bug`.
    Corrupt(String),
}
