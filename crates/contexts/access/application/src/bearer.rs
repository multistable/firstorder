// SPDX-License-Identifier: Apache-2.0
//! Whose token a request shows: the token held to what opens its endpoint and to the organisation that its address names; then the actor of a live laptop's token or of a live automation's, or the pool of a live pool's, read outside any unit, in the organisation that its text names; and the refusal of a request that has no bearer, which every context's endpoints answer. And, in `tokens`, a token ended by its id, so that it has a bearer no more.

pub(crate) mod tokens;

use access_domain::token::credential;
use access_domain::{Bearer, Token, TokenEnding, TokenType};
use access_ports::{Failure, Found, Store};
use wire::board::ActorId;
use wire::endpoints::Credential;
use wire::object::Id;
use wire::{Code, Refusal};

/// Why a request has no bearer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoBearer {
    /// It shows no token, one that does not read as a token of ours, its checksum among it, one of another type than its endpoint takes, or one that the store does not keep for a bearer of that type.
    Unknown,
    /// Its token is one of ours, whose text names another organisation than the one asked: [`no_organisation`] is its refusal.
    Elsewhere,
    /// Its token has ended so, by the database's clock.
    Ended(TokenEnding),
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
            Self::Ended(TokenEnding::RanOut(at)) => Refusal::new(
                Code::TokenEnded,
                &format!("The request's token ran out at {at}."),
            ),
            Self::Ended(TokenEnding::EndedSooner(at)) => Refusal::new(
                Code::TokenEnded,
                &format!("The request's token was ended at {at}, before its time."),
            ),
        }
    }
}

/// Returns the token of ours that a request shows as `shown`, where it is of a type that `opened_by` holds, what opens the request's endpoint, as its row of the table says; or why it signs nobody in. It holds the token to no organisation, so it is for an endpoint whose address names none, which answers for the token's own; any other asks [`token_at`]. It asks no store.
///
/// # Errors
///
/// [`NoBearer::Unknown`], for a request that shows no token of ours, or one of another type.
pub fn own_token(shown: Option<&str>, opened_by: &[Credential]) -> Result<Token, NoBearer> {
    shown
        .and_then(|text| Token::read(text).ok())
        .filter(|token| opened_by.contains(&credential(token.r#type())))
        .ok_or(NoBearer::Unknown)
}

/// Returns the token of ours that a request shows as `shown`, where it is of a type that `opened_by` holds, what opens the request's endpoint, as its row of the table says, and the organisation that its text names is `org`, the text that the request's address gives for its organisation; or why it signs nobody in. A request that shows no token of ours, or one of another type, is `Unknown` whatever `org` is. A token of ours is `Elsewhere` where `org` is not its organisation's id, whether it is another's, nobody's or no id at all, so that `org` is never judged by itself and no answer says which it was. It asks no store.
///
/// # Errors
///
/// [`NoBearer::Unknown`] and [`NoBearer::Elsewhere`], as above.
pub fn token_at(
    org: &str,
    shown: Option<&str>,
    opened_by: &[Credential],
) -> Result<Token, NoBearer> {
    let token = own_token(shown, opened_by)?;
    if token.organisation().as_str() == org {
        Ok(token)
    } else {
        Err(NoBearer::Elsewhere)
    }
}

/// Returns the actor whose laptop's token `token` is, read outside any unit by its hash alone, where the token is live; or why it signs nobody in. A token of another type is `Unknown`, whatever its organisation, and a laptop's whose text names another organisation than the store's is `Elsewhere`, each before the store is asked anything; one that the store keeps live for a pool or an automation is `Unknown`, so that neither acts as a person. It writes nothing, and reads only the token.
///
/// # Errors
///
/// The store's failure, as `Store::token` says.
pub async fn actor_of<S: Store>(
    store: &S,
    token: &Token,
) -> Result<Result<ActorId, NoBearer>, Failure> {
    let found = bearer(store, token, TokenType::Laptop).await?;
    Ok(found.and_then(|bearer| match bearer {
        Bearer::Laptop(actor) => Ok(actor),
        Bearer::Pool(_) | Bearer::Automation(_) => Err(NoBearer::Unknown),
    }))
}

/// Returns the actor of the automation whose token `token` is, read outside any unit by its hash alone, where the token is live; or why it is no automation's. A token of another type is `Unknown`, whatever its organisation, and an automation's whose text names another organisation than the store's is `Elsewhere`, each before the store is asked anything; one that the store keeps live for a person or a pool is `Unknown`, so that neither acts as an automation. It writes nothing, and reads only the token.
///
/// # Errors
///
/// The store's failure, as `Store::token` says.
pub async fn automation_of<S: Store>(
    store: &S,
    token: &Token,
) -> Result<Result<ActorId, NoBearer>, Failure> {
    let found = bearer(store, token, TokenType::Automation).await?;
    Ok(found.and_then(|bearer| match bearer {
        Bearer::Automation(actor) => Ok(actor),
        Bearer::Laptop(_) | Bearer::Pool(_) => Err(NoBearer::Unknown),
    }))
}

/// Returns the pool whose token `token` is, by the pool's id, read outside any unit by its hash alone, where the token is live; or why it is no pool's. A token of another type is `Unknown`, whatever its organisation, and a pool's whose text names another organisation than the store's is `Elsewhere`, each before the store is asked anything; one that the store keeps live for an actor is `Unknown`, so that no actor acts as a pool. It writes nothing, and reads only the token.
///
/// # Errors
///
/// The store's failure, as `Store::token` says.
pub async fn pool_of<S: Store>(store: &S, token: &Token) -> Result<Result<Id, NoBearer>, Failure> {
    let found = bearer(store, token, TokenType::Pool).await?;
    Ok(found.and_then(|bearer| match bearer {
        Bearer::Pool(pool) => Ok(pool),
        Bearer::Laptop(_) | Bearer::Automation(_) => Err(NoBearer::Unknown),
    }))
}

/// Returns the bearer that the store keeps `token` for, where the token is of `type` and live, or why it has none. A token of another type, and then one whose text names another organisation than the store's, are refused before the store is asked anything, so that a token is looked up as the type and in the organisation that its text names alone.
///
/// # Errors
///
/// The store's failure, as `Store::token` says.
async fn bearer<S: Store>(
    store: &S,
    token: &Token,
    r#type: TokenType,
) -> Result<Result<Bearer, NoBearer>, Failure> {
    if token.r#type() != r#type {
        return Ok(Err(NoBearer::Unknown));
    }
    if !store.is_of(token.organisation()) {
        return Ok(Err(NoBearer::Elsewhere));
    }
    Ok(match store.token(&token.hash()).await? {
        Found::NotKept => Err(NoBearer::Unknown),
        Found::Ended(ending) => Err(NoBearer::Ended(ending)),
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
