// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres, of one organisation: the unit in which it is made, and its members; the tokens' lock, the actors, each a person, an automation, an agent or the platform, the tokens and the grants, each kept and read in its organisation.

use std::collections::BTreeMap;

use access_domain::{Bearer, Email, Hash};
use access_ports::{Failure, Found, FoundGrant, NOT_ITS_ORGANISATIONS, Organisation, Store};
use pg::{Bound, Database, Key, Transaction};
use uuid::Uuid;
use wire::access::{GrantGiven, GrantId, Kind, OrganisationId, TokenId};
use wire::board::ActorId;

use crate::failures::{of, read};
use crate::{grants, tokens};

/// Access's store on a Postgres database whose shape [`migrate`](crate::migrate) made, of the one organisation that its database is bound to: each unit a transaction bound to that organisation, which the board's store begins and finishes, and each read outside a unit one of its own, bound to it too. Every statement names the organisation as well, so that a database role that owns the tables, which no row rule binds, still reaches no other's rows. A clone is the same store: it takes its connections from the same database.
#[derive(Clone)]
pub struct PostgresStore {
    /// The database, bound to the store's organisation by its id as its key, whose connections the reads outside a unit take, and whose clock says whether a token, or a browser's sign-in, has ended.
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
    pub(crate) fn ours(&self, unit: &Transaction) -> Result<String, Failure> {
        if !self.database.binds(unit) {
            return Err(Failure::Misused(NOT_ITS_ORGANISATIONS));
        }
        Ok(self.database.key().as_str().to_owned())
    }

    /// Begins what the store does outside any unit of its caller's, a transaction of its own that is bound to its organisation, and returns it with the organisation's id, as its key.
    ///
    /// # Errors
    ///
    /// [`Failure::Busy`] where no connection was given in time; [`Failure::Lost`] where the database is not reached.
    pub(crate) async fn reading(&self) -> Result<(Transaction, String), Failure> {
        let reading = self.database.begin().await.map_err(read)?;
        Ok((reading, self.database.key().as_str().to_owned()))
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

    async fn lock_tokens(&self, mut unit: Transaction) -> Result<Transaction, Failure> {
        let key = self.ours(&unit)?;
        tokens::lock(&mut unit, &key).await?;
        Ok(unit)
    }

    async fn live(
        &self,
        mut unit: Transaction,
        owners: &[Email],
    ) -> Result<(Transaction, bool), Failure> {
        let key = self.ours(&unit)?;
        let live = tokens::live(&mut unit, &key, owners).await?;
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

    async fn agent(
        &self,
        mut unit: Transaction,
        kind: Kind,
        id: ActorId,
    ) -> Result<(Transaction, ActorId), Failure> {
        let key = self.ours(&unit)?;
        let kind = named(kind);
        sqlx::query!(
            "INSERT INTO actors (org, id, kind, session_kind) VALUES ($1::text, $2, 'agent', $3)
            ON CONFLICT (org, session_kind) WHERE kind = 'agent' DO NOTHING",
            key,
            id.as_uuid(),
            kind
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        // A second statement, as for the platform's.
        let kept = sqlx::query_scalar!(
            "SELECT id FROM actors WHERE org = $1::text AND kind = 'agent' AND session_kind = $2",
            key,
            kind
        )
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?
        .ok_or_else(|| {
            Failure::Corrupt(
                "The store keeps no agent's actor, which it was just given.".to_owned(),
            )
        })?;
        Ok((unit, ActorId::from_uuid(kept)))
    }

    async fn keep_token(
        &self,
        mut unit: Transaction,
        hash: &Hash,
        bearer: &Bearer,
    ) -> Result<(Transaction, TokenId), Failure> {
        let key = self.ours(&unit)?;
        let id = tokens::keep(&mut unit, &key, hash, bearer).await?;
        Ok((unit, id))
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
        let row = tokens::row(&mut reading, key, hash).await?;
        // Asked after the token, so that a removal kept between the two counts, and whether
        // or not the token was found, so that each token costs the same statements.
        let removed = was_removed(&mut reading, key).await? == Some(true);
        reading.finish().await.map_err(read)?;
        row.filter(|_| !removed)
            .map_or(Ok(Found::NotKept), tokens::Row::found)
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
pub(crate) async fn was_removed(unit: &mut Transaction, id: &str) -> Result<Option<bool>, Failure> {
    sqlx::query_scalar!(
        r#"SELECT removed IS NOT NULL AS "removed!" FROM organisations WHERE id = $1::text"#,
        id
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))
}

/// Returns the word by which an agent's row says the kind (of session) that it is for: the one that the log writes for it.
const fn named(kind: Kind) -> &'static str {
    match kind {
        Kind::Build => "build",
        Kind::Investigate => "investigate",
    }
}

/// An actor's row, as the store reads it by an address or as the platform's: a person, who has an address, or the platform, which has none. An actor may be an automation or an agent too, which have none either, and neither read finds one.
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
            "The actor {id} reads as `{said}` with the address {address:?}: a person has an address, and no other actor has one."
        ))),
    }
}
