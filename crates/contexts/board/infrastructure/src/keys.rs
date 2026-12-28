// SPDX-License-Identifier: Apache-2.0
//! A command's key: its lock, which comes before a unit's boards' and cards', and the receipt that a unit keeps under it, after all of its lines.

use board_ports::{Failure, KeptReceipt};
use pg::Transaction;
use uuid::Uuid;
use wire::Open;
use wire::board::{ActorId, CardId, Command, CommandKey, Receipt};

use crate::failures::{of, read};
use crate::lines::time;
use crate::steps::{self, KEY, RECEIPT, TIME};

/// Takes the lock of the unit's own that is named by the hash of `name`, which Postgres holds until the unit ends, and which needs no row and no right on a table. The policy's lock is taken by it too.
///
/// # Errors
///
/// [`Failure::Busy`] where the lock was not given in time; [`Failure::Lost`] as anywhere.
pub(crate) async fn lock(unit: &mut Transaction, name: &str) -> Result<(), Failure> {
    sqlx::query!(
        "SELECT FROM pg_advisory_xact_lock(hashtextextended($1, 0))",
        name
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(())
}

/// Locks `actor`'s `key` in the organisation `org`, as the port's `receipt` says, by a lock of the unit's own named by the hash of the three, and returns what an earlier unit of the organisation kept under it. Two triples of one hash take turns as one key would, and neither reads the other's row.
///
/// # Errors
///
/// [`Failure::Misused`] after a board's or a card's lock, after the time was read, or for a second key; [`Failure::Busy`] where the lock was not given in time; [`Failure::Corrupt`] where what the key holds does not read; [`Failure::Lost`] as anywhere.
pub(crate) async fn receipt(
    mut unit: Transaction,
    org: &str,
    actor: ActorId,
    key: &CommandKey,
) -> Result<(Transaction, Option<KeptReceipt>), Failure> {
    let step = steps::key(org, actor, key);
    unit.take(KEY, &[])
        .and_then(|()| unit.take(KEY, step.as_bytes()))
        .map_err(|_| {
            Failure::Misused(
                "`receipt` came after a board's or a card's lock, after the time was read, or after another key.",
            )
        })?;
    let actor = actor.as_uuid();
    lock(&mut unit, &step).await?;
    // The row is read in a statement after the lock's, so that a unit that waited for the
    // lock reads what the unit before it kept.
    let kept = sqlx::query!(
        r#"SELECT card, command, receipt, (extract(epoch FROM at) * 1000000)::bigint AS "at!"
        FROM keys WHERE org = $1 AND actor = $2 AND key = $3"#,
        org,
        actor,
        key.as_str()
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    let Some(kept) = kept else {
        return Ok((unit, None));
    };
    let unreadable = || {
        Failure::Corrupt(format!(
            "What the key `{key}` of the actor `{actor}` holds does not read as a command and its receipt."
        ))
    };
    let command: Open<Command> = serde_json::from_str(&kept.command).map_err(|_| unreadable())?;
    let receipt: Receipt = serde_json::from_str(&kept.receipt).map_err(|_| unreadable())?;
    let at = time(kept.at)?;
    Ok((
        unit,
        Some(KeptReceipt {
            card: CardId::from_uuid(kept.card),
            command,
            receipt,
            at,
        }),
    ))
}

/// Keeps `receipt` under `actor`'s `key` in the organisation `org`, with `card`, `command` and the unit's time, as the port's `keep_receipt` says.
///
/// # Errors
///
/// [`Failure::Misused`] where the unit has not locked the key, before the time was read, a second time, or where the key holds a receipt already; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn keep(
    mut unit: Transaction,
    org: &str,
    actor: ActorId,
    key: &CommandKey,
    card: CardId,
    command: &Command,
    receipt: &Receipt,
) -> Result<Transaction, Failure> {
    if !unit.taken(KEY, steps::key(org, actor, key).as_bytes()) {
        return Err(Failure::Misused(
            "`keep_receipt` came for a key that the unit has not locked by `receipt`.",
        ));
    }
    if !unit.taken(TIME, &[]) {
        return Err(Failure::Misused(
            "`keep_receipt` came before the time was read.",
        ));
    }
    // A second call finds the row that the first kept, below.
    unit.take(RECEIPT, &[]).map_err(|_| {
        Failure::Misused("`keep_receipt` came after a step that the unit takes after its receipt.")
    })?;
    let micros = unit.time().await.map_err(read)?;
    let command = serde_json::to_string(command).map_err(|_| {
        Failure::Corrupt(format!("The command under the key `{key}` does not write."))
    })?;
    let receipt = serde_json::to_string(receipt)
        .map_err(|_| Failure::Corrupt(format!("The receipt of the key `{key}` does not write.")))?;
    let actor: Uuid = actor.as_uuid();
    let card: Uuid = card.as_uuid();
    let kept = sqlx::query_scalar!(
        r#"INSERT INTO keys (org, actor, key, card, command, receipt, at)
        VALUES ($1, $2, $3, $4, $5, $6, timestamptz 'epoch' + $7::bigint * interval '1 microsecond')
        ON CONFLICT (org, actor, key) DO NOTHING
        RETURNING true AS "kept!""#,
        org,
        actor,
        key.as_str(),
        card,
        command,
        receipt,
        micros
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    if kept.is_none() {
        return Err(Failure::Misused(
            "`keep_receipt` came for a key that holds a receipt already: one that `receipt` read, or that the unit kept.",
        ));
    }
    Ok(unit)
}
