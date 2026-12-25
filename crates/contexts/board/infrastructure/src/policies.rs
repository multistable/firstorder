// SPDX-License-Identifier: Apache-2.0
//! How a unit keeps a policy of its organisation, with the boards that it names, and reads the last one that the organisation kept.

use std::collections::{BTreeMap, BTreeSet};

use board_ports::{Failure, KeptPolicy};
use pg::Transaction;
use wire::board::PolicyNumber;
use wire::policy::Policy;

use crate::failures::{POLICY_NUMBER, of, raced_on};
use crate::lines::number;
use crate::steps::POLICY;

/// Keeps a policy of the organisation `org`, its files' texts each under its file's name, as the port's `keep_policy` says, and returns its number, which counts the organisation's own policies from 1.
///
/// Its number is read from the organisation's policies that the unit sees, in the statement that keeps it: of two units that keep a policy at once, the second waits on the first's number and then meets it, so that a policy is kept only on the last one that its keeper saw.
///
/// # Errors
///
/// [`Failure::Misused`] after a lock of the unit, or where the files do not read as a policy; [`Failure::Raced`] where another unit kept a policy first; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn keep(
    mut unit: Transaction,
    org: &str,
    files: &BTreeMap<String, String>,
) -> Result<(Transaction, PolicyNumber), Failure> {
    unit.take(POLICY, &[])
        .map_err(|_| Failure::Misused("`keep_policy` came after a lock of the unit."))?;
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
    .map_err(|error| raced_on(pg::Failure::of(&error), Some(POLICY_NUMBER)))?;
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
    let files = serde_json::from_str(&kept.files).map_err(|_| {
        Failure::Corrupt(format!(
            "The files of the policy {} do not read.",
            kept.number
        ))
    })?;
    let number = number(kept.number)
        .map(PolicyNumber::new)
        .ok_or_else(|| past(kept.number))?;
    Ok((unit, Some(KeptPolicy { number, files })))
}

/// Says that a policy's number is past its bound.
fn past(kept: i64) -> Failure {
    Failure::Corrupt(format!(
        "A policy's number is {kept}, which is no number from 1 to {}.",
        u32::MAX
    ))
}
