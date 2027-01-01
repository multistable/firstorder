// SPDX-License-Identifier: Apache-2.0
//! The part of the store's port that tells a caller who they are: what the store keeps beside whose a credential is, a person's own address and when the credential ends.

use std::future::Future;

use access_domain::Hash;
use access_domain::sign_in::Digest;
use wire::Time;
use wire::policy::Email;

use crate::{Failure, SignIns};

/// What a caller who asks who they are needs of access's store, beside the actor whose their credential is, which [`Store::token`](crate::Store::token) and [`SignIns::sign_in`] answer. Neither call says whose the credential is, nor whether it is live: its caller asks that first, and asks this of a credential that was found.
///
/// Each reads only what a unit kept, outside any unit, in the store's organisation, and changes nothing.
pub trait Callers: SignIns {
    /// Returns what the store keeps of the token of `hash`, live or ended; none where it keeps no such token, or keeps it for a pool, which is no caller who asks.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where its row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn of_token(
        &self,
        hash: &Hash,
    ) -> impl Future<Output = Result<Option<CallerFacts>, Failure>> + Send;

    /// Returns what the store keeps of the browser's sign-in whose secret has the digest `secret`, live or ended; none where it keeps no such sign-in, as once it was signed out of. It is no use of the sign-in, so its end is the one that the use before it left.
    ///
    /// # Errors
    ///
    /// As [`Callers::of_token`]'s.
    fn of_sign_in(
        &self,
        secret: Digest,
    ) -> impl Future<Output = Result<Option<CallerFacts>, Failure>> + Send;
}

/// What a store keeps of a caller beside whose their credential is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallerFacts {
    /// The address of the actor whose the credential is, as the store keeps it, in the type by which it is published; none for an automation, which has none.
    pub address: Option<Email>,
    /// When the credential ends: a token's one end; and a sign-in's, [`SignIn::LASTS_UNUSED`](access_domain::sign_in::SignIn::LASTS_UNUSED) seconds after the last use that is kept of it, or [`SignIn::LASTS`](access_domain::sign_in::SignIn::LASTS) after it was made, whichever comes first.
    pub ends: Time,
}
