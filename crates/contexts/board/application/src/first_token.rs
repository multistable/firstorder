// SPDX-License-Identifier: Apache-2.0
//! The first token, kept whole in one unit of the board's store, which access's use case writes in.

use access_application::{Email, First, Token, When};
use board_ports::{Failure, Store};
use wire::board::ActorId;

use crate::in_force::access_failed;

/// Why [`first_token`] kept no first token, or does not know whether it kept one, from a closed set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unkept {
    /// The store failed before the unit was kept, or refused to keep it, so nothing was kept: its failure, or access's, as [`access_failed`] reads it.
    Failed(Failure),
    /// The connection went as the unit was being kept, before the database answered, so the token may be kept or not.
    Unknown,
}

/// Keeps `token` for the first of `addresses`, `when` as it says, in one unit of `board`, which it begins, in which it asks access's [`access_application::first_token`] with `access` and `id`, and which it finishes where the token is kept. It answers what access's use case did; where that kept none, the unit wrote nothing, and is dropped.
///
/// # Errors
///
/// [`Unkept::Failed`] where nothing was kept, and [`Unkept::Unknown`] where the unit's connection went as it was being kept.
pub async fn first_token<S, A>(
    board: &S,
    access: &A,
    addresses: &[Email],
    when: When,
    id: ActorId,
    token: &Token,
) -> Result<First, Unkept>
where
    S: Store,
    A: access_application::Store<Unit = S::Unit>,
{
    let unit = board.begin().await.map_err(Unkept::Failed)?;
    let (unit, first) = access_application::first_token(access, unit, addresses, when, id, token)
        .await
        .map_err(|failure| Unkept::Failed(access_failed(failure)))?;
    match first {
        First::Kept(_) => {}
        First::Held | First::NoOwner => return Ok(first),
    }
    match board.finish(unit).await {
        Ok(()) => Ok(first),
        Err(Failure::Lost) => Err(Unkept::Unknown),
        Err(
            failure @ (Failure::Busy(_)
            | Failure::Raced
            | Failure::Misused(_)
            | Failure::Unread(_)
            | Failure::Corrupt(_)
            | Failure::AnotherStore {
                code: _,
                sentence: _,
            }),
        ) => Err(Unkept::Failed(failure)),
    }
}
