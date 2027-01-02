// SPDX-License-Identifier: Apache-2.0
//! The statements of the pools' side that read and claim attempts, each but [`could_claim`] in a unit of the board's store of the organisation: [`PostgresPools`](crate::PostgresPools) calls them, once it has checked that the unit is its organisation's.

use flow_domain::{ClaimedAttempt, Listing, Slots};
use flow_ports::{ClaimedOrder, Failure, Queue};
use pg::{Bound, Transaction};
use serde_json::Value;
use uuid::Uuid;
use wire::flow::{AttemptRef, RunnerId, SignedOrder};
use wire::object::Id;
use wire::{Open, Time};

use crate::attempts::{Row, as_kept, named, tied};
use crate::columns::{queued, time, written};
use crate::failures::{of, read};
use crate::steps::{CLAIMS, POOL};

/// Takes the step of the lock of what the pool `id` of the organisation `org` claimed in `unit`, locks each such attempt until the unit ends, and returns them, by their card and then their turn.
///
/// # Errors
///
/// [`Failure::Misused`] where the unit has not locked that pool, or the step comes out of the unit's order; [`Failure::Corrupt`] where a row does not read; [`Failure::Busy`] where Postgres ends the unit to break a deadlock, and as anywhere; [`Failure::Lost`] as anywhere.
pub(crate) async fn lock_claims(
    unit: &mut Transaction,
    org: &str,
    id: &Id,
) -> Result<Vec<ClaimedAttempt>, Failure> {
    if !unit.taken(POOL, id.as_str().as_bytes()) {
        return Err(Failure::Misused(
            "`lock_claims` came in a unit that has not locked the pool.",
        ));
    }
    step(unit, id)?;
    let rows = sqlx::query!(
        r#"SELECT card, turn, attempt, kind, listed, lapsed_at IS NOT NULL AS "lapsed!",
            started_at IS NOT NULL AS "started!",
            (extract(epoch FROM heard_at) * 1000000)::bigint AS heard,
            (extract(epoch FROM stopped_at) * 1000000)::bigint AS stopped, spend
        FROM attempts WHERE org = $1 AND pool = $2 AND runner IS NOT NULL
        ORDER BY card, turn FOR UPDATE"#,
        org,
        id.as_str()
    )
    .fetch_all(unit.connection())
    .await
    .map_err(|error| tied(&error))?;
    let mut claimed = Vec::new();
    for row in rows {
        let attempt = named(row.card, row.turn, row.attempt)?;
        unit.hold(CLAIMS, &key(id, attempt));
        // The statement reads no row but one that the pool claimed.
        let says = Row {
            claimed: true,
            lapsed: row.lapsed,
            started: row.started,
            heard: row.heard,
            stopped: row.stopped,
            spend: row.spend,
        };
        claimed.push(ClaimedAttempt {
            kept: as_kept(attempt, says)?,
            kind: serde_json::from_value(Value::String(row.kind))
                .map_err(|error| Failure::Corrupt(error.to_string()))?,
            listing: if row.listed {
                Listing::Listed
            } else {
                Listing::Unlisted
            },
        });
    }
    Ok(claimed)
}

/// Reads in `unit` the offers (of an attempt) that wait for the pool `id` of the organisation `org`, each with what it is ordered by, and the clock, and locks none. One that its engine has not signed is not found.
///
/// # Errors
///
/// [`Failure::Misused`] where the unit has not locked the pool's claimed attempts; [`Failure::Corrupt`] where a row does not read, or the clock reads past what a time holds; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn queue(unit: &mut Transaction, org: &str, id: &Id) -> Result<Queue, Failure> {
    locked(
        unit,
        id,
        "`queue` came in a unit that has not locked the pool's claimed attempts.",
    )?;
    // The unit's own time comes after the lock of the organisation's row, so this leaves it
    // unread.
    let at = time(unit.clock().await.map_err(read)?)?;
    let rows = sqlx::query!(
        r#"SELECT card, turn, attempt, priority,
            (extract(epoch FROM coalesce(asked_at, offered_at)) * 1000000)::bigint AS "asked!"
        FROM attempts
        WHERE org = $1 AND pool = $2 AND runner IS NULL AND signature IS NOT NULL
        ORDER BY card, turn"#,
        org,
        id.as_str()
    )
    .fetch_all(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    let mut offers = Vec::new();
    for row in rows {
        let attempt = named(row.card, row.turn, row.attempt)?;
        offers.push((attempt, queued(row.priority, row.asked)?));
    }
    Ok(Queue { offers, at })
}

