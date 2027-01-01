// SPDX-License-Identifier: Apache-2.0
//! The effects' side of the store on Postgres: each effect (an act owed outside) that an organisation owes, with its tries and its times, each call in a unit of the board's store of the organisation; and which organisations owe one that is due, read bound to none.

use std::num::NonZeroU16;

use flow_domain::{EffectId, EffectKey, EffectKind, KeptEffect};
use flow_ports::{Effects, Failure, NOT_THE_EFFECTS_ORGANISATIONS};
use pg::{Bound, Transaction};
use uuid::Uuid;
use wire::Time;
use wire::access::{ConsentId, OrganisationId};
use wire::board::CardId;

use crate::columns::{organisation, time, written};
use crate::failures::{of, read};
use crate::steps::EFFECTS;

/// The flow's store of the effects that an organisation owes on a Postgres database whose shape [`migrate`](crate::migrate) made, of the one organisation that its database is bound to. Every statement names the organisation as well, so that a database role that owns the tables, which no row rule binds, still reaches no other's rows.
pub struct PostgresEffects {
    /// The database, bound to the store's organisation by its id as its key.
    database: Bound,
}

impl PostgresEffects {
    /// Returns the store of the effects of the organisation that `database` is bound to, by its id as its key. It is built from a bound database alone: one bound to none is refused as it is built. Of these two, the first compiles, since it binds the database first, and the second, which does not, is refused:
    ///
    /// ```
    /// fn built(database: pg::Database) -> firstorder_flow_infrastructure::PostgresEffects {
    ///     let database = pg::Bound::new(database, pg::Key::read("acme").unwrap());
    ///     firstorder_flow_infrastructure::PostgresEffects::new(database)
    /// }
    /// ```
    ///
    /// ```compile_fail,E0308
    /// fn built(database: pg::Database) -> firstorder_flow_infrastructure::PostgresEffects {
    ///     firstorder_flow_infrastructure::PostgresEffects::new(database)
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
    /// [`Failure::Misused`] of [`NOT_THE_EFFECTS_ORGANISATIONS`] where `unit` is bound to no organisation, or to another.
    fn ours(&self, unit: &Transaction) -> Result<&str, Failure> {
        if !self.database.binds(unit) {
            return Err(Failure::Misused(NOT_THE_EFFECTS_ORGANISATIONS));
        }
        Ok(self.database.key().as_str())
    }
}

impl Effects for PostgresEffects {
    type Unit = Transaction;

    async fn effect(
        &self,
        mut unit: Transaction,
        id: EffectId,
    ) -> Result<(Transaction, Option<KeptEffect>), Failure> {
        let org = self.ours(&unit)?;
        let row = sqlx::query_as!(
            Row,
            r#"SELECT id, card, consent, kind, tries,
                (extract(epoch FROM due_at) * 1000000)::bigint AS "due!",
                (extract(epoch FROM try_ends_at) * 1000000)::bigint AS ends,
                (extract(epoch FROM failing_since) * 1000000)::bigint AS failing_since
            FROM effects WHERE org = $1 AND id = $2"#,
            org,
            row_of(id)
        )
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        Ok((unit, row.as_ref().map(kept).transpose()?.flatten()))
    }

    async fn lock_effect(
        &self,
        mut unit: Transaction,
        key: EffectKey,
    ) -> Result<(Transaction, Option<KeptEffect>), Failure> {
        let org = self.ours(&unit)?;
        unit.take(EFFECTS, &lock_of(key)).map_err(|_| {
            Failure::Misused(
                "The lock of an effect came after a lock or a time that comes after it.",
            )
        })?;
        let owner = Owner::of(key);
        let row = sqlx::query_as!(
            Row,
            r#"SELECT id, card, consent, kind, tries,
                (extract(epoch FROM due_at) * 1000000)::bigint AS "due!",
                (extract(epoch FROM try_ends_at) * 1000000)::bigint AS ends,
                (extract(epoch FROM failing_since) * 1000000)::bigint AS failing_since
            FROM effects
            WHERE org = $1 AND (card = $2 OR consent = $3) AND kind = $4 FOR UPDATE"#,
            org,
            owner.card,
            owner.consent,
            key.kind().number()
        )
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        Ok((unit, row.as_ref().map(kept).transpose()?.flatten()))
    }

