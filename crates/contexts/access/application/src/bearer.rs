// SPDX-License-Identifier: Apache-2.0
//! A token's bearer: the token that a request shows, held to the type that its endpoint takes and to the organisation that its address names; then the actor or the pool of a live token of ours, read outside any unit, in the organisation that its text names; and the refusal of a request that has none, which every context's endpoints answer.

use access_domain::{Bearer, Token, TokenType};
use access_ports::{Failure, Found, Store};
use wire::{Code, Refusal};

/// Why a request has no bearer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoBearer {
    /// It shows no token, one that does not read as a token of ours, its checksum among it, one of another type than its endpoint takes, or one that the store does not keep.
    Unknown,
    /// Its token is one of ours, whose text names another organisation than the one asked: [`no_organisation`] is its refusal.
    Elsewhere,
    /// Its token has ended, by the database's clock.
    Ended,
}

impl NoBearer {
    /// Returns the refusal of such a request, the one that every context's endpoints answer.
    #[must_use]
    pub fn refusal(self) -> Refusal {
        match self {
            Self::Unknown => Refusal::new(
                Code::NotSignedIn,
                "The request shows no token of ours that this endpoint takes and the program keeps.",
            ),
            Self::Elsewhere => no_organisation(),
            Self::Ended => Refusal::new(Code::TokenEnded, "The request's token has ended."),
        }
    }
}

/// Returns the token of ours that a request shows as `shown`, where it is of `type`, the one that the request's endpoint takes, and the organisation that its text names is `org`, the text that the request's address gives for its organisation; or why it signs nobody in. A request that shows no token of ours, or one of another type, is `Unknown` whatever `org` is. A token of ours is `Elsewhere` where `org` is not its organisation's id, whether it is another's, nobody's or no id at all, so that `org` is never judged by itself and no answer says which it was. It asks no store.
///
/// # Errors
///
/// [`NoBearer::Unknown`] and [`NoBearer::Elsewhere`], as above.
pub fn token_at(org: &str, shown: Option<&str>, r#type: TokenType) -> Result<Token, NoBearer> {
    let token = shown
        .and_then(|text| Token::read(text).ok())
        .filter(|token| token.r#type() == r#type)
        .ok_or(NoBearer::Unknown)?;
    if token.organisation().as_str() == org {
        Ok(token)
    } else {
        Err(NoBearer::Elsewhere)
    }
}

/// Returns the bearer of `token`, read outside any unit by its hash alone: the actor or the pool of a live token, or why it signs nobody in. A token whose text names another organisation than the store's is `Elsewhere` before the store is asked anything, so that a token is looked up in the organisation that its text names alone. It writes nothing, and reads only the token.
///
/// # Errors
///
/// The store's failure, as `Store::token` says.
pub async fn bearer<S: Store>(
    store: &S,
    token: &Token,
) -> Result<Result<Bearer, NoBearer>, Failure> {
    if !store.is_of(token.organisation()) {
        return Ok(Err(NoBearer::Elsewhere));
    }
    Ok(match store.token(&token.hash()).await? {
        Found::NotKept => Err(NoBearer::Unknown),
        Found::Ended => Err(NoBearer::Ended),
        Found::Live(bearer) => Ok(bearer),
    })
}

/// Returns the refusal of a request whose address names no organisation of the caller's, the one that every context's endpoints answer: the same whether the organisation is another's, there is none of that id, or the text is no id, so that it tells nobody which organisations there are. It never repeats the text that the address gave.
#[must_use]
pub fn no_organisation() -> Refusal {
    Refusal::new(
        Code::NoOrganisation,
        "The address names no organisation of the caller's.",
    )
}
