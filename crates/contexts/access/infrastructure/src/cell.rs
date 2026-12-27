// SPDX-License-Identifier: Apache-2.0
//! The organisations that a database keeps, read across all of them, in a transaction bound to none.

use access_ports::Failure;
use jiff::Timestamp;
use pg::Database;
use wire::access::{KeptOrganisation, OrganisationId};

use crate::failures::{of, read};

/// Returns the organisations that `database` keeps, by ascending id, those removed among them: those whose id comes after `after`, or from the first where it is absent, and at most `limit` of them. The ids are ordered by their bytes, as their type orders them, whatever the database's own order of texts.
///
/// # Errors
///
/// [`Failure::Corrupt`] where a row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub async fn organisations(
    database: &Database,
    after: Option<&OrganisationId>,
    limit: i64,
) -> Result<Vec<KeptOrganisation>, Failure> {
    let mut reading = database.begin().await.map_err(read)?;
    reading.read_only().await.map_err(read)?;
    let rows = sqlx::query!(
        r#"SELECT id::text AS "id!",
            (extract(epoch FROM made) * 1000000)::bigint AS "made!",
            (extract(epoch FROM removed) * 1000000)::bigint AS "removed"
        FROM organisations WHERE $1::text IS NULL OR id > $1::text
        ORDER BY id LIMIT $2"#,
        after.map(OrganisationId::as_str),
        limit
    )
    .fetch_all(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    reading.finish().await.map_err(read)?;
    rows.into_iter()
        .map(|row| {
            let at = |micros| {
                Timestamp::from_microsecond(micros).map_err(|_| {
                    Failure::Corrupt(format!(
                        "The organisation `{}` was made or removed at a time past what a time holds.",
                        row.id
                    ))
                })
            };
            Ok(KeptOrganisation {
                made: at(row.made)?.into(),
                removed: row.removed.map(at).transpose()?.map(Into::into),
                id: row
                    .id
                    .parse()
                    .map_err(|refusal: wire::Refusal| Failure::Corrupt(refusal.to_string()))?,
            })
        })
        .collect()
}
