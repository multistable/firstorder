// SPDX-License-Identifier: Apache-2.0
//! The engine signs the work order of a card's offer (of an attempt), and writes it anew before its last time passes, so that whoever is handed the order can tell that the engine wrote it, by the public half of the engine's key alone.
//!
//! An offer is kept in the unit of the card's advance, unsigned, and signed once that unit is kept, in no unit, so that whatever holds the key is never waited for while a unit is open. Its signature is kept by a second unit. No claim finds the offer between the two.

use board_application::{Card, Store, begin, finish};
use flow_domain::{KeptAttempt, LeaseNumber};
use flow_ports::{Attempts, Failure as Flow, KeptOffer};
use wire::Time;
use wire::access::{Signatures, Unsigned};
use wire::flow::{AttemptRef, SignedOrder, WorkOrder};

use super::Advanced;
use super::ordering::STARTS_WITHIN_SECONDS;
use super::stepping::Due;
use crate::{EngineParts, Failure};

/// How long before the last time at which an attempt may be started the work order of its offer is written anew, in seconds: an hour, so that whoever claims the attempt has at least so long to start it.
const ANEW_BEFORE_SECONDS: u32 = 3_600;

/// The work order that an advance leaves unsigned, to be signed once its unit is kept.
pub(super) struct ToSign {
    /// The attempt that it is of.
    attempt: AttemptRef,
    /// The order's text, as the store keeps it.
    text: String,
    /// When the attempt's card is next due, once the signature is kept.
    due: Option<Time>,
}

/// Keeps in `unit`, at its time `at`, what makes `card` due again: `due`, as its step says; or, where an offer of the card stands, which has its pool, the time of `due`, or a sooner one, where the offer's work order is to be written anew before that. An order whose time to be written anew has come is written so here: the same order, to the same pool, with a last time counted from `at`, offered since it first was and ordered by when its turn asked, so that it loses no place in the queue. A priority of `card` that is another than the offer waits with is kept with it first, and its work order, which holds none, stays as it is.
///
/// It returns the work order of an offer that is not signed. The card is then due at `at`, so that the next beat signs the order where this one ends before it does; but where the unit found the offer unsigned, as an advance whose signature failed left it, the card stays due, and failing since, as it was, so that it is tried again less and less often. `kept` is the attempts of the card that the unit found.
///
/// # Errors
///
/// [`Failure::Flow`] where the flow's store fails.
pub(super) async fn settled<B, F, T, E, A, S>(
    parts: &EngineParts<B, F, T, E, A, S>,
    unit: B::Unit,
    card: &Card,
    at: Time,
    kept: &[KeptAttempt],
    due: Due,
) -> Result<(B::Unit, Option<ToSign>), Failure>
where
    B: Store,
    F: flow_ports::Store<Unit = B::Unit>,
    T: Attempts<Unit = B::Unit>,
{
    let (attempts, flow) = (&parts.attempts, &parts.flow);
    let (card, priority) = (card.id, card.priority);
    let offer = attempts.offer_of(unit, card).await;
    let (unit, offer) = offer.map_err(Failure::Flow)?;
    let Some(mut offer) = offer else {
        let unit = due.keep(flow, unit, card, at).await;
        return Ok((unit.map_err(Failure::Flow)?, None));
    };
    let mut unit = unit;
    if offer.queued.priority != priority {
        let attempt = offer.order.attempt_ref();
        let moved = attempts.keep_priority(unit, attempt, priority).await;
        unit = moved.map_err(Failure::Flow)?;
        offer.queued.priority = priority;
    }
    let found = kept
        .iter()
        .any(|found| found.attempt == offer.order.attempt_ref());
    let (unit, offer, found) = if anew_at(&offer) <= at {
        let (unit, offer) = written_anew(attempts, unit, offer, at).await?;
        (unit, offer, false)
    } else {
        (unit, offer, found)
    };
    let anew = anew_at(&offer);
    let due = Some(due.time().map_or(anew, |due| due.min(anew)));
    if offer.is_signed {
        let unit = flow.keep_due(unit, card, due).await;
        return Ok((unit.map_err(Failure::Flow)?, None));
    }
    let to_sign = ToSign {
        attempt: offer.order.attempt_ref(),
        text: offer.text,
        due,
    };
    if found {
        return Ok((unit, Some(to_sign)));
    }
    let unit = flow.keep_due(unit, card, Some(at)).await;
    Ok((unit.map_err(Failure::Flow)?, Some(to_sign)))
}

