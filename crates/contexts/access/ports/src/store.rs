// SPDX-License-Identifier: Apache-2.0
//! The store's port, of one organisation: its actors, its tokens and its grants, written in a unit of the board's store, where the grants are read too, and a token read by its hash, actors by their addresses, and every member's live grants, outside one; the organisation and its members, made in a unit bound to none; and what the store is given to make an organisation.

use std::collections::BTreeMap;
use std::future::Future;

use access_domain::{Bearer, Email, Hash, TokenEnding};
use wire::access::{GrantGiven, GrantId, Kind, OrganisationId, TokenId};
use wire::board::ActorId;
use wire::policy;

use crate::Failure;

/// The sentence of the [`Failure::Misused`] that every store gives for a unit that is not bound to its organisation, bound to another or to none, whatever the call: so that a caller, and the suite, tell it from a call out of order.
pub const NOT_ITS_ORGANISATIONS: &str = "A unit came that is not bound to the store's organisation: a unit writes and reads the actors, the tokens and the grants of its own organisation alone.";

/// Access's store, of one organisation: what keeps the organisation, by its id, and its members; its actors, each person by their address, and the platform, each agent and each automation, which [`Automations`](crate::Automations) keeps, by none; and its tokens of ours, each by its hash, and never by its text, and by an id that the store draws for it, with its bearer, an actor or a pool, when it was made and when it ends, which [`Tokens`](crate::Tokens) moves to end one before its time; and its grants, each by its id, with who gave it and when, and, once it is revoked, who revoked it and when. It keeps and reads no other organisation's actor, token or grant.
///
/// What a caller writes, it writes in a unit of the board's store, bound to the store's organisation, which this store names as its own [`Store::Unit`], so that what it keeps is kept or lost with the board's lines, and the board's store begins and finishes it; but the organisation itself, which is made in a unit that its caller begins bound to no organisation, and finishes by [`Store::finish`], and what must stand whatever comes after it, whose unit is finished by it too. The tokens' lock, which [`Store::lock_tokens`] takes, and [`Store::live`] before it asks, is the organisation's, comes after the board's cards and before the unit's time, and a token is kept only under it. The grants' lock, which [`Store::lock_grants`] takes, is the organisation's too, comes before the tokens' lock, and a grant is kept, and revoked, only under it. A grant is kept once and revoked once, and neither is ever changed or taken back.
///
/// Each call of a unit takes it and gives it back only where it succeeds, so that a unit that met a failure is dropped and never finished. A call of a unit that is not bound to the store's organisation, bound to another or to none, [`Store::finish`] among them, but [`Store::organisation`]'s, is [`Failure::Misused`] of [`NOT_ITS_ORGANISATIONS`], before anything else is asked of the unit, and writes nothing.
///
/// [`Store::token`], [`Store::actors`] and [`Store::live_grants`], which need no unit, each take a connection of their own, in the store's organisation.
pub trait Store: Send + Sync {
    /// A unit of the store: the board's store's own, or one that its caller began bound to no organisation, in which the organisation is made. Dropped before it is finished, it writes nothing.
    type Unit: Send;

    /// Returns whether the store is `organisation`'s, the one organisation whose actors and tokens it keeps and reads. It asks nothing of the database.
    fn is_of(&self, organisation: &OrganisationId) -> bool;

    /// Keeps all that `unit` wrote: one in which the organisation was made, and which [`Store::organisation`] bound to it; or one whose writing must stand before its caller goes on, as the return of a request to sign in stands before it is judged.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another, and nothing is kept; [`Failure::Lost`] where the connection went, which leaves it unknown whether the unit was kept where it went as the unit was kept; [`Failure::Corrupt`] where a statement of the unit failed before; [`Failure::Busy`] as anywhere.
    fn finish(&self, unit: Self::Unit) -> impl Future<Output = Result<(), Failure>> + Send;

