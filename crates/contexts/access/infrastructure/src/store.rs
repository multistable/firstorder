// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres, of one organisation: the unit in which it is made, and its members; the tokens' lock, the actors, each a person or the platform, the tokens and the grants, each kept and read in its organisation.

use std::collections::BTreeMap;

use access_domain::{Email, Hash, TokenType};
use access_ports::{Failure, Found, FoundGrant, NOT_ITS_ORGANISATIONS, Organisation, Store};
use pg::{Bound, Database, Key, Transaction};
use uuid::Uuid;
use wire::access::{GrantGiven, GrantId, OrganisationId};
use wire::board::ActorId;

use crate::failures::{of, read};
use crate::grants;

/// The rank of the tokens' lock among a unit's steps: after the grants' lock and before the unit's time, as the board's store leaves room for. It has no key: the unit's organisation names it.
const TOKENS: u16 = 700;

/// Access's store on a Postgres database whose shape [`migrate`](crate::migrate) made, of the one organisation that its database is bound to: each unit a transaction bound to that organisation, which the board's store begins and finishes, and each read outside a unit one of its own, bound to it too. Every statement names the organisation as well, so that a database role that owns the tables, which no row rule binds, still reaches no other's rows. A clone is the same store: it takes its connections from the same database.
#[derive(Clone)]
pub struct PostgresStore {
    /// The database, bound to the store's organisation by its id as its key, whose connections the reads outside a unit take, and whose clock says whether a token has ended.
    database: Bound,
}

impl PostgresStore {
    /// Returns the store of the organisation that `database` is bound to, by its id as its key. It is built from a bound database alone: one bound to none is refused as it is built. Of these two, the first compiles, since it binds the database first, and the second, which does not, is refused:
    ///
    /// ```
    /// fn built(database: pg::Database) -> firstorder_access_infrastructure::PostgresStore {
    ///     let database = pg::Bound::new(database, pg::Key::read("acme").unwrap());
    ///     firstorder_access_infrastructure::PostgresStore::new(database)
    /// }
    /// ```
    ///
    /// ```compile_fail,E0308
    /// fn built(database: pg::Database) -> firstorder_access_infrastructure::PostgresStore {
    ///     firstorder_access_infrastructure::PostgresStore::new(database)
    /// }
    /// ```
    #[must_use]
    pub const fn new(database: Bound) -> Self {
        Self { database }
    }

    /// Returns the store's organisation's id, as its key, where `unit` is bound to it.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] of [`NOT_ITS_ORGANISATIONS`] where `unit` is bound to no organisation, or to another.
    fn ours(&self, unit: &Transaction) -> Result<String, Failure> {
        if !self.database.binds(unit) {
            return Err(Failure::Misused(NOT_ITS_ORGANISATIONS));
        }
        Ok(self.database.key().as_str().to_owned())
    }
}

/// Begins, on `database`, which is bound to no organisation, the unit in which [`Store::organisation`] makes one; [`Store::finish`] keeps it, once [`Store::organisation`] has bound it to the organisation that it made.
///
/// # Errors
///
/// [`Failure::Busy`] where no connection was given in time; [`Failure::Lost`] where the database is not reached.
pub async fn begin(database: &Database) -> Result<Transaction, Failure> {
    database.begin().await.map_err(read)
}

/// Returns `database` bound to the organisation `id`, by its id as its key: what the stores of that organisation are built from.
///
/// # Panics
///
/// Never: an organisation's id is a lower-case letter, then lower-case letters, digits and hyphens, 39 characters at most, which a key admits.
#[must_use]
#[expect(
    clippy::expect_used,
    reason = "every organisation's id reads as a key, which `the_domain_takes_the_ids_that_the_type_takes_and_each_is_a_key` holds"
)]
pub fn bound(database: Database, id: &OrganisationId) -> Bound {
    let key = Key::read(id.as_str()).expect("An organisation's id is a key.");
    Bound::new(database, key)
}

