// SPDX-License-Identifier: Apache-2.0
//! The engine takes a delivery (of the forge): it brings forward the reading of the pulls of each card that holds a link to the pull that the delivery names.

use board_application::{ArrivalNumber, Inbox, begin, finish, linked, now, take_arrival};
use flow_domain::{DELIVERIES_GATHER_SECONDS, EffectKind, KeptEffect, LeaseNumber};
use flow_ports::{Effects, Failure as Flow, Taken};
use landing_application::Heard;
use wire::board::CardId;
use wire::landing::{DeliveryArrival, EventName};

use super::Taking;
use super::taking::next;
use crate::{EngineParts, Failure};

/// Why a delivery (of the forge) that the engine took brings no reading forward, whatever links the organisation's cards hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Dropped {
    /// It names no pull, as a push's, or is of an event that the program does not read.
    NoPull,
    /// Its body could not be read. Nothing of the body is said here.
    Unreadable {
        /// The name of its event.
        event: EventName,
        /// The path of the field at fault; none where the body is no JSON object.
        field: Option<&'static str>,
    },
}

/// Takes `delivery`, which the look found as the arrival numbered `number`, the organisation's next, for the engine whose lease is numbered `lease`, on `parts`, those of the organisation whose inbox holds it.
///
/// Landing hears which pull it names, and the board which of the organisation's cards hold a link to that pull, both before the unit, so that the taking holds one connection at a time. Then, in one unit fenced for that lease, it locks the effect that reads the pulls of each of those cards, in the order of the cards' ids, makes each that waits for its time due [`DELIVERIES_GATHER_SECONDS`] after the unit's, where that is sooner than it is due, as [`KeptEffect::hurried`] says, and marks the arrival taken. So the first of the deliveries that come together says when the reading is due, and the others change nothing. A card that owes no such effect is left as it is: one whose pulls are all merged, one whose run is retired, or one that no advance has met since its link was added, which the link's own line makes due. It locks no card, reads no policy, writes no line, and acts by nothing that the delivery says but the pull: what that pull is now, the reading asks the forge.
///
/// # Errors
///
/// [`Failure::Board`] or [`Failure::Flow`] where a store fails, but for a later lease, which answers [`Taking::Superseded`]. Nothing of the unit is kept then, but where the connection went while the unit finished, which leaves it unknown whether the unit was kept.
pub(super) async fn taken<B, F, T, E, A, S>(
    parts: &EngineParts<B, F, T, E, A, S>,
    lease: LeaseNumber,
    number: ArrivalNumber,
    delivery: &DeliveryArrival,
) -> Result<Taking, Failure>
where
    B: Inbox,
    F: flow_ports::Store<Unit = B::Unit>,
    E: Effects<Unit = B::Unit>,
{
    let (board, flow, effects) = (&parts.board, &parts.flow, &parts.effects);
    let last = Taken::new(number.get());
    let (cards, taking) = match parts.landing.hear(delivery) {
        Heard::Pull(pull) => {
            let cards = linked(board, &pull.to_string()).await;
            (cards.map_err(Failure::Board)?, Taking::Taken(last))
        }
        Heard::NoPull => (Vec::new(), Taking::Dropped(Dropped::NoPull)),
        Heard::Unreadable { field } => {
            let event = delivery.event.clone();
            let unreadable = Dropped::Unreadable { event, field };
            (Vec::new(), Taking::Dropped(unreadable))
        }
    };
    let unit = begin(board).await.map_err(Failure::Board)?;
    let (unit, Some(found)) = next(board, flow, unit).await? else {
        return Ok(Taking::Nothing);
    };
    if found.number != number {
        return Ok(Taking::Overtaken);
    }
    let (unit, owed) = readings(effects, unit, &cards).await?;
    let unit = match flow.fence(unit, lease).await {
        Ok(unit) => unit,
        Err(Flow::Superseded) => return Ok(Taking::Superseded),
        Err(failure) => return Err(Failure::Flow(failure)),
    };
    let (mut unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    let gathered = at.plus_seconds(DELIVERIES_GATHER_SECONDS);
    for hurried in owed
        .into_iter()
        .filter_map(|effect| effect.hurried(gathered))
    {
        let kept = effects.keep_effect(unit, &hurried).await;
        unit = kept.map_err(Failure::Flow)?;
    }
    let taken = take_arrival(board, unit, number).await;
    let unit = taken.map_err(Failure::Board)?;
    let unit = flow.take_to(unit, last).await.map_err(Failure::Flow)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    Ok(taking)
}

/// Locks in `unit` the effect that reads the pulls of each of `cards`, given in the order of their ids, and returns those that are owed.
///
/// # Errors
///
/// [`Failure::Flow`] where the store fails.
async fn readings<E: Effects>(
    effects: &E,
    mut unit: E::Unit,
    cards: &[CardId],
) -> Result<(E::Unit, Vec<KeptEffect>), Failure> {
    let mut owed = Vec::new();
    for card in cards {
        let locked = effects
            .lock_effect(unit, *card, EffectKind::ReadPulls)
            .await;
        let (locked, kept) = locked.map_err(Failure::Flow)?;
        unit = locked;
        owed.extend(kept);
    }
    Ok((unit, owed))
}
