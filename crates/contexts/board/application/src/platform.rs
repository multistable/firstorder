// SPDX-License-Identifier: Apache-2.0
//! The actors of the program's own, which access keeps, the platform's and one of the agents of each kind (of session), each kept in one unit of the board's store, which access's store writes in.

use board_ports::{Failure, Store};
use wire::access::Kind;
use wire::board::ActorId;

use crate::in_force::access_failed;

/// Returns the platform's actor that access keeps, in one unit of `board`, which it begins, in which it asks `access` for it with `id`, and which it finishes: the one that access keeps already, or one of `id` where it keeps none. A unit whose connection went as it was being kept leaves the actor kept or not, and a later call finds the one kept, or keeps one.
///
/// # Errors
///
/// The store's failure, as [`Store::begin`] and [`Store::finish`] say, and access's read as the board's case of the same name; the unit is then dropped, and keeps nothing, but where its connection went as it was being kept, as above.
pub async fn platform<S, A>(board: &S, access: &A, id: ActorId) -> Result<ActorId, Failure>
where
    S: Store,
    A: access_application::Store<Unit = S::Unit>,
{
    let unit = board.begin().await?;
    let (unit, actor) = access.platform(unit, id).await.map_err(access_failed)?;
    board.finish(unit).await?;
    Ok(actor)
}

/// Returns the actor of the agents whose turns are of `kind` that access keeps, in one unit of `board`, as [`platform`] returns the platform's: the one that access keeps already, or one of `id` where it keeps none of that kind.
///
/// # Errors
///
/// As [`platform`] fails.
pub async fn agent<S, A>(board: &S, access: &A, kind: Kind, id: ActorId) -> Result<ActorId, Failure>
where
    S: Store,
    A: access_application::Store<Unit = S::Unit>,
{
    let unit = board.begin().await?;
    let agent = access.agent(unit, kind, id).await;
    let (unit, actor) = agent.map_err(access_failed)?;
    board.finish(unit).await?;
    Ok(actor)
}
