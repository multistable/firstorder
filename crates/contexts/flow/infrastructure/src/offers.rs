// SPDX-License-Identifier: Apache-2.0
//! The statements of the attempts' side that read where an offer (of an attempt) goes, keep one, and its card's priority, read one back whole, read which cards have one that no engine signed and keep its engine's signature, each in a unit of the board's store of the organisation: [`PostgresAttempts`](crate::PostgresAttempts) calls them, once it has checked that the unit is its organisation's.

use flow_domain::{Queued, Slots};
use flow_ports::{Failure, KeptOffer, OfferTo};
use pg::Transaction;
use wire::Time;
use wire::board::{CardId, Priority};
use wire::flow::{AttemptRef, SignedOrder, WorkOrder};
use wire::object::Id;

use crate::columns::{queued, slots, time, written};
use crate::failures::of;

/// Reads in `unit` where an offer (of an attempt) of the organisation `org` goes, as the port's `offer_to` says, and locks none.
///
/// # Errors
///
/// [`Failure::Corrupt`] where the row of the pool does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn offer_to(unit: &mut Transaction, org: &str) -> Result<OfferTo, Failure> {
    // A kind that the pool's row does not name has no slot.
    let row = sqlx::query!(
        r#"SELECT EXISTS (
                SELECT FROM organisation_flow WHERE org = $1 AND paused_since IS NOT NULL
            ) AS "paused!",
            (
                SELECT id FROM pools WHERE org = $1 ORDER BY made LIMIT 1
            ) AS pool,
            coalesce((
                SELECT slots ->> 'build' FROM pools WHERE org = $1 ORDER BY made LIMIT 1
            )::int, 0) AS "build!",
            coalesce((
                SELECT slots ->> 'investigate' FROM pools WHERE org = $1 ORDER BY made LIMIT 1
            )::int, 0) AS "investigate!""#,
        org
    )
    .fetch_one(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    if row.paused {
        return Ok(OfferTo::Paused);
    }
    let id = row.pool.map(Id::try_from).transpose();
    let Some(id) = id.map_err(|refusal| Failure::Corrupt(refusal.to_string()))? else {
        return Ok(OfferTo::NoPool);
    };
    let slots = Slots {
        build: slots(row.build)?,
        investigate: slots(row.investigate)?,
    };
    Ok(OfferTo::Pool { id, slots })
}

/// Writes in `unit` the attempt that `order` names as offered (of an attempt) at `at` by the organisation `org`, with `queued` as what it is ordered by, and answers whether it did: it did not where the store keeps an attempt of that turn.
///
/// # Errors
///
/// [`Failure::Misused`] where `at` or when its turn asked is before the least time that the store keeps; [`Failure::Corrupt`] where `order` does not write; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn keep_offer(
    unit: &mut Transaction,
    org: &str,
    order: &WorkOrder,
    at: Time,
    queued: Queued,
) -> Result<bool, Failure> {
    let (at, asked) = (written(at)?, written(queued.asked)?);
    let unwritten = |_| Failure::Corrupt("A work order does not write.".to_owned());
    let text = serde_json::to_string(order).map_err(unwritten)?;
    // A kind is a text, one that this program does not know too.
    let kind = serde_json::to_value(&order.kind).map_err(unwritten)?;
    let kept = sqlx::query!(
        "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, priority, asked_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7::text::json,
            timestamptz 'epoch' + $8::bigint * interval '1 second' + $9::bigint * interval '1 microsecond', $10,
            timestamptz 'epoch' + $11::bigint * interval '1 second' + $12::bigint * interval '1 microsecond')
        ON CONFLICT (org, card, turn) DO NOTHING",
        org,
        order.card.as_uuid(),
        i64::from(order.turn.get().get()),
        i64::from(order.attempt.get().get()),
        kind.as_str(),
        order.pool.as_str(),
        text,
        at.seconds,
        at.micros,
        i16::from(queued.priority.get()),
        asked.seconds,
        asked.micros
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(kept.rows_affected() > 0)
}