    /// Makes the store's own organisation, by the id that the store was built for, where it keeps none of that id, at the unit's time, and binds `unit` to it, so that every later call of the unit is in that organisation: a store makes its own organisation alone, keeps each id once, and never gives again the id of one that was removed. Where it keeps one of the id already, it writes nothing, and says whether it was removed. A second unit that makes the id while the first has made it and not ended waits until the first ends, then finds what it kept.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to an organisation already: a unit makes one organisation; [`Failure::Corrupt`] where the clock reads past what a time holds, or a row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn organisation(
        &self,
        unit: Self::Unit,
    ) -> impl Future<Output = Result<(Self::Unit, Organisation), Failure>> + Send;

    /// Keeps `actor` as a member of the organisation that `unit` is bound to, where it is none already.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another; [`Failure::Corrupt`] where the store keeps no such actor; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn member(
        &self,
        unit: Self::Unit,
        actor: ActorId,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Locks the organisation's tokens until the unit ends, and then reads the unit's time, so that tokens are kept by one unit after another, each at a time that it read once the unit before it had ended: a second unit of the organisation that asks while the first holds the lock waits until the first ends, and a unit of another organisation waits for none of its. A unit that holds the lock already, by this call or by [`Store::live`], waits for nothing. A read of a token alone takes no lock.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another, or has taken a lock that comes after the tokens'; [`Failure::Busy`] where the lock was not given in time; [`Failure::Corrupt`] where the clock reads past what a time holds; [`Failure::Lost`] as anywhere.
    fn lock_tokens(
        &self,
        unit: Self::Unit,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Locks the organisation's tokens, as [`Store::lock_tokens`] does, and answers whether any actor whose address is among `owners` holds a token that has not ended by the unit's time, read after the lock: one whose end comes after that time. A second unit of the organisation that asks while the first holds the lock waits until the first ends, then reads what it kept, so that two units that each find none and keep one never both keep it; a unit of another organisation waits for none of its.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another; [`Failure::Busy`] where the lock was not given in time; [`Failure::Corrupt`] where the clock reads past what a time holds; [`Failure::Lost`] as anywhere.
    fn live(
        &self,
        unit: Self::Unit,
        owners: &[Email],
    ) -> impl Future<Output = Result<(Self::Unit, bool), Failure>> + Send;

    /// Returns the actor of `address`, keeping `id` for it where the store keeps none: an address is one actor in its organisation, and keeps the first id that was given for it.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another; [`Failure::Corrupt`] where another address holds `id`, or a row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn actor(
        &self,
        unit: Self::Unit,
        address: &Email,
        id: ActorId,
    ) -> impl Future<Output = Result<(Self::Unit, ActorId), Failure>> + Send;

    /// Returns the platform's actor, the organisation's own, keeping `id` for it where the store keeps none: each organisation has one, which keeps the first id that was given for it, and which no address names, so that [`Store::actor`] never answers it.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another; [`Failure::Corrupt`] where a person holds `id`, or a row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn platform(
        &self,
        unit: Self::Unit,
        id: ActorId,
    ) -> impl Future<Output = Result<(Self::Unit, ActorId), Failure>> + Send;

    /// Returns the actor of the agents whose sessions are of the kind `kind`, the organisation's own, keeping `id` for it where the store keeps none: each organisation has one for each kind, which keeps the first id that was given for it, and which no address names, as none names the platform.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another; [`Failure::Corrupt`] where another actor holds `id`, or a row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn agent(
        &self,
        unit: Self::Unit,
        kind: Kind,
        id: ActorId,
    ) -> impl Future<Output = Result<(Self::Unit, ActorId), Failure>> + Send;

    /// Keeps a token by its `hash` alone, for `bearer`: made at the unit's time, and ending as long after it as its bearer's type of token lasts; and returns the id that the store draws for it at random, by which [`Tokens`](crate::Tokens) finds it. An actor is of the kind that the type is for, a person for a laptop's token and an automation for an automation's, so that the platform's actor and an agent's hold none. A pool is taken by its id alone, since access keeps no pool: whoever keeps a pool's token answers for there being that pool.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another, or has not locked the tokens by [`Store::lock_tokens`]; [`Failure::Corrupt`] where the store keeps the token already, or `bearer` is an actor that the store does not keep, or one of another kind than its type of token is for; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_token(
        &self,
        unit: Self::Unit,
        hash: &Hash,
        bearer: &Bearer,
    ) -> impl Future<Output = Result<(Self::Unit, TokenId), Failure>> + Send;

    /// Locks the organisation's grants until the unit ends, so that whoever gives or revokes one reads the grants that it decides by, and writes, before any other does: a second unit of the organisation that asks while the first holds the lock waits until the first ends, and a unit of another organisation waits for none of its. A read of the grants alone takes no lock.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another, or has taken a lock that comes after the grants'; [`Failure::Busy`] where the lock was not given in time; [`Failure::Corrupt`] or [`Failure::Lost`] as anywhere.
    fn lock_grants(
        &self,
        unit: Self::Unit,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Returns the grants of `member` that are not revoked, each as its line gave it, the first given first, and of those given at one time, by their ids. An actor who is no member has none.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another; [`Failure::Corrupt`] where a row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn grants(
        &self,
        unit: Self::Unit,
        member: ActorId,
    ) -> impl Future<Output = Result<(Self::Unit, Vec<GrantGiven>), Failure>> + Send;

    /// Returns what the store keeps of the grant `id`, and whether it is revoked.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another; [`Failure::Corrupt`] where its row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn grant(
        &self,
        unit: Self::Unit,
        id: GrantId,
    ) -> impl Future<Output = Result<(Self::Unit, FoundGrant), Failure>> + Send;

    /// Keeps the grant that `given` says, given by the actor `by` at the unit's time. It keeps no grant whose place, or whom it is to, this program does not know: it writes only what it reads back.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another, or has not locked the grants by [`Store::lock_grants`]; [`Failure::Corrupt`] where the store keeps a grant of its id already, whom it is to is no member, the store keeps no actor `by`, or the program does not know whom it is to or its place; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_grant(
        &self,
        unit: Self::Unit,
        given: &GrantGiven,
        by: ActorId,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Revokes the grant `id`, by the actor `by` at the unit's time: it is kept, and gives nothing from then on.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another, or has not locked the grants by [`Store::lock_grants`]; [`Failure::Corrupt`] where the store keeps no grant of the id, it is revoked already, or the store keeps no actor `by`; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn revoke_grant(
        &self,
        unit: Self::Unit,
        id: GrantId,
        by: ActorId,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Returns what the store keeps of the token of `hash`, outside any unit, in the store's organisation, and whether it has ended by the database's clock, read in the statement that reads the token: the caller compares no time. It reads only what a unit kept, and a token of another organisation is not kept. Nor is any token of an organisation that was removed, live or ended, so that whoever asks cannot tell it from one that no unit kept.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where its row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn token(&self, hash: &Hash) -> impl Future<Output = Result<Found, Failure>> + Send;

    /// Returns the actor of each of `addresses` that the store keeps one of, by its address, outside any unit, in the store's organisation; an address that has none there is left out. It reads only what a unit kept.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where a row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn actors(
        &self,
        addresses: &[Email],
    ) -> impl Future<Output = Result<BTreeMap<Email, ActorId>, Failure>> + Send;

    /// Returns every member's grants that are not revoked, outside any unit, in the store's organisation, each as its line gave it, in the order of [`Store::grants`]. It reads only what a unit kept.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where a row does not read, whichever member's it is; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn live_grants(&self) -> impl Future<Output = Result<Vec<GrantGiven>, Failure>> + Send;
}

