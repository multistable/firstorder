// SPDX-License-Identifier: Apache-2.0
//! A token's bearer: the actor and the type of a live token of ours, read outside any unit, in the organisation that its text names.

use access_domain::{Token, TokenType};
use access_ports::{Failure, Found, Store};
use wire::board::ActorId;

/// The bearer of a live token of ours: its actor, and its type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bearer {
    /// Whose token it is.
    pub actor: ActorId,
    /// Its type.
    pub r#type: TokenType,
}

/// Why a request has no bearer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoBearer {
    /// It shows no token, one that does not read as a token of ours, its checksum among it, one of another organisation than the store's, or one that the store does not keep.
    Unknown,
    /// Its token has ended, by the database's clock.
    Ended,
}

/// Returns the bearer of `shown`, the text of a token, read outside any unit by its hash alone: the actor and the type of a live token, or why it signs nobody in. A text that is no token of ours, its checksum among it, and a token whose text names another organisation than the store's, are refused before the store is asked anything, so that the token is looked up in the organisation that its text names alone. It writes nothing, and reads only the token.
///
/// # Errors
///
/// The store's failure, as `Store::token` says.
pub async fn bearer<S: Store>(
    store: &S,
    shown: Option<&str>,
) -> Result<Result<Bearer, NoBearer>, Failure> {
    let Some(token) = shown.and_then(|text| Token::read(text).ok()) else {
        return Ok(Err(NoBearer::Unknown));
    };
    if !store.is_of(token.organisation()) {
        return Ok(Err(NoBearer::Unknown));
    }
    Ok(match store.token(&token.hash()).await? {
        Found::NotKept => Err(NoBearer::Unknown),
        Found::Ended => Err(NoBearer::Ended),
        Found::Live { actor, r#type } => Ok(Bearer { actor, r#type }),
    })
}
