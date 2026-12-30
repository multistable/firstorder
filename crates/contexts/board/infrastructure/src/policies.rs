// SPDX-License-Identifier: Apache-2.0
//! How a unit locks its organisation's policy, keeps one with the boards that it names, and reads the last one that the organisation kept; and, in `objects`, what it keeps of an object beside it.

mod objects;

use std::collections::{BTreeMap, BTreeSet};

use board_ports::{Failure, KeptPolicy};
use pg::{Failure as Postgres, Transaction};
use wire::board::PolicyNumber;
use wire::policy::Policy;

use crate::failures::{numbered, of};
use crate::keys;
use crate::lines::number;
use crate::steps::{self, POLICY};

pub(crate) use objects::{keep_object, last_with, last_with_all};

/// Locks the policy of the organisation `org`, as the port's `lock_policy` says, by a lock of the unit's own named by the hash of the organisation's id and the word `policy`. What a unit reads after it, it reads in a later statement, so one that waited for the lock reads what the unit before it kept.
///
/// # Errors
///
/// [`Failure::Misused`] after another lock of the unit, or after the time was read; [`Failure::Busy`] where the lock was not given in time; [`Failure::Lost`] as anywhere.
pub(crate) async fn lock(mut unit: Transaction, org: &str) -> Result<Transaction, Failure> {
    unit.take(POLICY, &[]).map_err(|_| {
        Failure::Misused(
            "`lock_policy` came after another lock of the unit, or after the time was read.",
        )
    })?;
    keys::lock(&mut unit, &steps::policy(org)).await?;
    Ok(unit)
}

/// Takes the step of a write under the policy's lock, which `unit` holds and after which it has locked nothing.
///
/// # Errors
///
/// [`Postgres::OutOfOrder`] where the unit does not hold the policy's lock, or took another step after it.
fn kept_under_the_lock(unit: &mut Transaction) -> Result<(), Postgres> {
    if !unit.taken(POLICY, &[]) {
        return Err(Postgres::OutOfOrder);
    }
    unit.take(POLICY, &[])
}

/// Keeps a policy of the organisation `org`, its files' texts each under its file's name, as the port's `keep_policy` says, and returns its number, which counts the organisation's own policies from 1.
///
/// Its number is read in the statement that keeps it, under the policy's lock, so that no other unit that takes the lock keeps one of the same number.
///
/// # Errors
///
/// [`Failure::Misused`] without the policy's lock, after a lock that comes after it, after the time was read, or where the files do not read as a policy; [`Failure::Busy`] where a writer that took no lock kept a policy of the number first, and as anywhere; [`Failure::Lost`] as anywhere.
pub(crate) async fn keep(
    mut unit: Transaction,
    org: &str,
    files: &BTreeMap<String, String>,
) -> Result<(Transaction, PolicyNumber), Failure> {
    kept_under_the_lock(&mut unit).map_err(|_| {
        Failure::Misused(
            "`keep_policy` came without the policy's lock, after a lock that comes after it, or after the time was read.",
        )
    })?;
    let policy = Policy::read(files).map_err(|_| {
        Failure::Misused("`keep_policy` was given files that do not read as a policy.")
    })?;
    let text = serde_json::to_string(files)
        .map_err(|_| Failure::Corrupt("A policy's files do not write.".to_owned()))?;
    let kept = sqlx::query_scalar!(
        r#"INSERT INTO policies (org, number, files)
        SELECT $1, coalesce(max(number), 0) + 1, $2 FROM policies WHERE org = $1
        RETURNING number"#,
        org,
        text
    )
    .fetch_one(unit.connection())
    .await
    .map_err(|error| numbered(&error))?;
    let boards: BTreeSet<&str> = policy
        .boards
        .board
        .iter()
        .map(|board| board.id.as_str())
        .collect();
    for board in boards {
        sqlx::query!(
            "INSERT INTO boards (org, id, next_number) VALUES ($1, $2, 1)
            ON CONFLICT (org, id) DO NOTHING",
            org,
            board
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
    }
    let kept = number(kept)
        .map(PolicyNumber::new)
        .ok_or_else(|| past(kept))?;
    Ok((unit, kept))
}

/// Returns the last policy that the organisation `org` kept, as the port's `policy` says. None where it kept none.
///
/// # Errors
///
/// [`Failure::Corrupt`] where its number or its files do not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn last(
    mut unit: Transaction,
    org: &str,
) -> Result<(Transaction, Option<KeptPolicy>), Failure> {
    let Some(kept) = sqlx::query!(
        "SELECT number, files FROM policies WHERE org = $1 ORDER BY number DESC LIMIT 1",
        org
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?
    else {
        return Ok((unit, None));
    };
    let policy = read_policy(kept.number, &kept.files)?;
    Ok((unit, Some(policy)))
}

/// Returns the policy that a row keeps as the number `kept` and the text `files` of its files.
///
/// # Errors
///
/// [`Failure::Corrupt`] where either does not read.
fn read_policy(kept: i64, files: &str) -> Result<KeptPolicy, Failure> {
    let files = serde_json::from_str(files)
        .map_err(|_| Failure::Corrupt(format!("The files of the policy {kept} do not read.")))?;
    let number = number(kept)
        .map(PolicyNumber::new)
        .ok_or_else(|| past(kept))?;
    Ok(KeptPolicy { number, files })
}

/// Says that a policy's number is past its bound.
fn past(kept: i64) -> Failure {
    Failure::Corrupt(format!(
        "A policy's number is {kept}, which is no number from 1 to {}.",
        u32::MAX
    ))
}