/// What a check (of a permission) needs of access's store: a member's grants, read in a `Unit` of the board's store. Every [`Store`] is one, and whoever only checks names this alone.
pub trait Grants<Unit>: Send + Sync {
    /// Returns whether the grants are `organisation`'s, as [`Store::is_of`] says.
    fn is_of(&self, organisation: &OrganisationId) -> bool;

    /// Returns the grants of `member` that are not revoked, as [`Store::grants`] says, and fails as it does.
    fn grants(
        &self,
        unit: Unit,
        member: ActorId,
    ) -> impl Future<Output = Result<(Unit, Vec<GrantGiven>), Failure>> + Send;
}

impl<S: Store> Grants<S::Unit> for S {
    fn is_of(&self, organisation: &OrganisationId) -> bool {
        Store::is_of(self, organisation)
    }

    fn grants(
        &self,
        unit: S::Unit,
        member: ActorId,
    ) -> impl Future<Output = Result<(S::Unit, Vec<GrantGiven>), Failure>> + Send {
        Store::grants(self, unit, member)
    }
}

/// What a store keeps of a token, as [`Store::token`] reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// No token of the hash is kept, or the organisation was removed: its caller is not signed in.
    NotKept,
    /// The token is kept, and has ended so.
    Ended(TokenEnding),
    /// The token is kept, and has not ended: it is this bearer's.
    Live(Bearer),
}

/// What a store keeps of a grant, as [`Store::grant`] reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FoundGrant {
    /// No grant of the id is kept.
    NotKept,
    /// The grant is kept, as its line gave it, and is not revoked.
    Live(GrantGiven),
    /// The grant is kept, as its line gave it, and is revoked: it gives nothing.
    Revoked(GrantGiven),
}

/// What the store keeps of an organisation that a unit asked it to make, as [`Store::organisation`] answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Organisation {
    /// It kept none of the id, and the unit has made it, and is bound to it.
    New,
    /// It keeps one of the id already, which was not removed: the unit wrote nothing.
    Kept,
    /// It keeps one of the id already, which was removed: its id is never given again, and the unit wrote nothing.
    Removed,
}

/// What an organisation is made from, beside its id, which is its store's: the address of the person named first in it, as access keeps an address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewOrganisation {
    /// The address of the person named first in it.
    pub first: Email,
}

impl NewOrganisation {
    /// Returns an organisation with the person at `first`, as the policy writes an address, named first in it.
    #[must_use]
    pub fn new(first: &policy::Email) -> Self {
        Self {
            first: Email::read(first),
        }
    }
}
