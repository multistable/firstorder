// SPDX-License-Identifier: Apache-2.0
//! The pools' side of the store on Postgres: the pools, the runners (of a pool) that registered with each, and the organisation's row, each call in a unit of the board's store of the organisation.

use flow_domain::{KeptPool, Pause, Pool, Proof, Runner, Slots};
use flow_ports::{Failure, NOT_THE_POOLS_ORGANISATIONS, Pools};
use pg::{Bound, Transaction};
use wire::Time;
use wire::board::ActorId;
use wire::flow::RunnerId;
use wire::object::Id;

use crate::columns::{time, written};
use crate::failures::of;
use crate::steps::{ORGANISATION, POOL};

/// The flow's store of an organisation's pools on a Postgres database whose shape [`migrate`](crate::migrate) made, of the one organisation that its database is bound to. Every statement names the organisation as well, so that a database role that owns the tables, which no row rule binds, still reaches no other's rows.
pub struct PostgresPools {
    /// The database, bound to the store's organisation by its id as its key.
    database: Bound,
}

impl PostgresPools {
    /// Returns the store of the pools of the organisation that `database` is bound to, by its id as its key. It is built from a bound database alone: one bound to none is refused as it is built.
    ///
    /// ```compile_fail,E0308
    /// fn built(database: pg::Database) -> firstorder_flow_infrastructure::PostgresPools {
    ///     firstorder_flow_infrastructure::PostgresPools::new(database)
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
    /// [`Failure::Misused`] of [`NOT_THE_POOLS_ORGANISATIONS`] where `unit` is bound to no organisation, or to another.
    fn ours(&self, unit: &Transaction) -> Result<&str, Failure> {
        if !self.database.binds(unit) {
            return Err(Failure::Misused(NOT_THE_POOLS_ORGANISATIONS));
        }
        Ok(self.database.key().as_str())
    }
}

impl Pools for PostgresPools {
    type Unit = Transaction;