impl Store for PostgresStore {
    type Unit = Transaction;

    fn is_of(&self, organisation: &OrganisationId) -> bool {
        self.database.key().as_str() == organisation.as_str()
    }

    async fn finish(&self, unit: Transaction) -> Result<(), Failure> {
        self.ours(&unit)?;
        unit.finish().await.map_err(read)
    }

    async fn organisation(
        &self,
        mut unit: Transaction,
    ) -> Result<(Transaction, Organisation), Failure> {
        if unit.key().is_some() {
            return Err(Failure::Misused(
                "`organisation` came in a unit bound to an organisation already: a unit makes one.",
            ));
        }
        let id = self.database.key().as_str();
        let made = unit.time().await.map_err(read)?;
        let new = sqlx::query_scalar!(
            r#"INSERT INTO organisations (id, made)
            VALUES ($1::text, timestamptz 'epoch' + $2::bigint * interval '1 microsecond')
            ON CONFLICT (id) DO NOTHING
            RETURNING true AS "new!""#,
            id,
            made
        )
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        if new.is_some() {
            let unit = unit
                .bind_to(self.database.key().clone())
                .await
                .map_err(read)?;
            return Ok((unit, Organisation::New));
        }
        // A second statement, so that a unit that waited for another's row of the same id
        // reads it once the other is kept.
        let removed = was_removed(&mut unit, id).await?.ok_or_else(|| {
            Failure::Corrupt(format!(
                "The store keeps no organisation `{id}`, though it kept one as it was asked."
            ))
        })?;
        let kept = if removed {
            Organisation::Removed
        } else {
            Organisation::Kept
        };
        Ok((unit, kept))
    }

