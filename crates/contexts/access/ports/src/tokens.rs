// SPDX-License-Identifier: Apache-2.0
//! The part of the store's port that ends a token before its time: a token found by its id, and its end.

use std::future::Future;

use access_domain::Bearer;
use wire::Time;
use wire::access::TokenId;

use crate::{Failure, Store};

/// What the ending of a token needs of access's store, beside what every use case does: it finds a token of the organisation by its id, and ends it. It hands over neither its text nor its hash.
///
/// Each call takes a unit, and gives it back, as [`Store`]'s do: one that is not bound to the store's organisation is [`Failure::Misused`] of [`NOT_ITS_ORGANISATIONS`](crate::NOT_ITS_ORGANISATIONS), before it is asked what it has locked. Each asks under the organisation's tokens' lock, so that of two units that end one token at once the second finds the end that the first wrote.
pub trait Tokens: Store {
    /// Returns the token of the organisation whose id is `id`, live or ended, and none where it keeps no such token.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another, or has not locked the tokens by [`Store::lock_tokens`]; [`Failure::Corrupt`] where its row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn kept_token(
        &self,
        unit: Self::Unit,
        id: TokenId,
    ) -> impl Future<Output = Result<(Self::Unit, Option<KeptToken>), Failure>> + Send;

    /// Ends the live token of the organisation whose id is `id` at the unit's time, and returns it as it then stands: from when the unit is kept, it is read as ended, and nothing else of it has changed.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] as [`Tokens::kept_token`]'s; [`Failure::Corrupt`] where the organisation keeps no token of the id that is live by the unit's time, or its row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn end_token(
        &self,
        unit: Self::Unit,
        id: TokenId,
    ) -> impl Future<Output = Result<(Self::Unit, KeptToken), Failure>> + Send;
}

/// What a store tells of a token to whoever does not hold it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptToken {
    /// Its id.
    pub id: TokenId,
    /// Whose it is, which says its type.
    pub bearer: Bearer,
    /// When it was made.
    pub made: Time,
    /// When it ends, or ended: as long after it was made as its type lasts, or sooner where it was ended before its time.
    pub ends: Time,
    /// Whether it has not ended, by the time of the unit that read it.
    pub live: bool,
}