/// Returns when the work order of `offer` is to be written anew, where nobody claims it before.
fn anew_at(offer: &KeptOffer) -> Time {
    offer.order.not_after.minus_seconds(ANEW_BEFORE_SECONDS)
}

/// Writes the work order of `offer` anew in `unit`, at its time `at`, in the place of the one that stands, and returns the offer as the store then keeps it, unsigned.
async fn written_anew<U: Send, T: Attempts<Unit = U>>(
    attempts: &T,
    unit: U,
    offer: KeptOffer,
    at: Time,
) -> Result<(U, KeptOffer), Failure> {
    let order = WorkOrder {
        not_after: at.plus_seconds(STARTS_WITHIN_SECONDS),
        ..offer.order
    };
    let removed = attempts.remove_offer(unit, order.card, order.turn).await;
    let unit = removed.map_err(Failure::Flow)?;
    let written = attempts
        .keep_offer(unit, &order, offer.offered, offer.queued)
        .await;
    // The unit removed the attempt of the turn under the card's lock and writes this one, so
    // neither of the two is ever none.
    let gone = Failure::Flow(Flow::Busy);
    let unit = written.map_err(Failure::Flow)?.ok_or(gone.clone())?;
    let written = attempts.offer_of(unit, order.card).await;
    let (unit, written) = written.map_err(Failure::Flow)?;
    Ok((unit, written.ok_or(gone)?))
}

/// Signs `to_sign`, in no unit, and keeps its signature in a unit of its own, fenced for the lease numbered `lease`, with when its card is next due; and answers `advanced`, what the advance that left it did, or [`Advanced::Superseded`] where the lease is no longer the engine's, and then no signature is kept.
///
/// # Errors
///
/// [`Failure::NoSignature`] where the order was not signed; and [`Failure::Board`] or [`Failure::Flow`] where a store fails. What the advance kept stands then, and no claim finds the offer until a later advance has it signed.
pub(super) async fn sign<B, F, T, E, A, S>(
    parts: &EngineParts<B, F, T, E, A, S>,
    lease: LeaseNumber,
    to_sign: ToSign,
    advanced: Advanced,
) -> Result<Advanced, Failure>
where
    B: Store,
    F: flow_ports::Store<Unit = B::Unit>,
    T: Attempts<Unit = B::Unit>,
    S: Signatures,
{
    let (board, signatures) = (&parts.board, &parts.signatures);
    let ToSign { attempt, text, due } = to_sign;
    let signature = signatures.sign(text.as_bytes()).await;
    let signature = signature.map_err(|Unsigned| Failure::NoSignature)?;
    let signed = SignedOrder::new(text, signatures.signing_key(), &signature);
    let unit = begin(board).await.map_err(Failure::Board)?;
    let locked = parts.attempts.lock_attempts(unit, attempt.card).await;
    let (unit, _) = locked.map_err(Failure::Flow)?;
    let unit = match parts.flow.fence(unit, lease).await {
        Ok(unit) => unit,
        Err(Flow::Superseded) => return Ok(Advanced::Superseded),
        Err(failure) => return Err(Failure::Flow(failure)),
    };
    let unit = parts.attempts.keep_signature(unit, attempt, &signed).await;
    let unit = unit.map_err(Failure::Flow)?;
    let unit = parts.flow.keep_due(unit, attempt.card, due).await;
    let unit = unit.map_err(Failure::Flow)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    Ok(advanced)
}