    async fn keep_pool(
        &self,
        mut unit: Transaction,
        pool: &Pool,
    ) -> Result<Option<Transaction>, Failure> {
        let org = self.ours(&unit)?;
        step(&mut unit, &pool.id)?;
        let (issuer, subject) = match &pool.proof {
            Proof::Issued { issuer, subject } => (Some(issuer.as_str()), Some(subject.as_str())),
            Proof::PoolToken => (None, None),
        };
        let made = sqlx::query!(
            "INSERT INTO pools (org, id, slots, issuer, subject)
            VALUES ($1, $2, json_build_object('build', $3::int, 'investigate', $4::int), $5, $6)
            ON CONFLICT (org, id) DO NOTHING",
            org,
            pool.id.as_str(),
            i32::from(pool.slots.build),
            i32::from(pool.slots.investigate),
            issuer,
            subject
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        if made.rows_affected() == 0 {
            return Ok(None);
        }
        lock_row(&mut unit, org).await?;
        Ok(Some(unit))
    }

    async fn lock_pool(
        &self,
        mut unit: Transaction,
        id: &Id,
    ) -> Result<(Transaction, Option<KeptPool>), Failure> {
        let org = self.ours(&unit)?;
        step(&mut unit, id)?;
        // A kind that the row does not name has no slot.
        let row = sqlx::query!(
            r#"SELECT coalesce((slots ->> 'build')::int, 0) AS "build!",
                coalesce((slots ->> 'investigate')::int, 0) AS "investigate!",
                issuer, subject, active
            FROM pools WHERE org = $1 AND id = $2 FOR UPDATE"#,
            org,
            id.as_str()
        )
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        let Some(row) = row else {
            return Ok((unit, None));
        };
        let slots = Slots {
            build: slots(id, row.build)?,
            investigate: slots(id, row.investigate)?,
        };
        let proof = match (row.issuer, row.subject) {
            (Some(issuer), Some(subject)) => Proof::Issued { issuer, subject },
            (None, None) => Proof::PoolToken,
            (Some(_), None) | (None, Some(_)) => {
                return Err(Failure::Corrupt(format!(
                    "The pool `{id}` keeps an issuer or a subject without the other."
                )));
            }
        };
        let active = row.active.map(RunnerId::try_from).transpose();
        let active = active.map_err(|refusal| Failure::Corrupt(refusal.to_string()))?;
        let pool = Pool {
            id: id.clone(),
            slots,
            proof,
        };
        Ok((unit, Some(KeptPool { pool, active })))
    }

    async fn keep_active(
        &self,
        mut unit: Transaction,
        id: &Id,
        runner: &Runner,
        at: Time,
    ) -> Result<Transaction, Failure> {
        let org = self.ours(&unit)?;
        let at = written(at)?;
        move_active(&mut unit, org, id, Some(&runner.id)).await?;
        sqlx::query!(
            "INSERT INTO runners (org, pool, runner, version, build, heard_at)
            VALUES ($1, $2, $3, $4, $5, timestamptz 'epoch' + $6::bigint * interval '1 second' + $7::bigint * interval '1 microsecond')
            ON CONFLICT (org, pool, runner) DO UPDATE
            SET version = EXCLUDED.version, build = EXCLUDED.build, heard_at = EXCLUDED.heard_at",
            org,
            id.as_str(),
            runner.id.as_str(),
            runner.version.as_str(),
            runner.build.as_str(),
            at.seconds,
            at.micros
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        Ok(unit)
    }

    async fn keep_none_active(
        &self,
        mut unit: Transaction,
        id: &Id,
    ) -> Result<Transaction, Failure> {
        let org = self.ours(&unit)?;
        move_active(&mut unit, org, id, None).await?;
        Ok(unit)
    }

    async fn lock_organisation(
        &self,
        mut unit: Transaction,
    ) -> Result<(Transaction, Option<Pause>), Failure> {
        let org = self.ours(&unit)?;
        let pause = lock_row(&mut unit, org).await?;
        Ok((unit, pause))
    }

    async fn keep_pause(
        &self,
        mut unit: Transaction,
        pause: Option<&Pause>,
    ) -> Result<Transaction, Failure> {
        let org = self.ours(&unit)?;
        if !unit.taken(ORGANISATION, &[]) {
            return Err(Failure::Misused(
                "`keep_pause` came in a unit that has not locked the organisation's row.",
            ));
        }
        let since = pause.map(|pause| written(pause.since)).transpose()?;
        sqlx::query!(
            "UPDATE organisation_flow
            SET paused_since = timestamptz 'epoch' + $2::bigint * interval '1 second' + $3::bigint * interval '1 microsecond',
                paused_by = $4, paused_why = $5
            WHERE org = $1",
            org,
            since.map(|since| since.seconds),
            since.map(|since| since.micros),
            pause.map(|pause| pause.by.as_uuid()),
            pause.map(|pause| pause.why.as_str())
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        Ok(unit)
    }
}

/// Takes the step of the lock of the pool `id` in `unit`.
///
/// # Errors
///
/// [`Failure::Misused`] where the step comes out of the unit's order.
fn step(unit: &mut Transaction, id: &Id) -> Result<(), Failure> {
    unit.take(POOL, id.as_str().as_bytes()).map_err(|_| {
        Failure::Misused("A pool's lock came after a lock or a time that comes after it.")
    })
}

/// Writes `active` in `unit` as the active runner (of a pool) of the pool `id` of the organisation `org`, in place of any other: none where the pool is to have none.
///
/// # Errors
///
/// [`Failure::Misused`] where the unit has not locked that pool, or where the store keeps no such pool; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
async fn move_active(
    unit: &mut Transaction,
    org: &str,
    id: &Id,
    active: Option<&RunnerId>,
) -> Result<(), Failure> {
    if !unit.taken(POOL, id.as_str().as_bytes()) {
        return Err(Failure::Misused(
            "A pool's active runner was to change in a unit that has not locked the pool.",
        ));
    }
    let moved = sqlx::query!(
        "UPDATE pools SET active = $3 WHERE org = $1 AND id = $2",
        org,
        id.as_str(),
        active.map(RunnerId::as_str)
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    if moved.rows_affected() == 0 {
        return Err(Failure::Misused(
            "The active runner was to change of a pool that the store does not keep.",
        ));
    }
    Ok(())
}

/// Takes the step of the lock of the row of the organisation `org` in `unit`, makes the row, which holds no pause, where there is none, locks it until the unit ends, and returns the pause that stands.
///
/// # Errors
///
/// [`Failure::Misused`] where the step comes out of the unit's order; [`Failure::Corrupt`] where the row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
async fn lock_row(unit: &mut Transaction, org: &str) -> Result<Option<Pause>, Failure> {
    unit.take(ORGANISATION, &[]).map_err(|_| {
        Failure::Misused(
            "The lock of the organisation's row came after a lock or a time that comes after it.",
        )
    })?;
    sqlx::query!(
        "INSERT INTO organisation_flow (org) VALUES ($1) ON CONFLICT (org) DO NOTHING",
        org
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    let row = sqlx::query!(
        "SELECT (extract(epoch FROM paused_since) * 1000000)::bigint AS since, paused_by, paused_why
        FROM organisation_flow WHERE org = $1 FOR UPDATE",
        org
    )
    .fetch_one(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    match (row.since, row.paused_by, row.paused_why) {
        (Some(since), Some(by), Some(why)) => Ok(Some(Pause {
            since: time(since)?,
            by: ActorId::from_uuid(by),
            why,
        })),
        (None, None, None) => Ok(None),
        (Some(_), _, _) | (_, Some(_), _) | (_, _, Some(_)) => Err(Failure::Corrupt(
            "The organisation's row keeps a part of a pause without the rest.".to_owned(),
        )),
    }
}

/// Returns the slots of a kind of session that the row of the pool `id` holds as `count`.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it is no count of slots: below 0, or past what a count holds.
fn slots(id: &Id, count: i32) -> Result<u16, Failure> {
    u16::try_from(count).map_err(|_| {
        Failure::Corrupt(format!(
            "The pool `{id}` keeps {count} slots of a kind, which is no count of slots."
        ))
    })
}
