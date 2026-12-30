// SPDX-License-Identifier: Apache-2.0
//! What a unit keeps of an object beside the policy, and reads with the last policy.

use std::collections::BTreeMap;

use board_ports::{Failure, KeptObject, PolicyAndObject, PolicyAndObjects};
use pg::Transaction;
use wire::object::{Generation, Id};

use super::{kept_under_the_lock, read_policy};
use crate::failures::of;

/// Returns the last policy that the organisation `org` kept and what is kept of its object `id` of `collection`, as the port's `policy_and_object` says. None where it kept no policy.
///
/// One statement reads the two, so one snapshot: a unit that another finishes between two statements would give the policy before it with the object after it.
///
/// # Errors
///
/// [`Failure::Corrupt`] where the policy's number or its files, or what is kept of the object, do not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn last_with(
    mut unit: Transaction,
    org: &str,
    collection: &str,
    id: &Id,
) -> Result<(Transaction, Option<PolicyAndObject>), Failure> {
    let Some(kept) = sqlx::query!(
        r#"SELECT p.number, p.files, o.generation AS "generation?", o.manager
        FROM policies p
        LEFT JOIN objects o ON o.org = p.org AND o.collection = $2 AND o.id = $3
        WHERE p.org = $1 ORDER BY p.number DESC LIMIT 1"#,
        org,
        collection,
        id.as_str()
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?
    else {
        return Ok((unit, None));
    };
    let policy = read_policy(kept.number, &kept.files)?;
    let object = kept
        .generation
        .map_or(Some(KeptObject::UNWRITTEN), |generation| {
            read_object(generation, kept.manager.as_deref())
        })
        .ok_or_else(|| unread(collection, id))?;
    Ok((unit, Some(PolicyAndObject { policy, object })))
}

/// Returns the last policy that the organisation `org` kept and what is kept of each object of `collection`, as the port's `policy_and_objects` says. None where it kept no policy.
///
/// One statement reads them all, as in [`last_with`], and gives one row: the objects come as one text of JSON, so that the policy's files are sent once, however many objects there are.
///
/// # Errors
///
/// [`Failure::Corrupt`] where the policy's number or its files, or what is kept of an object, do not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn last_with_all(
    mut unit: Transaction,
    org: &str,
    collection: &str,
) -> Result<(Transaction, Option<PolicyAndObjects>), Failure> {
    let Some(kept) = sqlx::query!(
        "SELECT p.number, p.files, (
            SELECT json_object_agg(o.id, json_build_array(o.generation, o.manager))::text
            FROM objects o WHERE o.org = p.org AND o.collection = $2
        ) AS objects
        FROM policies p WHERE p.org = $1 ORDER BY p.number DESC LIMIT 1",
        org,
        collection
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?
    else {
        return Ok((unit, None));
    };
    let policy = read_policy(kept.number, &kept.files)?;
    let rows: BTreeMap<Id, (i64, Option<String>)> = kept
        .objects
        .map_or(Ok(BTreeMap::new()), |rows| serde_json::from_str(&rows))
        .map_err(|_| {
            Failure::Corrupt(format!(
                "What is kept of the objects of `{collection}` does not read."
            ))
        })?;
    let mut objects = BTreeMap::new();
    for (id, (generation, manager)) in rows {
        let object =
            read_object(generation, manager.as_deref()).ok_or_else(|| unread(collection, &id))?;
        objects.insert(id, object);
    }
    Ok((unit, Some(PolicyAndObjects { policy, objects })))
}

/// Says that what is kept of the object `id` of `collection` does not read.
fn unread(collection: &str, id: &Id) -> Failure {
    Failure::Corrupt(format!(
        "What is kept of the object `{id}` of `{collection}` does not read."
    ))
}

/// Keeps `object` as what is kept of the organisation `org`'s object `id` of `collection`, in place of what was, as the port's `keep_object` says.
///
/// # Errors
///
/// [`Failure::Misused`] without the policy's lock, after a lock that comes after it, or after the time was read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn keep_object(
    mut unit: Transaction,
    org: &str,
    collection: &str,
    id: &Id,
    object: &KeptObject,
) -> Result<Transaction, Failure> {
    kept_under_the_lock(&mut unit).map_err(|_| {
        Failure::Misused(
            "`keep_object` came without the policy's lock, after a lock that comes after it, or after the time was read.",
        )
    })?;
    let unwritten = || {
        Failure::Corrupt(format!(
            "What to keep of the object `{id}` of `{collection}` does not write."
        ))
    };
    let generation = i64::try_from(object.generation.get().get()).map_err(|_| unwritten())?;
    let manager = object
        .manager
        .as_ref()
        .map(serde_json::to_string)
        .transpose()
        .map_err(|_| unwritten())?;
    sqlx::query!(
        "INSERT INTO objects (org, collection, id, generation, manager) VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (org, collection, id)
        DO UPDATE SET generation = EXCLUDED.generation, manager = EXCLUDED.manager",
        org,
        collection,
        id.as_str(),
        generation,
        manager
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(unit)
}

/// Returns what a row keeps of an object: its `generation`, and its `manager`, as its JSON's text, where one manages it. None where either does not read.
fn read_object(generation: i64, manager: Option<&str>) -> Option<KeptObject> {
    let generation = u64::try_from(generation).ok()?;
    Some(KeptObject {
        generation: Generation::try_from(generation).ok()?,
        manager: manager.map(serde_json::from_str).transpose().ok()?,
    })
}
