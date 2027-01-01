// SPDX-License-Identifier: Apache-2.0
//! The engine keeps that a card's step failed, or that no try of an effect (an act owed outside) could begin: since when it has, and when the card, or the effect, is tried again, so that one that keeps failing holds back no other.

use board_application::{Store, begin, finish, now};
use flow_domain::{EffectId, LeaseNumber, again_at};
use flow_ports::{Effects, Failure as Flow};
use wire::Time;
use wire::board::CardId;

use crate::{EngineParts, Failure};

/// What keeping a card's failure answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failing {
    /// The failure was kept: the card's step has failed since this time, and the card is due again as [`again_at`] says.
    Since(Time),
    /// The lease is no longer the engine's: a later one was claimed. Nothing of the unit was kept.
    Superseded,
}

/// Keeps that the step of `card`, its advance, failed, for the engine whose lease is numbered `lease`, in one unit of its own fenced for that lease: keeps the unit's time as since when the card has failed, where none is kept, and makes the card due again at what [`again_at`] answers, whenever it was due before. It answers since when the card has failed.
///
/// It takes no lock of the card's, so that a failure to take that lock is kept too: only a unit fenced for the lease writes the card's due time, and one is fenced at a time.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store fails to begin or finish the unit, or to read its time; [`Failure::Flow`] where the flow's store fails, but for a later lease, which answers [`Failing::Superseded`]. Nothing of the unit is kept then, and the card stays due, and failing since, as it was; but where the connection went while the unit finished, it is unknown whether the unit was kept, as [`Store::finish`] says.
pub async fn keep_failure<B, F>(
    board: &B,
    flow: &F,
    lease: LeaseNumber,
    card: CardId,
) -> Result<Failing, Failure>
where
    B: Store,
    F: flow_ports::Store<Unit = B::Unit>,
{
    let unit = begin(board).await.map_err(Failure::Board)?;
    let unit = match flow.fence(unit, lease).await {
        Ok(unit) => unit,
        Err(Flow::Superseded) => return Ok(Failing::Superseded),
        Err(failure) => return Err(Failure::Flow(failure)),
    };
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    let (unit, kept) = flow
        .failing_since(unit, card)
        .await
        .map_err(Failure::Flow)?;
    let since = kept.unwrap_or(at);
    let unit = flow
        .keep_failing(unit, card, since, again_at(since, at))
        .await
        .map_err(Failure::Flow)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    Ok(Failing::Since(since))
}

/// Keeps on the row `id`, in one unit of its own, that performing its effect on `parts` failed before a try of it began: the effect is due again as [`KeptEffect::untried`](flow_domain::KeptEffect::untried) says, after as long as it has been failing. It keeps nothing where the row is gone, or where a try of the effect runs: the failure then came after that try began, which its own row ends; nor where another call put the effect off meanwhile.
///
/// It takes the effect's lock and no lock of who owes it, so that a failure to take that lock, or to read the card or the consent, is kept too; and it asks for no lease, since the effect's row holds what is kept of it. So it writes no line on the card, however long the effect has been failing: the next failure of a try that began does, as [`perform`](crate::perform) says.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store fails to begin or finish the unit, or to read its time; [`Failure::Flow`] where the flow's store fails. Nothing of the unit is kept then, and the effect stays due as it was; but where the connection went while the unit finished, it is unknown whether the unit was kept, as [`Store::finish`] says.
pub async fn keep_untried<B, F, T, E, A, S>(
    parts: &EngineParts<B, F, T, E, A, S>,
    id: EffectId,
) -> Result<(), Failure>
where
    B: Store,
    E: Effects<Unit = B::Unit>,
{
    let (board, effects) = (&parts.board, &parts.effects);
    let unit = begin(board).await.map_err(Failure::Board)?;
    let (unit, owed) = effects.effect(unit, id).await.map_err(Failure::Flow)?;
    let Some(owed) = owed else {
        return Ok(());
    };
    let locked = effects.lock_effect(unit, owed.key).await;
    let (unit, kept) = locked.map_err(Failure::Flow)?;
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    let kept = kept.filter(|kept| kept.id == id);
    let Some(untried) = kept.and_then(|kept| kept.untried(at)) else {
        return Ok(());
    };
    let kept = effects.keep_effect(unit, &untried).await;
    let unit = kept.map_err(Failure::Flow)?;
    finish(board, unit).await.map_err(Failure::Board)
}
