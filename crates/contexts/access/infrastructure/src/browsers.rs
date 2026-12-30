// SPDX-License-Identifier: Apache-2.0
//! The statements of the browsers' sign-ins, which the store runs in a unit that it has seen is its organisation's, or, to find one, outside any unit: a sign-in kept; its last use renewed, and whose it is, each by the database's clock; and one ended, or each of a member's.

use access_domain::sign_in::{Digest, SignIn};
use access_ports::Failure;
use pg::Transaction;
use wire::board::ActorId;

use crate::failures::{of, read};

/// Keeps `sign_in` in the organisation `key`, made and last used at the unit's time.
///
/// # Errors
///
/// The failure of a statement, which refuses a sign-in of whoever is no member, and one whose secret the organisation keeps already.
pub(crate) async fn keep(
    unit: &mut Transaction,
    key: &str,
    sign_in: &SignIn,
) -> Result<(), Failure> {
    let made = unit.time().await.map_err(read)?;
    let secret = sign_in.secret();
    sqlx::query!(
        "INSERT INTO sign_ins (org, secret, member, made, used) VALUES (
            $1::text, $2, $3,
            timestamptz 'epoch' + $4::bigint * interval '1 microsecond',
            timestamptz 'epoch' + $4::bigint * interval '1 microsecond'
        )",
        key,
        secret.bytes().as_slice(),
        sign_in.member().as_uuid(),
        made
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(())
}

/// Keeps the use that a read makes of the sign-in of `secret` in the organisation `key`, by the database's clock, where the last one that is kept is [`SignIn::RENEWED_AFTER`] seconds old or more, and the sign-in has not ended: so that of two reads at once one writes, and no read brings back a sign-in that ended.
///
/// # Errors
///
/// The failure of the statement.
pub(crate) async fn renew(
    reading: &mut Transaction,
    key: &str,
    secret: Digest,
) -> Result<(), Failure> {
    sqlx::query!(
        "UPDATE sign_ins SET used = clock_timestamp()
        WHERE org = $1::text AND secret = $2
        AND used <= clock_timestamp() - $3::bigint * interval '1 second'
        AND used > clock_timestamp() - $4::bigint * interval '1 second'
        AND made > clock_timestamp() - $5::bigint * interval '1 second'",
        key,
        secret.bytes().as_slice(),
        i64::from(SignIn::RENEWED_AFTER),
        i64::from(SignIn::LASTS_UNUSED),
        i64::from(SignIn::LASTS)
    )
    .execute(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(())
}

/// Returns whose the sign-in of `secret` is in the organisation `key`, by the database's clock; none where the organisation keeps no such sign-in or was removed, and where the sign-in has ended, unused for too long or made too long ago.
///
/// # Errors
///
/// The failure of the statement.
pub(crate) async fn found(
    reading: &mut Transaction,
    key: &str,
    secret: Digest,
) -> Result<Option<ActorId>, Failure> {
    let member = sqlx::query_scalar!(
        "SELECT sign_ins.member FROM sign_ins
        JOIN organisations ON organisations.id = sign_ins.org
        WHERE sign_ins.org = $1::text AND sign_ins.secret = $2
        AND organisations.removed IS NULL
        AND sign_ins.used > clock_timestamp() - $3::bigint * interval '1 second'
        AND sign_ins.made > clock_timestamp() - $4::bigint * interval '1 second'",
        key,
        secret.bytes().as_slice(),
        i64::from(SignIn::LASTS_UNUSED),
        i64::from(SignIn::LASTS)
    )
    .fetch_optional(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(member.map(ActorId::from_uuid))
}

/// Ends the sign-in of `secret` in the organisation `key`, where it keeps one.
///
/// # Errors
///
/// The failure of the statement.
pub(crate) async fn end(unit: &mut Transaction, key: &str, secret: Digest) -> Result<(), Failure> {
    sqlx::query!(
        "DELETE FROM sign_ins WHERE org = $1::text AND secret = $2",
        key,
        secret.bytes().as_slice()
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(())
}

/// Ends each sign-in of `member` in the organisation `key`.
///
/// # Errors
///
/// The failure of the statement.
pub(crate) async fn end_each(
    unit: &mut Transaction,
    key: &str,
    member: ActorId,
) -> Result<(), Failure> {
    sqlx::query!(
        "DELETE FROM sign_ins WHERE org = $1::text AND member = $2",
        key,
        member.as_uuid()
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(())
}