    async fn member(&self, mut unit: Transaction, actor: ActorId) -> Result<Transaction, Failure> {
        let key = self.ours(&unit)?;
        sqlx::query!(
            "INSERT INTO members (org, actor) VALUES ($1::text, $2) ON CONFLICT DO NOTHING",
            key,
            actor.as_uuid()
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        Ok(unit)
    }

    async fn live(
        &self,
        mut unit: Transaction,
        owners: &[Email],
    ) -> Result<(Transaction, bool), Failure> {
        let key = self.ours(&unit)?;
        unit.take(TOKENS, &[]).map_err(|_| {
            Failure::Misused("`live` came after a lock that comes after the tokens'.")
        })?;
        // The lock is the organisation's, so that one organisation's first token waits for
        // no other's.
        sqlx::query!(
            "SELECT FROM pg_advisory_xact_lock(hashtextextended('access tokens ' || $1::text, 0))",
            key
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        // The time is read after the lock, so that a unit that waited for it reads its time
        // after the unit before it ended.
        let now = unit.time().await.map_err(read)?;
        let owners: Vec<String> = owners
            .iter()
            .map(|owner| owner.as_str().to_owned())
            .collect();
        let live = sqlx::query_scalar!(
            r#"SELECT EXISTS (
                SELECT FROM tokens
                JOIN actors ON actors.org = tokens.org AND actors.id = tokens.actor
                WHERE tokens.org = $1::text AND actors.email = ANY($2)
                AND tokens.ends > timestamptz 'epoch' + $3::bigint * interval '1 microsecond'
            ) AS "live!""#,
            key,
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
        address: &Email,
        id: ActorId,
    ) -> Result<(Transaction, ActorId), Failure> {
        let key = self.ours(&unit)?;
        sqlx::query!(
            "INSERT INTO actors (org, id, kind, email) VALUES ($1::text, $2, 'person', $3)
            ON CONFLICT (org, email) DO NOTHING",
            key,
            id.as_uuid(),
            address.as_str()
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        // A second statement, so that a unit that waited for another's row of the same
        // address reads it once the other is kept.
        let kept = sqlx::query!(
            "SELECT id, kind, email FROM actors WHERE org = $1::text AND email = $2",
            key,
            address.as_str()
        )
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?
        .ok_or_else(|| {
            Failure::Corrupt(format!(
                "The store keeps no actor of `{}`, which it was just given.",
                address.as_str()
            ))
        })?;
        match row(kept.id, &kept.kind, kept.email.as_deref())? {
            Row::Person { id, address: _ } => Ok((unit, id)),
            Row::Platform(id) => Err(Failure::Corrupt(format!(
                "The actor of `{}` is the platform, {id}, which has no address.",
                address.as_str()
            ))),
        }
    }

    async fn platform(
        &self,
        mut unit: Transaction,
        id: ActorId,
    ) -> Result<(Transaction, ActorId), Failure> {
        let key = self.ours(&unit)?;
        sqlx::query!(
            "INSERT INTO actors (org, id, kind) VALUES ($1::text, $2, 'platform')
            ON CONFLICT (org) WHERE kind = 'platform' DO NOTHING",
            key,
            id.as_uuid()
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        // A second statement, as for a person's, so that a unit that waited for another's
        // platform reads it once the other is kept.
        let kept = sqlx::query!(
            "SELECT id, kind, email FROM actors WHERE org = $1::text AND kind = 'platform'",
            key
        )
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
        r#type: TokenType,
    ) -> Result<Transaction, Failure> {
        let key = self.ours(&unit)?;
        if !unit.taken(TOKENS, &[]) {
            return Err(Failure::Misused(
                "`keep_token` came in a unit that has not locked the tokens by `live`.",
            ));
        }
        // The token's actor is read first, so that the platform's, which holds no token, is
        // refused; an actor that the store does not keep is left to the reference to refuse.
        let platform = sqlx::query_scalar!(
            r#"SELECT kind = 'platform' AS "platform!" FROM actors WHERE org = $1::text AND id = $2"#,
            key,
            actor.as_uuid()
        )
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        if platform == Some(true) {
            return Err(Failure::Corrupt(format!(
                "A token was to be kept for the platform's actor, {actor}, which holds none."
            )));
        }
        let made = unit.time().await.map_err(read)?;
        sqlx::query!(
            "INSERT INTO tokens (org, hash, actor, kind, made, ends) VALUES (
                $1::text, $2, $3, $4,
                timestamptz 'epoch' + $5::bigint * interval '1 microsecond',
                timestamptz 'epoch' + $5::bigint * interval '1 microsecond'
                    + $6::bigint * interval '1 second'
            )",
            key,
            &hash.bytes()[..],
            actor.as_uuid(),
            r#type.word(),
            made,
            i64::from(r#type.lasts())
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        Ok(unit)
    }

    async fn lock_grants(&self, mut unit: Transaction) -> Result<Transaction, Failure> {
        let key = self.ours(&unit)?;
        grants::lock(&mut unit, &key).await?;
        Ok(unit)
    }

    async fn grants(
        &self,
        mut unit: Transaction,
        member: ActorId,
    ) -> Result<(Transaction, Vec<GrantGiven>), Failure> {
        let key = self.ours(&unit)?;
        let live = grants::live_of(&mut unit, &key, member).await?;
        Ok((unit, live))
    }

    async fn grant(
        &self,
        mut unit: Transaction,
        id: GrantId,
    ) -> Result<(Transaction, FoundGrant), Failure> {
        let key = self.ours(&unit)?;
        let found = grants::found(&mut unit, &key, id).await?;
        Ok((unit, found))
    }

    async fn keep_grant(
        &self,
        mut unit: Transaction,
        given: &GrantGiven,
        by: ActorId,
    ) -> Result<Transaction, Failure> {
        let key = self.ours(&unit)?;
        grants::keep(&mut unit, &key, given, by).await?;
        Ok(unit)
    }

    async fn revoke_grant(
        &self,
        mut unit: Transaction,
        id: GrantId,
        by: ActorId,
    ) -> Result<Transaction, Failure> {
        let key = self.ours(&unit)?;
        grants::revoke(&mut unit, &key, id, by).await?;
        Ok(unit)
    }

    async fn token(&self, hash: &Hash) -> Result<Found, Failure> {
        let key = self.database.key().as_str();
        let mut reading = self.database.begin().await.map_err(read)?;
        let row = sqlx::query!(
            r#"SELECT actor, kind, ends > clock_timestamp() AS "live!"
            FROM tokens WHERE org = $1::text AND hash = $2"#,
            key,
            &hash.bytes()[..]
        )
        .fetch_optional(reading.connection())
        .await
        .map_err(|error| of(&error))?;
        // Asked after the token, so that a removal kept between the two counts, and whether
        // or not the token was found, so that each token costs the same statements.
        let removed = was_removed(&mut reading, key).await? == Some(true);
        reading.finish().await.map_err(read)?;
        let Some(row) = row.filter(|_| !removed) else {
            return Ok(Found::NotKept);
        };
        if !row.live {
            return Ok(Found::Ended);
        }
        // The column keeps its first name, `kind`, and holds the token's type.
        let r#type = TokenType::read(&row.kind).ok_or_else(|| {
            Failure::Corrupt(format!(
                "A token's type, `{}`, is no type's word.",
                row.kind
            ))
        })?;
        Ok(Found::Live {
            actor: ActorId::from_uuid(row.actor),
            r#type,
        })
    }

    async fn actors(&self, addresses: &[Email]) -> Result<BTreeMap<Email, ActorId>, Failure> {
        let mut reading = self.database.begin().await.map_err(read)?;
        let asked: Vec<String> = addresses
            .iter()
            .map(|address| address.as_str().to_owned())
            .collect();
        let rows = sqlx::query!(
            "SELECT id, kind, email FROM actors WHERE org = $1::text AND email = ANY($2)",
            self.database.key().as_str(),
            &asked
        )
        .fetch_all(reading.connection())
        .await
        .map_err(|error| of(&error))?;
        reading.finish().await.map_err(read)?;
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
            let Some(asked) = addresses.iter().find(|asked| asked.as_str() == address) else {
                return Err(Failure::Corrupt(format!(
                    "The store answered the address `{address}`, which it was not asked."
                )));
            };
            kept.insert(asked.clone(), id);
        }
        Ok(kept)
    }

    async fn live_grants(&self) -> Result<Vec<GrantGiven>, Failure> {
        let mut reading = self.database.begin().await.map_err(read)?;
        let live = grants::live(&mut reading, self.database.key().as_str()).await?;
        reading.finish().await.map_err(read)?;
        Ok(live)
    }
}

/// Returns whether the organisation `id` was removed, as `unit` reads its row, or nothing where the store keeps none of that id.
///
/// # Errors
///
/// [`Failure::Busy`] or [`Failure::Lost`] as anywhere; [`Failure::Corrupt`] where the database role is not granted the row.
async fn was_removed(unit: &mut Transaction, id: &str) -> Result<Option<bool>, Failure> {
    sqlx::query_scalar!(
        r#"SELECT removed IS NOT NULL AS "removed!" FROM organisations WHERE id = $1::text"#,
        id
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))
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

/// Returns the actor's row of `id`, which `person_or_platform` says is a person or the platform, with the address `address`.
///
/// # Errors
///
/// [`Failure::Corrupt`] where `person_or_platform` says neither, a person has no address or the platform has one, which the table's checks keep out.
fn row(id: Uuid, person_or_platform: &str, address: Option<&str>) -> Result<Row, Failure> {
    let id = ActorId::from_uuid(id);
    match (person_or_platform, address) {
        ("person", Some(address)) => Ok(Row::Person {
            id,
            address: address.to_owned(),
        }),
        ("platform", None) => Ok(Row::Platform(id)),
        (said, address) => Err(Failure::Corrupt(format!(
            "The actor {id} reads as `{said}` with the address {address:?}: a person has an address and the platform none."
        ))),
    }
}
