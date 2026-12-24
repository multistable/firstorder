// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres: the tokens' lock, the actors, each a person or the platform, and the tokens.

use std::collections::BTreeMap;
use std::str::FromStr;

use access_domain::{Email, Hash, TokenKind};
use access_ports::{Failure, Found, Store};
use pg::{Database, Transaction};
use uuid::Uuid;
use wire::board::ActorId;

use crate::failures::{of, read};

/// The rank of the tokens' lock among a unit's steps: after the board's cards, at 200, and before the unit's time, at 900, as the board's store leaves room for. It has no key.
const TOKENS: u16 = 700;

/// Access's store on a Postgres database whose shape [`migrate`](crate::migrate) made, each unit a transaction of the database, which the board's store begins and finishes. A clone is the same store: it takes its connections from the same database.
#[derive(Clone)]
pub struct PostgresStore {
    /// The database, whose connections the reads outside a unit take, and whose clock says whether a token has ended.
    database: Database,
}

impl PostgresStore {
    /// Returns the store on `database`.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { database }
    }
}

impl Store for PostgresStore {
    type Unit = Transaction;

    async fn live(
        &self,
        mut unit: Transaction,
        owners: &[Email],
    ) -> Result<(Transaction, bool), Failure> {
        unit.take(TOKENS, &[]).map_err(|_| {
            Failure::Misused("`live` came after a lock that comes after the tokens'.")
        })?;
        sqlx::query!("SELECT FROM pg_advisory_xact_lock(hashtextextended('access tokens', 0))")
            .execute(unit.connection())
            .await
            .map_err(|error| of(&error))?;
        // The time is read after the lock, so that a unit that waited for it reads its time
        // after the unit before it ended.
        let now = unit.time().await.map_err(|failure| read(&failure))?;
        let owners: Vec<String> = owners
            .iter()
            .map(|owner| owner.as_str().to_owned())
            .collect();
        let live = sqlx::query_scalar!(
            r#"SELECT EXISTS (
                SELECT FROM tokens JOIN actors ON actors.id = tokens.actor
                WHERE actors.email = ANY($1)
                AND tokens.ends > timestamptz 'epoch' + $2::bigint * interval '1 microsecond'
            ) AS "live!""#,
            &owners,
            now
        )
        .fetch_one(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        Ok((unit, live))
    }

