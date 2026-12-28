// SPDX-License-Identifier: Apache-2.0
//! The statements of the grants, which the store runs in a unit that it has seen is its organisation's: the grants' lock, a member's grants and one grant by its id, read, and a grant kept and revoked, each a row added and none changed; and every member's grants, which it reads outside any unit.

use access_ports::{Failure, FoundGrant};
use pg::Transaction;
use uuid::Uuid;
use wire::Open;
use wire::access::{At, GrantGiven, GrantId, RoleId, To};
use wire::board::{ActorId, BoardId};

use crate::failures::{of, read};

/// The rank of the grants' lock among a unit's steps: after the board's cards and before the tokens' lock. It has no key: the unit's organisation names it.
const GRANTS: u16 = 600;

/// Locks the grants of the organisation `key` until `unit` ends.
///
/// # Errors
///
/// [`Failure::Misused`] where `unit` has taken a lock that comes after the grants'; and the failure of the statement.
pub(crate) async fn lock(unit: &mut Transaction, key: &str) -> Result<(), Failure> {
    unit.take(GRANTS, &[]).map_err(|_| {
        Failure::Misused("`lock_grants` came after a lock that comes after the grants'.")
    })?;
    sqlx::query!(
        "SELECT FROM pg_advisory_xact_lock(hashtextextended('access grants ' || $1::text, 0))",
        key
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(())
}

/// Returns the grants of `member` in the organisation `key` that are not revoked, in the order that they were given in, then of their ids.
///
/// # Errors
///
/// [`Failure::Corrupt`] where a row does not read; and the failure of the statement.
pub(crate) async fn live_of(
    unit: &mut Transaction,
    key: &str,
    member: ActorId,
) -> Result<Vec<GrantGiven>, Failure> {
    let rows = sqlx::query_as!(
        Row,
        "SELECT id, member, role, board FROM grants
        WHERE org = $1::text AND member = $2 AND NOT EXISTS (
            SELECT FROM revocations
            WHERE revocations.org = $1::text AND revocations.id = grants.id
        )
        ORDER BY since, id",
        key,
        member.as_uuid()
    )
    .fetch_all(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    rows.into_iter().map(given).collect()
}

/// Returns every member's grants in the organisation `key` that are not revoked, in the order of [`live_of`], as `reading` reads them.
///
/// # Errors
///
/// [`Failure::Corrupt`] where a row does not read; and the failure of the statement.
pub(crate) async fn live(reading: &mut Transaction, key: &str) -> Result<Vec<GrantGiven>, Failure> {
    let rows = sqlx::query_as!(
        Row,
        "SELECT id, member, role, board FROM grants
        WHERE org = $1::text AND NOT EXISTS (
            SELECT FROM revocations
            WHERE revocations.org = $1::text AND revocations.id = grants.id
        )
        ORDER BY since, id",
        key
    )
    .fetch_all(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    rows.into_iter().map(given).collect()
}

/// Returns what the organisation `key` keeps of the grant `id`.
///
/// # Errors
///
/// [`Failure::Corrupt`] where its row does not read; and the failure of the statement.
pub(crate) async fn found(
    unit: &mut Transaction,
    key: &str,
    id: GrantId,
) -> Result<FoundGrant, Failure> {
    let row = sqlx::query!(
        r#"SELECT member, role, board, EXISTS (
            SELECT FROM revocations WHERE org = $1::text AND id = $2
        ) AS "revoked!"
        FROM grants WHERE org = $1::text AND id = $2"#,
        key,
        id.as_uuid()
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    let Some(row) = row else {
        return Ok(FoundGrant::NotKept);
    };
    let grant = given(Row {
        id: id.as_uuid(),
        member: row.member,
        role: row.role,
        board: row.board,
    })?;
    Ok(if row.revoked {
        FoundGrant::Revoked(grant)
    } else {
        FoundGrant::Live(grant)
    })
}

/// Keeps `given` in the organisation `key`, given by the actor `by` at the time of `unit`.
///
/// # Errors
///
/// [`Failure::Misused`] where `unit` has not locked the grants; [`Failure::Corrupt`] where the program does not know whom `given` is to, or its place; and the failure of the statement, which refuses an id kept already, and an actor that is no member or that the store does not keep.
pub(crate) async fn keep(
    unit: &mut Transaction,
    key: &str,
    given: &GrantGiven,
    by: ActorId,
) -> Result<(), Failure> {
    if !unit.taken(GRANTS, &[]) {
        return Err(Failure::Misused(
            "`keep_grant` came in a unit that has not locked the grants by `lock_grants`.",
        ));
    }
    let id = given.grant;
    let member = match &given.to {
        Open::Known(To::Member(member)) => member,
        Open::Unknown(to) => {
            return Err(Failure::Corrupt(format!(
                "The grant {id} was to be kept for `{to}`, whom this program does not know."
            )));
        }
    };
    let board = match &given.at {
        Open::Known(At::Organisation) => None,
        Open::Known(At::Board(board)) => Some(board.as_str()),
        Open::Unknown(at) => {
            return Err(Failure::Corrupt(format!(
                "The grant {id} was to be kept at `{at}`, a place that this program does not know."
            )));
        }
    };
    let since = unit.time().await.map_err(read)?;
    sqlx::query!(
        "INSERT INTO grants (org, id, member, role, board, given_by, since) VALUES (
            $1::text, $2, $3, $4, $5, $6,
            timestamptz 'epoch' + $7::bigint * interval '1 microsecond'
        )",
        key,
        id.as_uuid(),
        member.as_uuid(),
        given.role.as_str(),
        board,
        by.as_uuid(),
        since
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(())
}

/// Keeps that the actor `by` revoked the grant `id` of the organisation `key` at the time of `unit`.
///
/// # Errors
///
/// [`Failure::Misused`] where `unit` has not locked the grants; and the failure of the statement, which refuses a grant that is not kept or is revoked already, and an actor that the store does not keep.
pub(crate) async fn revoke(
    unit: &mut Transaction,
    key: &str,
    id: GrantId,
    by: ActorId,
) -> Result<(), Failure> {
    if !unit.taken(GRANTS, &[]) {
        return Err(Failure::Misused(
            "`revoke_grant` came in a unit that has not locked the grants by `lock_grants`.",
        ));
    }
    let at = unit.time().await.map_err(read)?;
    sqlx::query!(
        "INSERT INTO revocations (org, id, revoked_by, at) VALUES (
            $1::text, $2, $3, timestamptz 'epoch' + $4::bigint * interval '1 microsecond'
        )",
        key,
        id.as_uuid(),
        by.as_uuid(),
        at
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(())
}

/// A grant's row, as the store reads it.
struct Row {
    /// The grant's id.
    id: Uuid,
    /// The actor of the member whom it gives a role.
    member: Uuid,
    /// The role's id.
    role: String,
    /// The board where it gives it, or none where it is the whole organisation's.
    board: Option<String>,
}

/// Returns the grant of `row`, as its line gave it.
///
/// # Errors
///
/// [`Failure::Corrupt`] where its role or its board is no id, which the store never writes.
fn given(row: Row) -> Result<GrantGiven, Failure> {
    let grant = GrantId::from_uuid(row.id);
    let role = RoleId::try_from(row.role).map_err(|refusal| {
        Failure::Corrupt(format!(
            "The role of the grant {grant} does not read: {refusal}"
        ))
    })?;
    let at = match row.board {
        None => At::Organisation,
        Some(board) => At::Board(BoardId::try_from(board).map_err(|refusal| {
            Failure::Corrupt(format!(
                "The board of the grant {grant} does not read: {refusal}"
            ))
        })?),
    };
    Ok(GrantGiven {
        grant,
        to: To::Member(ActorId::from_uuid(row.member)).into(),
        role,
        at: at.into(),
    })
}
