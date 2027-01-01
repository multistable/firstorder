// SPDX-License-Identifier: Apache-2.0
//! The statements of the attempts' side that read where an offer (of an attempt) goes, read one back whole, read which cards have one that no engine signed and keep its engine's signature, each in a unit of the board's store of the organisation: [`PostgresAttempts`](crate::PostgresAttempts) calls them, once it has checked that the unit is its organisation's.

use flow_domain::Slots;
use flow_ports::{Failure, KeptOffer, OfferTo};
use pg::Transaction;
use wire::board::CardId;
use wire::flow::{AttemptRef, SignedOrder};
use wire::object::Id;

use crate::columns::{slots, time};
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
            (extract(epoch FROM offered_at) * 1000000)::bigint AS "offered!"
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
