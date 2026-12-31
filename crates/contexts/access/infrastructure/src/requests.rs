// SPDX-License-Identifier: Apache-2.0
//! The statements of the requests to sign in, which the store runs in a unit that it has seen is its organisation's: a request kept, for an organisation that stands; those that have ended, taken away; and a request taken by its return, once.

use access_domain::sign_in::{Digest, Nonce, Request, Use, Verifier};
use access_ports::{Failure, Taken};
use jiff::Timestamp;
use pg::Transaction;

use crate::failures::{of, read};

/// Keeps `request` in the organisation `key`, and returns whether it did: none is kept for an organisation that the store does not keep, or that was removed.
///
/// # Errors
///
/// The failure of the statement, which refuses a request of a state that the organisation keeps already.
pub(crate) async fn keep(
    unit: &mut Transaction,
    key: &str,
    request: &Request,
) -> Result<bool, Failure> {
    let kept = sqlx::query!(
        "INSERT INTO sign_in_requests (org, state, secret, nonce, verifier, invitation, asked)
        SELECT
            id, $2::bytea, $3::bytea, $4::text, $5::text, $6::bytea,
            timestamptz 'epoch' + $7::bigint * interval '1 microsecond'
        FROM organisations WHERE id = $1::text AND removed IS NULL",
        key,
        request.state.bytes().as_slice(),
        request.secret.bytes().as_slice(),
        request.nonce.written(),
        request.verifier.written(),
        request
            .invitation
            .as_ref()
            .map(|code| code.bytes().as_slice()),
        Timestamp::from(request.asked).as_microsecond()
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(kept.rows_affected() == 1)
}

/// Takes away the requests of the organisation `key` that have ended by the unit's time, a hundred at the most, whether or not a return used them.
///
/// # Errors
///
/// The failure of the statement.
pub(crate) async fn take_ended(unit: &mut Transaction, key: &str) -> Result<(), Failure> {
    let now = unit.time().await.map_err(read)?;
    // A row that another unit holds is passed over, and goes the next time: so nobody who asks
    // waits for a return, and two who ask at once never wait for one another. A hundred at a
    // time takes away more than each asking brings, and nobody waits for all that a crowd left.
    // They are chosen once, as an array: what `IN` is given may be run again for another row,
    // and would then choose a hundred more.
    sqlx::query!(
        "DELETE FROM sign_in_requests WHERE org = $1::text AND state = ANY (ARRAY (
            SELECT state FROM sign_in_requests
            WHERE org = $1::text AND asked <= timestamptz 'epoch'
                + $2::bigint * interval '1 microsecond' - $3::bigint * interval '1 second'
            LIMIT 100
            FOR UPDATE SKIP LOCKED
        ))",
        key,
        now,
        i64::from(Request::LASTS)
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(())
}

/// Takes the request of the state `state` in the organisation `key` by a return that brings `secret`, and returns it with whether a return used it before; none where the organisation keeps no request of that state.
///
/// # Errors
///
/// [`Failure::Corrupt`] where the row does not read; and the failure of the statement.
pub(crate) async fn take(
    unit: &mut Transaction,
    key: &str,
    state: Digest,
    secret: Option<Digest>,
) -> Result<Option<Taken>, Failure> {
    // One statement counts the return and answers whether it is the first, so that of two at
    // once the second waits for the row, and counts from what the first left. A return with
    // another secret, or with none, counts for nothing, and is answered all the same.
    let row = sqlx::query_as!(
        Row,
        r#"UPDATE sign_in_requests
        SET returns = returns + coalesce((secret = $3)::integer, 0)
        WHERE org = $1::text AND state = $2
        RETURNING secret, nonce, verifier, invitation,
            (extract(epoch FROM asked) * 1000000)::bigint AS "asked!",
            returns <= 1 AS "unused!""#,
        key,
        state.bytes().as_slice(),
        secret.as_ref().map(|secret| secret.bytes().as_slice())
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    let Some(row) = row else {
        return Ok(None);
    };
    let used = if row.unused { Use::Unused } else { Use::Used };
    let request = row.request(key, state).ok_or_else(|| {
        Failure::Corrupt("What is kept of a request to sign in does not read as one.".to_owned())
    })?;
    Ok(Some((request, used)))
}

/// A request's row, as its taking finds it.
struct Row {
    /// The digest of the browser's secret.
    secret: Vec<u8>,
    /// The nonce, whole.
    nonce: String,
    /// The verifier, whole.
    verifier: String,
    /// The digest of the invitation's code that was shown, where one was.
    invitation: Option<Vec<u8>>,
    /// When it was asked, in microseconds since the Unix epoch.
    asked: i64,
    /// Whether no return that brought its secret came before this one.
    unused: bool,
}

impl Row {
    /// Returns the request of the state `state` in the organisation `key` that the row says; none where a value does not read.
    fn request(self, key: &str, state: Digest) -> Option<Request> {
        let digest = |bytes: Vec<u8>| bytes.try_into().ok().map(Digest::kept);
        let invitation = match self.invitation {
            Some(code) => Some(digest(code)?),
            None => None,
        };
        Some(Request {
            organisation: key.parse().ok()?,
            state,
            secret: digest(self.secret)?,
            nonce: Nonce::read(&self.nonce).ok()?,
            verifier: Verifier::read(&self.verifier).ok()?,
            invitation,
            asked: Timestamp::from_microsecond(self.asked).ok()?.into(),
        })
    }
}
