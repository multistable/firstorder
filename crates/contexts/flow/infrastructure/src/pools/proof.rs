// SPDX-License-Identifier: Apache-2.0
//! How a pool proves itself, as its row keeps it: read of a row that a unit locked, and read alone, in a transaction of its own.

use flow_domain::Proof;
use flow_ports::Failure;
use pg::Bound;
use wire::Time;
use wire::object::Id;

use crate::columns::time;
use crate::failures::{self, of};

/// Returns how the pool `id` proves itself, by the `issuer` and the `subject` that its row keeps.
///
/// # Errors
///
/// [`Failure::Corrupt`] where the row keeps one of them alone.
pub(super) fn read(
    id: &Id,
    issuer: Option<String>,
    subject: Option<String>,
) -> Result<Proof, Failure> {
    match (issuer, subject) {
        (Some(issuer), Some(subject)) => Ok(Proof::Issued { issuer, subject }),
        (None, None) => Ok(Proof::PoolToken),
        (Some(_), None) | (None, Some(_)) => Err(Failure::Corrupt(format!(
            "The pool `{id}` keeps an issuer or a subject without the other."
        ))),
    }
}

/// Returns how the pool `id` of the organisation that `database` is bound to proves itself, with the store's time, as the port's `proof` says, in a transaction of its own, bound to that organisation.
///
/// # Errors
///
/// As the port's `proof` fails.
pub(super) async fn proof(database: &Bound, id: &Id) -> Result<(Option<Proof>, Time), Failure> {
    let mut reading = database.begin().await.map_err(failures::read)?;
    let row = sqlx::query!(
        "SELECT issuer, subject FROM pools WHERE org = $1 AND id = $2",
        database.key().as_str(),
        id.as_str()
    )
    .fetch_optional(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    let at = time(reading.time().await.map_err(failures::read)?)?;
    reading.finish().await.map_err(failures::read)?;
    let proof = row
        .map(|row| read(id, row.issuer, row.subject))
        .transpose()?;
    Ok((proof, at))
}