/// Locks in `unit`, until it ends, those of `order`, offers (of an attempt) that wait for the pool `id` of the organisation `org`, that come first in it, of each kind of session no more than `free` has slots, and returns them. One that another unit has locked, that waits no more or that its engine has not signed is passed over, for the next in the order.
///
/// # Errors
///
/// [`Failure::Misused`] where the unit has not locked the pool's claimed attempts, or that step, taken again, comes out of the unit's order; [`Failure::Corrupt`] where a row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn lock_offers(
    unit: &mut Transaction,
    org: &str,
    id: &Id,
    free: Slots,
    order: &[AttemptRef],
) -> Result<Vec<AttemptRef>, Failure> {
    locked(
        unit,
        id,
        "`lock_offers` came in a unit that has not locked the pool's claimed attempts.",
    )?;
    step(unit, id)?;
    let (cards, turns, numbers) = by_column(order);
    let mut offered = Vec::new();
    for (kind, slots) in free.by_kind() {
        if slots == 0 {
            continue;
        }
        let rows = sqlx::query!(
            "SELECT attempts.card, attempts.turn, attempts.attempt
            FROM unnest($4::uuid[], $5::bigint[], $6::bigint[]) WITH ORDINALITY AS named (card, turn, attempt, place)
            JOIN attempts ON attempts.card = named.card AND attempts.turn = named.turn AND attempts.attempt = named.attempt
            WHERE attempts.org = $1 AND attempts.pool = $2 AND attempts.kind = $3
                AND attempts.runner IS NULL AND attempts.signature IS NOT NULL
            ORDER BY named.place LIMIT $7 FOR UPDATE OF attempts SKIP LOCKED",
            org,
            id.as_str(),
            Open::Known(kind).to_string(),
            &cards,
            &turns,
            &numbers,
            i64::from(slots)
        )
        .fetch_all(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        for row in rows {
            let attempt = named(row.card, row.turn, row.attempt)?;
            unit.hold(CLAIMS, &key(id, attempt));
            offered.push(attempt);
        }
    }
    Ok(offered)
}

/// Writes in `unit` that the pool `id` of the organisation `org` was handed `attempt` at `at`, claimed through `runner` where no runner (of a pool) had claimed it, and returns its work order, with its engine's signature where it has one. It waits for no other unit: the unit locked the row before, by [`lock_claims`] or [`lock_offers`].
///
/// # Errors
///
/// [`Failure::Misused`] where the unit has not locked the pool's claimed attempts, where it has not locked `attempt` as one that the pool claimed or that waits for it, as of one that the store does not keep so or that another unit has locked, or where `at` is before the least time that the store keeps; [`Failure::Corrupt`] where the work order does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn keep_claim(
    unit: &mut Transaction,
    org: &str,
    id: &Id,
    attempt: AttemptRef,
    runner: &RunnerId,
    at: Time,
) -> Result<ClaimedOrder, Failure> {
    locked(
        unit,
        id,
        "`keep_claim` came in a unit that has not locked the pool's claimed attempts.",
    )?;
    // The statement below locks a row that is free, so an offer that the unit never locked is
    // refused before it: its lock would come late, after the organisation's row's.
    if !unit.holds(CLAIMS, &key(id, attempt)) {
        return Err(Failure::Misused(
            "`keep_claim` came for an attempt that the unit has not locked, as one that the pool claimed or as an offer that waits for it.",
        ));
    }
    let at = written(at)?;
    let claimed = sqlx::query!(
        r#"UPDATE attempts
        SET runner = coalesce(runner, $6),
            heard_at = timestamptz 'epoch' + $7::bigint * interval '1 second' + $8::bigint * interval '1 microsecond'
        WHERE org = $1 AND (card, turn) = (
            SELECT card, turn FROM attempts
            WHERE org = $1 AND pool = $2 AND card = $3 AND turn = $4 AND attempt = $5
            FOR UPDATE SKIP LOCKED
        )
        RETURNING work_order::text AS "text!", signed_by, signature"#,
        org,
        id.as_str(),
        attempt.card.as_uuid(),
        i64::from(attempt.turn.get().get()),
        i64::from(attempt.attempt.get().get()),
        runner.as_str(),
        at.seconds,
        at.micros
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    let claimed = claimed.ok_or(Failure::Misused(
        "`keep_claim` came for an attempt that the unit locked and the store no longer keeps.",
    ))?;
    let order = serde_json::from_str(&claimed.text).map_err(|_| {
        Failure::Corrupt(format!(
            "An attempt of the card `{}` keeps a work order that is no object.",
            attempt.card
        ))
    })?;
    let by = claimed.signed_by.zip(claimed.signature);
    let signed = by.map(|(key, signature)| SignedOrder {
        text: claimed.text,
        key,
        signature,
    });
    Ok(ClaimedOrder { order, signed })
}

/// Writes in `unit` that each of `attempts`, which the pool `id` of the organisation `org` claimed, is listed, and that its claim was last heard of at `at`.
///
/// # Errors
///
/// [`Failure::Misused`] where the unit has not locked the pool's claimed attempts, where one of `attempts` is none that the pool claimed, or is given twice, or where `at` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn keep_listed(
    unit: &mut Transaction,
    org: &str,
    id: &Id,
    attempts: &[AttemptRef],
    at: Time,
) -> Result<(), Failure> {
    locked(
        unit,
        id,
        "`keep_listed` came in a unit that has not locked the pool's claimed attempts.",
    )?;
    let at = written(at)?;
    let (cards, turns, numbers) = by_column(attempts);
    let listed = sqlx::query!(
        "UPDATE attempts
        SET listed = true,
            heard_at = timestamptz 'epoch' + $6::bigint * interval '1 second' + $7::bigint * interval '1 microsecond'
        FROM unnest($3::uuid[], $4::bigint[], $5::bigint[]) AS named (card, turn, attempt)
        WHERE attempts.org = $1 AND attempts.pool = $2 AND attempts.runner IS NOT NULL
            AND attempts.card = named.card AND attempts.turn = named.turn AND attempts.attempt = named.attempt",
        org,
        id.as_str(),
        &cards,
        &turns,
        &numbers,
        at.seconds,
        at.micros
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    if usize::try_from(listed.rows_affected()) != Ok(attempts.len()) {
        return Err(Failure::Misused(
            "`keep_listed` came for an attempt that the pool has not claimed, or for one twice.",
        ));
    }
    Ok(())
}

/// Answers whether the pool `id` of the organisation that `database` is bound to could claim an offer (of an attempt) now, as the port's `could_claim` says, in a transaction of its own, bound to that organisation. The slots that are free are the domain's to say, of a unit that locked them; this counts them to tell whether such a unit is worth its locks.
///
/// # Errors
///
/// [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn could_claim(database: &Bound, id: &Id) -> Result<bool, Failure> {
    // An offer of a kind that this program does not know is one that no claim of it finds.
    let kinds = Slots::default()
        .by_kind()
        .map(|(kind, _)| Open::Known(kind).to_string());
    let mut reading = database.begin().await.map_err(read)?;
    let could = sqlx::query_scalar!(
        r#"SELECT EXISTS (
            SELECT FROM pools
            JOIN attempts AS offered ON offered.org = pools.org AND offered.pool = pools.id
            WHERE pools.org = $1 AND pools.id = $2 AND offered.runner IS NULL
                AND offered.signature IS NOT NULL AND offered.kind = ANY($3)
                AND (pools.slots ->> offered.kind)::int > (
                    SELECT count(*) FROM attempts AS held
                    WHERE held.org = $1 AND held.pool = $2 AND held.kind = offered.kind
                        AND held.runner IS NOT NULL
                )
                AND NOT EXISTS (
                    SELECT FROM organisation_flow WHERE org = $1 AND paused_since IS NOT NULL
                )
        ) AS "could!""#,
        database.key().as_str(),
        id.as_str(),
        &kinds[..]
    )
    .fetch_one(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    reading.finish().await.map_err(read)?;
    Ok(could)
}

