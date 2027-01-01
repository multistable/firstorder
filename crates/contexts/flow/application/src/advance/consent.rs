// SPDX-License-Identifier: Apache-2.0
//! The engine takes what tells of a consent, which a member brought back: the consent then owes the binding of its installation, an effect that the engine performs.

use access_application::{Consent, Installations};
use board_application::{ArrivalNumber, Inbox, begin, finish, now, take_arrival};
use flow_domain::{EffectKey, LeaseNumber};
use flow_ports::{Effects, Failure as Flow, Taken};
use wire::access::ConsentId;

use super::Taking;
use super::taking::next;
use crate::{EngineParts, Failure};

/// Takes what tells of `consent`, which the look found as the arrival numbered `number`, the organisation's next, for the engine whose lease is numbered `lease`, on `parts`, those of the organisation whose inbox holds it and which keeps the consent.
///
/// In one unit fenced for that lease, it locks the consent and the effect that the consent may owe, keeps that it owes the binding of its installation, due at the unit's time, where the consent waits and owes none yet, and marks the arrival taken: both are kept, or neither. A consent that has ended owes nothing. It reads no policy, judges nobody, writes no line and asks the forge nothing: each is the performing's.
///
/// # Errors
///
/// [`Failure::Access`] where access's store fails, or keeps no such consent, which an arrival that was kept with its consent never names; and [`Failure::Board`] or [`Failure::Flow`] where that store fails, but for a later lease, which answers [`Taking::Superseded`]. Nothing of the unit is kept then, but where the connection went while the unit finished, which leaves it unknown whether the unit was kept.
pub(super) async fn taken<B, F, T, E, A, S>(
    parts: &EngineParts<B, F, T, E, A, S>,
    lease: LeaseNumber,
    number: ArrivalNumber,
    consent: ConsentId,
) -> Result<Taking, Failure>
where
    B: Inbox,
    F: flow_ports::Store<Unit = B::Unit>,
    E: Effects<Unit = B::Unit>,
    A: Installations<Unit = B::Unit>,
{
    let (board, flow, effects) = (&parts.board, &parts.flow, &parts.effects);
    let unit = begin(board).await.map_err(Failure::Board)?;
    let (unit, Some(found)) = next(board, flow, unit).await? else {
        return Ok(Taking::Nothing);
    };
    if found.number != number {
        return Ok(Taking::Overtaken);
    }
    let locked = parts.access.lock_consent(unit, consent).await;
    let (unit, held) = locked.map_err(Failure::Access)?;
    let key = EffectKey::BindInstallation(consent);
    let locked = effects.lock_effect(unit, key).await;
    let (unit, owed) = locked.map_err(Failure::Flow)?;
    let unit = match flow.fence(unit, lease).await {
        Ok(unit) => unit,
        Err(Flow::Superseded) => return Ok(Taking::Superseded),
        Err(failure) => return Err(Failure::Flow(failure)),
    };
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    let waits = match held {
        Consent::Waiting {
            member: _,
            installation: _,
            code: _,
            kept: _,
        } => true,
        Consent::Ended { outcome: _, at: _ } => false,
    };
    let unit = if waits && owed.is_none() {
        let owed = effects.owe(unit, key, at).await;
        owed.map_err(Failure::Flow)?
    } else {
        unit
    };
    let taken = take_arrival(board, unit, number).await;
    let unit = taken.map_err(Failure::Board)?;
    let last = Taken::new(number.get());
    let unit = flow.take_to(unit, last).await.map_err(Failure::Flow)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    Ok(Taking::Taken(last))
}
