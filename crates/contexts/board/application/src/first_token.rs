// SPDX-License-Identifier: Apache-2.0
//! The first token, kept whole in one unit of the board's store, which access's use case writes in.

use access_application::{First, Token};
use board_ports::{Failure, Store};
use wire::board::ActorId;
use wire::policy::People;

/// Why [`first_token`] kept no first token, or does not know whether it kept one, from a closed set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unkept {
    /// The store failed before the unit was kept, or refused to keep it, so nothing was kept: its failure, access's read as the board's case of the same name.
    Failed(Failure),
    /// The connection went as the unit was being kept, before the database answered, so the token may be kept or not.
    Unknown,
}

/// Keeps `token` for the first owner that `people` lists, where no owner holds a token that has not ended, in one unit of `board`, which it begins, in which it asks access's [`access_application::first_token`] with `access` and `id`, and which it finishes where the token is kept. It answers what access's use case did; where an owner holds a token, or the policy names no owner, the unit wrote nothing, and is dropped.
///
/// # Errors
///
/// [`Unkept::Failed`] where nothing was kept, and [`Unkept::Unknown`] where the unit's connection went as it was being kept.
pub async fn first_token<S, A>(
    board: &S,
    access: &A,
    people: &People,
    id: ActorId,
    token: &Token,
) -> Result<First, Unkept>
where
    S: Store,
    A: access_application::Store<Unit = S::Unit>,
{
    let unit = board.begin().await.map_err(Unkept::Failed)?;
    let (unit, first) = access_application::first_token(access, unit, people, id, token)
        .await
        .map_err(|failure| Unkept::Failed(read(failure)))?;
    match first {
        First::Kept(_) => {}
        First::Held | First::NoOwner => return Ok(first),
    }
    match board.finish(unit).await {
        Ok(()) => Ok(first),
        Err(Failure::Lost) => Err(Unkept::Unknown),
        Err(
            failure @ (Failure::Busy | Failure::Raced | Failure::Misused(_) | Failure::Corrupt(_)),
        ) => Err(Unkept::Failed(failure)),
    }
}

/// Reads access's failure as the board's case of the same name.
fn read(failure: access_application::Failure) -> Failure {
    match failure {
        access_application::Failure::Busy => Failure::Busy,
        access_application::Failure::Lost => Failure::Lost,
        access_application::Failure::Misused(sentence) => Failure::Misused(sentence),
        access_application::Failure::Corrupt(sentence) => Failure::Corrupt(sentence),
    }
}
