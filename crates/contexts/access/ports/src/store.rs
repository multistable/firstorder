// SPDX-License-Identifier: Apache-2.0
//! The store's port, of one organisation: its actors and its tokens, written in a unit of the board's store, and a token read by its hash, and actors by their addresses, outside one; the organisation and its members, made in a unit bound to none; and what the store is given to make an organisation.

use std::collections::BTreeMap;
use std::future::Future;

use access_domain::{Email, Hash, TokenType};
use wire::access::OrganisationId;
use wire::board::ActorId;
use wire::policy;

use crate::Failure;

/// Access's store, of one organisation: what keeps the organisation, by its id, and its members; its actors, each person by their address and the platform by none; and its tokens of ours, each by its hash alone, with its actor, its type, when it was made and when it ends. It keeps and reads no other organisation's actor or token.
///
/// What a caller writes, it writes in a unit of the board's store, bound to the store's organisation, which this store names as its own [`Store::Unit`], so that what it keeps is kept or lost with the board's lines, and the board's store begins and finishes it; but the organisation itself, which is made in a unit that its caller begins bound to no organisation, and finishes by [`Store::finish`]. The tokens' lock, which [`Store::live`] takes, is the organisation's, comes after the board's cards and before the unit's time, and a token is kept only under it.
///
/// Each call of a unit takes it and gives it back only where it succeeds, so that a unit that met a failure is dropped and never finished. A call of a unit that is not bound to the store's organisation, [`Store::finish`] among them, but [`Store::organisation`]'s, is [`Failure::Misused`].
///
/// [`Store::token`] and [`Store::actors`], which need no unit, each take a connection of their own, in the store's organisation.
pub trait Store: Send + Sync {
    /// A unit of the store: the board's store's own, or one that its caller began bound to no organisation, in which the organisation is made. Dropped before it is finished, it writes nothing.
    type Unit: Send;

    /// Returns whether the store is `organisation`'s, the one organisation whose actors and tokens it keeps and reads. It asks nothing of the database.
    fn is_of(&self, organisation: &OrganisationId) -> bool;

    /// Keeps all that `unit` wrote, in which the organisation was made, and which [`Store::organisation`] bound to it.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another, and nothing is kept; [`Failure::Lost`] where the connection went, which leaves it unknown whether the unit was kept where it went as the unit was kept; [`Failure::Corrupt`] where a statement of the unit failed before; [`Failure::Busy`] as anywhere.
    fn finish(&self, unit: Self::Unit) -> impl Future<Output = Result<(), Failure>> + Send;

    /// Makes the organisation `id` where the store keeps none of that id, at the unit's time, and binds `unit` to it, so that every later call of the unit is in that organisation: a store keeps each id once, and never gives again the id of one that was removed. Where it keeps one of `id` already, it writes nothing, and says whether it was removed. A second unit that makes `id` while the first has made it and not ended waits until the first ends, then finds what it kept.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to an organisation already: a unit makes one organisation; or where `id` is not the store's organisation's: a store makes its own alone; [`Failure::Corrupt`] where the clock reads past what a time holds, or a row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn organisation(
        &self,
        unit: Self::Unit,
        id: &OrganisationId,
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

    /// Locks the organisation's tokens, and answers whether any actor whose address is among `owners` holds a token that has not ended by the unit's time, read after the lock: one whose end comes after that time. A second unit of the organisation that asks while the first holds the lock waits until the first ends, then reads what it kept, so that two units that each find none and keep one never both keep it; a unit of another organisation waits for none of its.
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

    /// Keeps a token by its `hash` alone, of `actor` and of `type`: made at the unit's time, and ending as long after it as its type lasts. `actor` is a person's: the platform's actor holds no token.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another, or has not locked the tokens by [`Store::live`]; [`Failure::Corrupt`] where the store keeps the token already, keeps no such actor, or `actor` is the platform's; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_token(
        &self,
        unit: Self::Unit,
        hash: &Hash,
        actor: ActorId,
        r#type: TokenType,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Returns what the store keeps of the token of `hash`, outside any unit, in the store's organisation, and whether it has ended by the database's clock, read in the statement that reads the token: the caller compares no time. It reads only what a unit kept, and a token of another organisation is not kept.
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
}

/// What a store keeps of a token, as [`Store::token`] reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    /// No token of the hash is kept: its caller is not signed in.
    NotKept,
    /// The token is kept, and has ended.
    Ended,
    /// The token is kept, and has not ended.
    Live {
        /// Whose token it is.
        actor: ActorId,
        /// Its type.
        r#type: TokenType,
    },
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

/// What an organisation is made from: its id, and the address of the person named first in it, as access keeps an address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewOrganisation {
    /// The organisation's id.
    pub id: OrganisationId,
    /// The address of the person named first in it.
    pub first: Email,
}

impl NewOrganisation {
    /// Returns the organisation `id`, with the person at `first`, as the policy writes an address, named first in it.
    #[must_use]
    pub fn new(id: OrganisationId, first: &policy::Email) -> Self {
        Self {
            id,
            first: Email::read(first),
        }
    }
}