/// Writes in `unit` that the card of `attempt`, which the organisation `org` keeps and no pool claimed, has `priority`.
///
/// # Errors
///
/// [`Failure::Misused`] where the store keeps no such attempt that no pool claimed; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn keep_priority(
    unit: &mut Transaction,
    org: &str,
    attempt: AttemptRef,
    priority: Priority,
) -> Result<(), Failure> {
    let kept = sqlx::query!(
        "UPDATE attempts SET priority = $5
        WHERE org = $1 AND card = $2 AND turn = $3 AND attempt = $4 AND runner IS NULL",
        org,
        attempt.card.as_uuid(),
        i64::from(attempt.turn.get().get()),
        i64::from(attempt.attempt.get().get()),
        i16::from(priority.get())
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    if kept.rows_affected() == 0 {
        return Err(Failure::Misused(
            "`keep_priority` came for an attempt that the store does not keep as one that no pool claimed.",
        ));
    }
    Ok(())
}

/// Reads in `unit` the offer (of an attempt) of `card` that the organisation `org` keeps and that no pool claimed, that of its last turn where there are more, and locks none.
///
/// # Errors
///
/// [`Failure::Corrupt`] where the row or its work order does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn offer_of(
    unit: &mut Transaction,
    org: &str,
    card: CardId,
) -> Result<Option<KeptOffer>, Failure> {
    let row = sqlx::query!(
        r#"SELECT work_order::text AS "text!", signature IS NOT NULL AS "is_signed!",
            (extract(epoch FROM offered_at) * 1000000)::bigint AS "offered!", priority,
            (extract(epoch FROM coalesce(asked_at, offered_at)) * 1000000)::bigint AS "asked!"
        FROM attempts WHERE org = $1 AND card = $2 AND runner IS NULL
        ORDER BY turn DESC LIMIT 1"#,
        org,
        card.as_uuid()
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    let Some(row) = row else {
        return Ok(None);
    };
    let order = serde_json::from_str(&row.text).map_err(|error| {
        Failure::Corrupt(format!(
            "An offer of the card `{card}` keeps a work order that does not read: {error}"
        ))
    })?;
    Ok(Some(KeptOffer {
        order,
        text: row.text,
        offered: time(row.offered)?,
        queued: queued(row.priority, row.asked)?,
        is_signed: row.is_signed,
    }))
}

/// Reads in `unit` each card of the organisation `org` that has an offer (of an attempt) which no pool claimed and which has no signature, once, by ascending id, and locks none.
///
/// # Errors
///
/// [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn unsigned(unit: &mut Transaction, org: &str) -> Result<Vec<CardId>, Failure> {
    let ids = sqlx::query_scalar!(
        "SELECT DISTINCT card FROM attempts
        WHERE org = $1 AND runner IS NULL AND signature IS NULL
        ORDER BY card",
        org
    )
    .fetch_all(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(ids.into_iter().map(CardId::from_uuid).collect())
}

/// Writes in `unit`, beside the work order of `attempt` that the organisation `org` keeps, the signature of `signed` and the key that made it, where that order is the text of `signed`, byte for byte.
///
/// # Errors
///
/// [`Failure::Misused`] where the store keeps no such attempt of that text; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn keep_signature(
    unit: &mut Transaction,
    org: &str,
    attempt: AttemptRef,
    signed: &SignedOrder,
) -> Result<(), Failure> {
    let kept = sqlx::query!(
        "UPDATE attempts SET signed_by = $6, signature = $7
        WHERE org = $1 AND card = $2 AND turn = $3 AND attempt = $4 AND work_order::text = $5",
        org,
        attempt.card.as_uuid(),
        i64::from(attempt.turn.get().get()),
        i64::from(attempt.attempt.get().get()),
        signed.text,
        signed.key,
        signed.signature
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    if kept.rows_affected() == 0 {
        return Err(Failure::Misused(
            "`keep_signature` came for an attempt that the store does not keep with the work order that was signed.",
        ));
    }
    Ok(())
}