/// Takes the step of the lock of what the pool `id` claimed, and of the offers that it is to claim, in `unit`: once for each of the two calls that lock them.
///
/// # Errors
///
/// [`Failure::Misused`] where the step comes out of the unit's order.
fn step(unit: &mut Transaction, id: &Id) -> Result<(), Failure> {
    unit.take(CLAIMS, id.as_str().as_bytes()).map_err(|_| {
        Failure::Misused(
            "The lock of a pool's claimed attempts, or of its offers, came after a lock or a time that comes after it.",
        )
    })
}

/// Returns the cards, the turns and the numbers of `attempts`, each in their order, as a statement takes a list of attempts.
fn by_column(attempts: &[AttemptRef]) -> (Vec<Uuid>, Vec<i64>, Vec<i64>) {
    let columns = attempts.iter().map(|one| {
        let (turn, number) = (one.turn.get().get(), one.attempt.get().get());
        (one.card.as_uuid(), i64::from(turn), i64::from(number))
    });
    columns.collect()
}

/// Returns the key by which a unit notes that it locked `attempt` for the pool `id`: the attempt's card, its turn and its number, each of one length, and then the pool's id.
fn key(id: &Id, attempt: AttemptRef) -> Vec<u8> {
    let (turn, number) = (attempt.turn.get().get(), attempt.attempt.get().get());
    [
        attempt.card.as_uuid().as_bytes().as_slice(),
        &turn.to_be_bytes(),
        &number.to_be_bytes(),
        id.as_str().as_bytes(),
    ]
    .concat()
}

/// Answers whether `unit` has locked what the pool `id` claimed, and [`Failure::Misused`] with `misused` where it has not.
fn locked(unit: &Transaction, id: &Id, misused: &'static str) -> Result<(), Failure> {
    if unit.taken(CLAIMS, id.as_str().as_bytes()) {
        return Ok(());
    }
    Err(Failure::Misused(misused))
}
