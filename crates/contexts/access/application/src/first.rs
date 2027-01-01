// SPDX-License-Identifier: Apache-2.0
//! The first token: the way in of an organisation that no one has signed in to.

use access_domain::{Bearer, Email, Token, TokenType};
use access_ports::{Failure, Store};
use wire::board::ActorId;

/// When [`first_token`] keeps a token, by what the addresses that it is given hold already.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    /// Only where none of them holds a token that has not ended.
    NoneIsLive,
    /// Whether or not one of them holds a token that has not ended, which is left to its end.
    Always,
}

/// What [`first_token`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum First {
    /// The token was kept for the first address, this actor; the unit keeps it once its caller finishes it.
    Kept(ActorId),
    /// One of the addresses holds a token that has not ended, so none was kept.
    Held,
    /// No address was given, as where the policy names no owner, so there is no one to keep it for.
    NoOwner,
}

/// Keeps `token`, a laptop's, for the first of `addresses`, in `unit`: at any time, or only where none of them holds a token that has not ended by the unit's time, as `when` says, asked in the same unit under the tokens' lock, so that of two callers at once that ask for the second one keeps a token. The first address's actor is theirs where the store keeps one for it, and `id` where it keeps none.
///
/// # Errors
///
/// [`Failure::Misused`] where `token`'s text names another organisation than the store's, which keeps nothing: a token is kept in the organisation that its text names, where alone it is looked up; the same where `token` is a pool's or an automation's, neither of which is a person's; and the store's failure, as each of its calls says; the unit is then dropped, and keeps nothing.
pub async fn first_token<S: Store>(
    store: &S,
    unit: S::Unit,
    addresses: &[Email],
    when: When,
    id: ActorId,
    token: &Token,
) -> Result<(S::Unit, First), Failure> {
    if !store.is_of(token.organisation()) {
        return Err(Failure::Misused(
            "The first token names another organisation than the store's: a token is kept in the organisation that its text names.",
        ));
    }
    match token.r#type() {
        TokenType::Laptop => {}
        TokenType::Pool | TokenType::Automation => {
            return Err(Failure::Misused(
                "The first token is a pool's or an automation's: a person's first token is their laptop's.",
            ));
        }
    }
    let Some(first) = addresses.first() else {
        return Ok((unit, First::NoOwner));
    };
    let (unit, live) = store.live(unit, addresses).await?;
    if live && when == When::NoneIsLive {
        return Ok((unit, First::Held));
    }
    let (unit, actor) = store.actor(unit, first, id).await?;
    let (unit, _) = store
        .keep_token(unit, &token.hash(), &Bearer::Laptop(actor))
        .await?;
    Ok((unit, First::Kept(actor)))
}
