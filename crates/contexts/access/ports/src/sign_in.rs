// SPDX-License-Identifier: Apache-2.0
//! The part of the store's port that signing in needs: the unit's time, whether the organisation is there, whom an identity and an address are, one member by their actor, and where the binding of a member stands, read and kept under the tokens' lock; a request to sign in, kept, and taken once by its return; and a browser's sign-in, kept, found outside any unit, and ended.

use std::future::Future;

use access_domain::Email;
use access_domain::sign_in::{Binding, Digest, Identity, Member, Request, SignIn, Use};
use wire::Time;
use wire::board::ActorId;

use crate::{Failure, Store};

/// A request (to sign in) as a return takes it: the request as it was kept, and whether a return used it before.
pub type Taken = (Request, Use);

/// What signing in needs of access's store: of each member who was invited or is bound, it keeps where their binding (of a member) stands, their invitation or the identity that they are bound to, and never both; of whom it keeps neither, it reads that they were not invited. It binds an identity to one member of the organisation at most. It keeps each request (to sign in), and each browser's sign-in, and is handed the state and the secret of the first, and the secret of the second, by their digests alone.
///
/// The members are read, and a binding kept, only in a unit that has locked the organisation's tokens, so that of two units that sign one member in at once the second reads what the first kept; and a browser's sign-in is kept, and every one of a member's ended, only in such a unit too. Each call but [`SignIns::sign_in`] takes a unit, and gives it back, as [`Store`]'s do: one that is not bound to the store's organisation is [`Failure::Misused`] of [`NOT_ITS_ORGANISATIONS`](crate::NOT_ITS_ORGANISATIONS), before it is asked what it has locked.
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

    /// Returns whether the store's organisation is there: the database keeps it, and it was not removed. It does not say which of the two fails, as no answer does.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another; [`Failure::Corrupt`], [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn organisation_is_there(
        &self,
        unit: Self::Unit,
    ) -> impl Future<Output = Result<(Self::Unit, bool), Failure>> + Send;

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

    /// Keeps `request`, as it was asked, and returns whether it did: for an organisation that the store does not keep, and for one that was removed, it keeps none, and says no more of which of the two it is.
    ///
    /// It takes away, in the same unit, the requests of the organisation that have ended by the unit's time, [`Request::LASTS`] seconds after each was asked, whether or not a return used it, a hundred of them at the most, and none that another unit holds, which it does not wait for: so what is kept of whoever asked and never came back goes as others ask, and nobody waits for all that a crowd left.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another, or `request` is to sign in to another than the store's; [`Failure::Corrupt`] where the store keeps a request of its state already; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_request(
        &self,
        unit: Self::Unit,
        request: &Request,
    ) -> impl Future<Output = Result<(Self::Unit, bool), Failure>> + Send;

    /// Takes the request whose state has the digest `state`, by a return that brings a secret of the digest `secret`, or none, and returns the request as it was kept, with whether a return used it before; none where the store keeps no request of that state. A return that brings the request's own secret uses it, in the one statement that reads it: of two that come at once, the second waits until the first's unit ends, and then finds it used.
    ///
    /// A return that brings no secret, or another's, uses nothing. What is said of the use is then of no account, since the domain refuses such a return for its browser before it asks of the use. A request that has ended is returned as any other is, while the store keeps it: whether it has is the domain's to judge.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another; [`Failure::Corrupt`] where the request's row does not read; [`Failure::Busy`] where another return holds the request for too long, or as anywhere; [`Failure::Lost`] as anywhere.
    fn take_request(
        &self,
        unit: Self::Unit,
        state: Digest,
        secret: Option<Digest>,
    ) -> impl Future<Output = Result<(Self::Unit, Option<Taken>), Failure>> + Send;

    /// Keeps `sign_in`, made and last used at the unit's time.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another, or has not locked the tokens by [`Store::lock_tokens`]; [`Failure::Corrupt`] where its member is no member of the organisation, or the store keeps a sign-in of its secret already; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_sign_in(
        &self,
        unit: Self::Unit,
        sign_in: &SignIn,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Returns the member whose is the browser's sign-in whose secret has the digest `secret`, outside any unit, in the store's organisation, by the database's clock; none where the store keeps no such sign-in, where [`SignIn::LASTS_UNUSED`] seconds have passed since the last use that is kept of it or [`SignIn::LASTS`] since it was made, and where the organisation was removed, and nothing says which. It reads only what a unit kept.
    ///
    /// To find a sign-in is to use it: the use is kept, by the same clock, once [`SignIn::RENEWED_AFTER`] seconds have passed since the last one that is; none is kept of a sign-in that has ended, so that no read brings one back.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`], [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn sign_in(
        &self,
        secret: Digest,
    ) -> impl Future<Output = Result<Option<ActorId>, Failure>> + Send;

    /// Ends the browser's sign-in whose secret has the digest `secret`, and no other. Where the store keeps none, there is nothing to end, and that is no failure.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another; [`Failure::Corrupt`], [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn end_sign_in(
        &self,
        unit: Self::Unit,
        secret: Digest,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Ends every browser's sign-in of `member`, and nobody else's.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another, or has not locked the tokens by [`Store::lock_tokens`], without which it would not see the sign-in that a unit beside it keeps; [`Failure::Corrupt`], [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn end_sign_ins(
        &self,
        unit: Self::Unit,
        member: ActorId,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;
}
