// SPDX-License-Identifier: Apache-2.0
//! The first token: the way in of an organisation that no one has signed in to.

use access_domain::{Token, owners};
use access_ports::{Failure, Store};
use wire::board::ActorId;
use wire::policy::People;

/// What [`first_token`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum First {
    /// The token was kept for the first owner, this actor; the unit keeps it once its caller finishes it.
    Kept(ActorId),
    /// An owner holds a token that has not ended, so none was kept.
    Held,
    /// The policy names no owner, so there is no one to keep it for.
    NoOwner,
}

/// Keeps `token` for the first owner that `people` lists, in `unit`, where no owner holds a token that has not ended by the unit's time, asked in the same unit under the tokens' lock, so that of two callers at once one keeps a token: the first owner's actor is theirs where the store keeps one for their address, and `id` where it keeps none.
///
/// # Errors
///
/// [`Failure::Misused`] where `token`'s text names another organisation than the store's, which keeps nothing: a token is kept in the organisation that its text names, where alone it is looked up; and the store's failure, as each of its calls says; the unit is then dropped, and keeps nothing.
pub async fn first_token<S: Store>(
    store: &S,
    unit: S::Unit,
    people: &People,
    id: ActorId,
    token: &Token,
) -> Result<(S::Unit, First), Failure> {
    if !store.is_of(token.organisation()) {
        return Err(Failure::Misused(
            "The first token names another organisation than the store's: a token is kept in the organisation that its text names.",
        ));
    }
    let owners = owners(people);
    let Some(first) = owners.first() else {
        return Ok((unit, First::NoOwner));
    };
    let (unit, live) = store.live(unit, &owners).await?;
    if live {
        return Ok((unit, First::Held));
    }
    let (unit, actor) = store.actor(unit, first, id).await?;
    let unit = store
        .keep_token(unit, &token.hash(), actor, token.r#type())
        .await?;
    Ok((unit, First::Kept(actor)))
}
