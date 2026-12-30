// SPDX-License-Identifier: Apache-2.0
//! The part of the store's port that signing in needs: the unit's time, whom an identity and an address are, one member by their actor, and where the binding of a member stands, read and kept under the tokens' lock.

use std::future::Future;

use access_domain::Email;
use access_domain::sign_in::{Binding, Identity, Member};
use wire::Time;
use wire::board::ActorId;

use crate::{Failure, Store};

/// What signing in needs of access's store: of each member who was invited or is bound, it keeps where their binding (of a member) stands, their invitation or the identity that they are bound to, and never both; of whom it keeps neither, it reads that they were not invited. It binds an identity to one member of the organisation at most.
///
/// The members are read, and a binding kept, only in a unit that has locked the organisation's tokens, so that of two units that sign one member in at once the second reads what the first kept. Each call takes a unit, and gives it back, as [`Store`]'s do: one that is not bound to the store's organisation is [`Failure::Misused`] of [`NOT_ITS_ORGANISATIONS`](crate::NOT_ITS_ORGANISATIONS), before it is asked what it has locked.
pub trait SignIns: Store {
    /// Returns the unit's one time, by which a judgement of who signs in tells whether an invitation has ended, and by which one is made. A unit reads the clock once, so its caller locks first and asks then: the time is then no earlier than the end of the unit that held the lock before.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another; [`Failure::Corrupt`] where the clock reads past what a time holds; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn now(
        &self,
        unit: Self::Unit,
    ) -> impl Future<Output = Result<(Self::Unit, Time), Failure>> + Send;

    /// Returns the members among whom whoever signs in is looked for: the one who is bound to `identity`, and the one whose address is `address`, where one is given, each once, in the order of their ids; so two at the most. There is none where the organisation was removed.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another, or has not locked the tokens by [`Store::lock_tokens`]; [`Failure::Corrupt`] where a row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn signing_in(
        &self,
        unit: Self::Unit,
        identity: &Identity,
        address: Option<&Email>,
    ) -> impl Future<Output = Result<(Self::Unit, Vec<Member>), Failure>> + Send;

    /// Returns the member who is the actor `member`; none where that actor is no member, or the organisation was removed.
    ///
    /// # Errors
    ///
    /// As [`SignIns::signing_in`]'s.
    fn of_member(
        &self,
        unit: Self::Unit,
        member: ActorId,
    ) -> impl Future<Output = Result<(Self::Unit, Option<Member>), Failure>> + Send;

    /// Keeps `binding` as where that of `member` stands from the unit's time on, in place of whatever was kept of them before: so an invitation ends the one before it, or a binding, and a binding ends the invitation that it was made by.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another, or has not locked the tokens by [`Store::lock_tokens`], or `binding` is [`Binding::Uninvited`], since what is kept of a member is replaced and never taken away; [`Failure::Corrupt`] where `member` is no member, or no person, or another member is bound to the identity; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_binding(
        &self,
        unit: Self::Unit,
        member: ActorId,
        binding: &Binding,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;
}