    async fn actor(
        &self,
        mut unit: Transaction,
        email: &Email,
        id: ActorId,
    ) -> Result<(Transaction, ActorId), Failure> {
        sqlx::query!(
            "INSERT INTO actors (id, kind, email) VALUES ($1, 'person', $2)
            ON CONFLICT (email) DO NOTHING",
            uuid(id)?,
            email.as_str()
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        // A second statement, so that a unit that waited for another's row of the same
        // address reads it once the other is kept.
        let kept = sqlx::query!(
            "SELECT id, kind, email FROM actors WHERE email = $1",
            email.as_str()
        )
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?
        .ok_or_else(|| {
            Failure::Corrupt(format!(
                "The store keeps no actor of `{}`, which it was just given.",
                email.as_str()
            ))
        })?;
        match row(kept.id, &kept.kind, kept.email.as_deref())? {
            Row::Person { id, address: _ } => Ok((unit, id)),
            Row::Platform(id) => Err(Failure::Corrupt(format!(
                "The actor of `{}` is the platform, {id}, which has no address.",
                email.as_str()
            ))),
        }
    }

    async fn platform(
        &self,
        mut unit: Transaction,
        id: ActorId,
    ) -> Result<(Transaction, ActorId), Failure> {
        sqlx::query!(
            "INSERT INTO actors (id, kind) VALUES ($1, 'platform')
            ON CONFLICT (kind) WHERE kind = 'platform' DO NOTHING",
            uuid(id)?
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        // A second statement, as for a person's, so that a unit that waited for another's
        // platform reads it once the other is kept.
        let kept = sqlx::query!("SELECT id, kind, email FROM actors WHERE kind = 'platform'")
            .fetch_optional(unit.connection())
            .await
            .map_err(|error| of(&error))?
            .ok_or_else(|| {
                Failure::Corrupt(
                    "The store keeps no platform's actor, which it was just given.".to_owned(),
                )
            })?;
        match row(kept.id, &kept.kind, kept.email.as_deref())? {
            Row::Platform(id) => Ok((unit, id)),
            Row::Person { id, address: _ } => Err(Failure::Corrupt(format!(
                "The platform's actor, {id}, reads as a person."
            ))),
        }
    }

    async fn keep_token(
        &self,
        mut unit: Transaction,
        hash: &Hash,
        actor: ActorId,
        kind: TokenKind,
    ) -> Result<Transaction, Failure> {
        if !unit.taken(TOKENS, &[]) {
            return Err(Failure::Misused(
                "`keep_token` came in a unit that has not locked the tokens by `live`.",
            ));
        }
        let made = unit.time().await.map_err(|failure| read(&failure))?;
        sqlx::query!(
            "INSERT INTO tokens (hash, actor, kind, made, ends) VALUES (
                $1, $2, $3,
                timestamptz 'epoch' + $4::bigint * interval '1 microsecond',
                timestamptz 'epoch' + $4::bigint * interval '1 microsecond'
                    + $5::bigint * interval '1 second'
            )",
            &hash.bytes()[..],
            uuid(actor)?,
            kind.word(),
            made,
            i64::from(kind.lasts())
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        Ok(unit)
    }

    async fn token(&self, hash: &Hash) -> Result<Found, Failure> {
        let mut reading = self
            .database
            .begin()
            .await
            .map_err(|failure| read(&failure))?;
        let row = sqlx::query!(
            r#"SELECT actor, kind, ends > clock_timestamp() AS "live!" FROM tokens WHERE hash = $1"#,
            &hash.bytes()[..]
        )
        .fetch_optional(reading.connection())
        .await
        .map_err(|error| of(&error))?;
        reading.finish().await.map_err(|failure| read(&failure))?;
        let Some(row) = row else {
            return Ok(Found::NotKept);
        };
        if !row.live {
            return Ok(Found::Ended);
        }
        let kind = TokenKind::read(&row.kind).ok_or_else(|| {
            Failure::Corrupt(format!(
                "A token's kind, `{}`, is no kind's word.",
                row.kind
            ))
        })?;
        Ok(Found::Live {
            actor: actor(row.actor)?,
            kind,
        })
    }

    async fn actors(&self, emails: &[Email]) -> Result<BTreeMap<Email, ActorId>, Failure> {
        let mut reading = self
            .database
            .begin()
            .await
            .map_err(|failure| read(&failure))?;
        let asked: Vec<String> = emails
            .iter()
            .map(|email| email.as_str().to_owned())
            .collect();
        let rows = sqlx::query!(
            "SELECT id, kind, email FROM actors WHERE email = ANY($1)",
            &asked
        )
        .fetch_all(reading.connection())
        .await
        .map_err(|error| of(&error))?;
        reading.finish().await.map_err(|failure| read(&failure))?;
        let mut kept = BTreeMap::new();
        for found in rows {
            let (id, address) = match row(found.id, &found.kind, found.email.as_deref())? {
                Row::Person { id, address } => (id, address),
                Row::Platform(id) => {
                    return Err(Failure::Corrupt(format!(
                        "The store answered the platform, {id}, for an address."
                    )));
                }
            };
            let Some(email) = emails.iter().find(|email| email.as_str() == address) else {
                return Err(Failure::Corrupt(format!(
                    "The store answered the address `{address}`, which it was not asked."
                )));
            };
            kept.insert(email.clone(), id);
        }
        Ok(kept)
    }
}

/// An actor's row, as the store reads it: a person, who has an address, or the platform, which has none.
enum Row {
    /// A person, by this id, of this address.
    Person {
        /// The person's actor.
        id: ActorId,
        /// The person's address, as the store keeps it.
        address: String,
    },
    /// The platform, by this id.
    Platform(ActorId),
}

/// Returns the actor's row of `id`, of the kind whose word is `kind`, with the address `email`.
///
/// # Errors
///
/// [`Failure::Corrupt`] where `kind` is no kind's word, a person has no address or the platform has one, which the table's checks keep out, or `id` is no actor's.
fn row(id: Uuid, kind: &str, email: Option<&str>) -> Result<Row, Failure> {
    match (kind, email) {
        ("person", Some(address)) => Ok(Row::Person {
            id: actor(id)?,
            address: address.to_owned(),
        }),
        ("platform", None) => Ok(Row::Platform(actor(id)?)),
        (kind, email) => Err(Failure::Corrupt(format!(
            "The actor {id} is of the kind `{kind}` with the address {email:?}: a person has an address and the platform none."
        ))),
    }
}

/// Returns `id` as its column holds it.
///
/// # Errors
///
/// [`Failure::Corrupt`] where its text is no UUID, which no id is.
fn uuid(id: ActorId) -> Result<Uuid, Failure> {
    let written = id.to_string();
    Uuid::from_str(&written)
        .map_err(|_| Failure::Corrupt(format!("The id `{written}` is no UUID.")))
}

/// Returns the actor's id that its column holds.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it is no actor's id, which every UUID is.
fn actor(id: Uuid) -> Result<ActorId, Failure> {
    ActorId::from_str(&id.to_string())
        .map_err(|_| Failure::Corrupt(format!("The id `{id}` is no actor's id.")))
}