    async fn owe(
        &self,
        mut unit: Transaction,
        key: EffectKey,
        at: Time,
    ) -> Result<Transaction, Failure> {
        let org = self.ours(&unit)?;
        locked(&unit, key)?;
        let (owner, due) = (Owner::of(key), written(at)?);
        let owed = sqlx::query!(
            "INSERT INTO effects (org, card, consent, kind, due_at)
            VALUES ($1, $2, $3, $4, timestamptz 'epoch' + $5::bigint * interval '1 second' + $6::bigint * interval '1 microsecond')
            ON CONFLICT DO NOTHING",
            org,
            owner.card,
            owner.consent,
            key.kind().number(),
            due.seconds,
            due.micros
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        found(
            owed.rows_affected(),
            "`owe` came for a card, or a consent, that owes an effect of that kind already.",
        )?;
        Ok(unit)
    }

    async fn keep_effect(
        &self,
        mut unit: Transaction,
        effect: &KeptEffect,
    ) -> Result<Transaction, Failure> {
        let org = self.ours(&unit)?;
        locked(&unit, effect.key)?;
        let tries = i32::try_from(effect.tries)
            .map_err(|_| Failure::Misused("An effect's tries are more than the store keeps."))?;
        let due = written(effect.due)?;
        let ends = effect.ends.map(written).transpose()?;
        let since = effect.failing_since.map(written).transpose()?;
        let updated = sqlx::query!(
            "UPDATE effects
            SET tries = $3,
                due_at = timestamptz 'epoch' + $4::bigint * interval '1 second' + $5::bigint * interval '1 microsecond',
                try_ends_at = timestamptz 'epoch' + $6::bigint * interval '1 second' + $7::bigint * interval '1 microsecond',
                failing_since = timestamptz 'epoch' + $8::bigint * interval '1 second' + $9::bigint * interval '1 microsecond'
            WHERE org = $1 AND id = $2",
            org,
            row_of(effect.id),
            tries,
            due.seconds,
            due.micros,
            ends.map(|ends| ends.seconds),
            ends.map(|ends| ends.micros),
            since.map(|since| since.seconds),
            since.map(|since| since.micros)
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        found(
            updated.rows_affected(),
            "`keep_effect` came for an effect that the store does not keep.",
        )?;
        Ok(unit)
    }

    async fn remove_effect(
        &self,
        mut unit: Transaction,
        effect: &KeptEffect,
    ) -> Result<Transaction, Failure> {
        let org = self.ours(&unit)?;
        locked(&unit, effect.key)?;
        let removed = sqlx::query!(
            "DELETE FROM effects WHERE org = $1 AND id = $2",
            org,
            row_of(effect.id)
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        found(
            removed.rows_affected(),
            "`remove_effect` came for an effect that the store does not keep.",
        )?;
        Ok(unit)
    }

    async fn due_effects(
        &self,
        at: Time,
        rest: Option<Time>,
        limit: NonZeroU16,
    ) -> Result<Vec<KeptEffect>, Failure> {
        let kinds = tried_at(at, rest);
        let at = written(at)?;
        let mut reading = self.database.begin().await.map_err(read)?;
        let rows = sqlx::query_as!(
            Row,
            r#"SELECT id, card, consent, kind, tries,
                (extract(epoch FROM due_at) * 1000000)::bigint AS "due!",
                (extract(epoch FROM try_ends_at) * 1000000)::bigint AS ends,
                (extract(epoch FROM failing_since) * 1000000)::bigint AS failing_since
            FROM effects
            WHERE org = $1 AND kind = ANY($2)
            AND GREATEST(due_at, try_ends_at) <= timestamptz 'epoch' + $3::bigint * interval '1 second' + $4::bigint * interval '1 microsecond'
            ORDER BY GREATEST(due_at, try_ends_at), id LIMIT $5"#,
            self.database.key().as_str(),
            kinds.as_slice(),
            at.seconds,
            at.micros,
            i64::from(limit.get())
        )
        .fetch_all(reading.connection())
        .await
        .map_err(|error| of(&error))?;
        reading.finish().await.map_err(read)?;
        rows.iter()
            .filter_map(|row| kept(row).transpose())
            .collect()
    }
}

/// Returns each organisation that owes an effect whose next try may begin by the time of `reading`, once, but for one that waits where the forge rests until `rest` and that is after that time, as the cell's `organisations_due` says: `reading` is bound to no organisation, so that it gives every organisation's effects to the platform's database role, by the row rule's read across organisations, and to the tables' owner, which no row rule binds.
///
/// # Errors
///
/// [`Failure::Misused`] where that time is before the least that the store keeps; [`Failure::Corrupt`] where the clock reads past what a time holds, or a row's organisation is no organisation's id; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn organisations_due(
    reading: &mut Transaction,
    rest: Option<Time>,
) -> Result<Vec<OrganisationId>, Failure> {
    let at = time(reading.time().await.map_err(read)?)?;
    let kinds = tried_at(at, rest);
    let at = written(at)?;
    let orgs = sqlx::query_scalar!(
        "SELECT DISTINCT org FROM effects
        WHERE kind = ANY($1)
        AND GREATEST(due_at, try_ends_at) <= timestamptz 'epoch' + $2::bigint * interval '1 second' + $3::bigint * interval '1 microsecond'",
        kinds.as_slice(),
        at.seconds,
        at.micros
    )
    .fetch_all(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    orgs.iter().map(|org| organisation(org)).collect()
}

/// Returns the number of each kind of which a try may begin at `at`, where the forge rests until `rest`, as [`EffectKind::tried_at`] says: what a statement holds a row's kind to.
fn tried_at(at: Time, rest: Option<Time>) -> Vec<i16> {
    let kinds = EffectKind::tried_at(at, rest);
    kinds.into_iter().map(EffectKind::number).collect()
}

/// An effect's row, as each statement that reads one takes it, its times in microseconds since 1970.
struct Row {
    /// Its id.
    id: Uuid,
    /// The card that owes it, where one does.
    card: Option<Uuid>,
    /// The consent that owes it, where one does.
    consent: Option<Uuid>,
    /// The number of its kind.
    kind: i16,
    /// How many tries of it have begun.
    tries: i32,
    /// When it is due.
    due: i64,
    /// When the try that began last ends, where nothing settled it.
    ends: Option<i64>,
    /// Since when its tries fail.
    failing_since: Option<i64>,
}

/// Returns the effect that `row` holds: none where a newer program gave its kind.
///
/// # Errors
///
/// [`Failure::Corrupt`] where who owes it is not who its kind is owed by, its tries are no count, or one of its times does not read.
fn kept(row: &Row) -> Result<Option<KeptEffect>, Failure> {
    let Some(kind) = EffectKind::of(row.kind) else {
        return Ok(None);
    };
    let key = match kind {
        EffectKind::ReadPulls => {
            let card = row.card.map(CardId::from_uuid);
            card.map(EffectKey::ReadPulls)
        }
        EffectKind::BindInstallation => {
            let consent = row.consent.map(ConsentId::from_uuid);
            consent.map(EffectKey::BindInstallation)
        }
    };
    let key = key.ok_or_else(|| {
        Failure::Corrupt(format!(
            "An effect of the kind {} is kept as owed by what owes none of that kind.",
            row.kind
        ))
    })?;
    let tries = u32::try_from(row.tries).map_err(|_| {
        Failure::Corrupt(format!(
            "An effect's tries are kept as {}, which counts none.",
            row.tries
        ))
    })?;
    Ok(Some(KeptEffect {
        id: EffectId::numbered(row.id.as_u128()),
        key,
        tries,
        due: time(row.due)?,
        ends: row.ends.map(time).transpose()?,
        failing_since: row.failing_since.map(time).transpose()?,
    }))
}

/// Returns the id of an effect's row, `id`, as the column holds it.
const fn row_of(id: EffectId) -> Uuid {
    Uuid::from_u128(id.number())
}

/// Who owes an effect, as its row's two columns hold it: one of them, and never both.
struct Owner {
    /// The card that owes it.
    card: Option<Uuid>,
    /// The consent that owes it.
    consent: Option<Uuid>,
}

impl Owner {
    /// Returns who owes the effect known by `key`.
    const fn of(key: EffectKey) -> Self {
        match key {
            EffectKey::ReadPulls(card) => Self {
                card: Some(card.as_uuid()),
                consent: None,
            },
            EffectKey::BindInstallation(consent) => Self {
                card: None,
                consent: Some(consent.as_uuid()),
            },
        }
    }
}

/// Returns the key of the lock of the effect known by `key`: the id of the card, or of the consent, that owes it, then its kind's number.
fn lock_of(key: EffectKey) -> Vec<u8> {
    let owner = match key {
        EffectKey::ReadPulls(card) => card.as_uuid(),
        EffectKey::BindInstallation(consent) => consent.as_uuid(),
    };
    let kind = key.kind().number();
    [owner.as_bytes().as_slice(), &kind.to_be_bytes()].concat()
}

/// Answers whether `unit` has locked the effect known by `key`, and [`Failure::Misused`] where it has not.
fn locked(unit: &Transaction, key: EffectKey) -> Result<(), Failure> {
    if unit.taken(EFFECTS, &lock_of(key)) {
        return Ok(());
    }
    Err(Failure::Misused(
        "An effect was written in a unit that has not locked it.",
    ))
}

/// Answers whether a statement found the effect that it writes, by the `rows` that it changed, and [`Failure::Misused`] with `misused` where it changed none.
const fn found(rows: u64, misused: &'static str) -> Result<(), Failure> {
    if rows == 0 {
        return Err(Failure::Misused(misused));
    }
    Ok(())
}
