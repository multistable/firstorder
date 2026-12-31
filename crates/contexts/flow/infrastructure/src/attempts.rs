// SPDX-License-Identifier: Apache-2.0
//! The attempts' side of the store on Postgres: each attempt that is offered, claimed, or asked to go and not yet gone, with its work order, each call in a unit of the board's store of the organisation. The same store meets the turn hosts' side, in `turn_hosts`, and the readers', in `readers`.

mod readers;
mod turn_hosts;

use std::num::NonZeroU32;

use flow_domain::{Attempt, KeptAttempt};
use flow_ports::{Attempts, Failure, KeptOffer, NOT_THE_ATTEMPTS_ORGANISATIONS, OfferTo};
use pg::{Bound, Failure as Postgres, Transaction};
use uuid::Uuid;
use wire::Time;
use wire::board::CardId;
use wire::flow::{AttemptNumber, AttemptRef, SignedOrder, TurnNumber, UsdMicros, WorkOrder};
use wire::object::Id;

use crate::columns::{time, written};
use crate::failures::{of, read};
use crate::offers;
use crate::steps::{ATTEMPTS, fenced};

/// How often `lock_attempts` reads a card's attempts at most. It answers once two reads in a row name the same, so the third is the last that may.
const READS: u8 = 3;

/// The code by which Postgres says that it ended a transaction to break a deadlock.
const DEADLOCK_DETECTED: &str = "40P01";

/// The flow's store of the attempts of an organisation's turns on a Postgres database whose shape [`migrate`](crate::migrate) made, of the one organisation that its database is bound to. Every statement names the organisation as well, so that a database role that owns the tables, which no row rule binds, still reaches no other's rows.
pub struct PostgresAttempts {
    /// The database, bound to the store's organisation by its id as its key.
    database: Bound,
}

impl PostgresAttempts {
    /// Returns the store of the attempts of the organisation that `database` is bound to, by its id as its key. It is built from a bound database alone: one bound to none is refused as it is built. Of these two, the first compiles, since it binds the database first, and the second, which does not, is refused:
    ///
    /// ```
    /// fn built(database: pg::Database) -> firstorder_flow_infrastructure::PostgresAttempts {
    ///     let database = pg::Bound::new(database, pg::Key::read("acme").unwrap());
    ///     firstorder_flow_infrastructure::PostgresAttempts::new(database)
    /// }
    /// ```
    ///
    /// ```compile_fail,E0308
    /// fn built(database: pg::Database) -> firstorder_flow_infrastructure::PostgresAttempts {
    ///     firstorder_flow_infrastructure::PostgresAttempts::new(database)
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
    /// [`Failure::Misused`] of [`NOT_THE_ATTEMPTS_ORGANISATIONS`] where `unit` is bound to no organisation, or to another.
    fn ours(&self, unit: &Transaction) -> Result<&str, Failure> {
        if !self.database.binds(unit) {
            return Err(Failure::Misused(NOT_THE_ATTEMPTS_ORGANISATIONS));
        }
        Ok(self.database.key().as_str())
    }
}

impl Attempts for PostgresAttempts {
    type Unit = Transaction;

    async fn lock_attempts(
        &self,
        mut unit: Transaction,
        card: CardId,
    ) -> Result<(Transaction, Vec<KeptAttempt>), Failure> {
        let org = self.ours(&unit)?;
        unit.take(ATTEMPTS, card.as_uuid().as_bytes())
            .map_err(|_| {
                Failure::Misused(
                    "The lock of a card's attempts came after a lock or a time that comes after it.",
                )
            })?;
        let mut before = None;
        for _ in 0..READS {
            sqlx::query_scalar!(
                "SELECT turn FROM attempts WHERE org = $1 AND card = $2 ORDER BY turn FOR UPDATE",
                org,
                card.as_uuid()
            )
            .fetch_all(unit.connection())
            .await
            .map_err(|error| tied(&error))?;
            // The attempts are read in a statement after the lock's, so that a unit that waited
            // for the lock reads the attempts that the unit before it kept. One that it offered
            // is not locked yet, so the unit locks and reads again.
            let kept = of_card(&mut unit, org, card).await?;
            let named: Vec<_> = kept.iter().map(|kept| kept.attempt).collect();
            if before.as_ref() == Some(&named) {
                return Ok((unit, kept));
            }
            before = Some(named);
        }
        Err(Failure::Busy)
    }

    async fn offer_to(&self, mut unit: Transaction) -> Result<(Transaction, OfferTo), Failure> {
        let org = self.ours(&unit)?;
        let row = sqlx::query!(
            r#"SELECT EXISTS (
                    SELECT FROM organisation_flow WHERE org = $1 AND paused_since IS NOT NULL
                ) AS "paused!",
                (
                    SELECT id FROM pools WHERE org = $1 ORDER BY made LIMIT 1
                ) AS pool"#,
            org
        )
        .fetch_one(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        if row.paused {
            return Ok((unit, OfferTo::Paused));
        }
        let pool = row.pool.map(Id::try_from).transpose();
        let pool = pool.map_err(|refusal| Failure::Corrupt(refusal.to_string()))?;
        Ok((unit, pool.map_or(OfferTo::NoPool, OfferTo::Pool)))
    }

    async fn keep_offer(
        &self,
        mut unit: Transaction,
        order: &WorkOrder,
        at: Time,
    ) -> Result<Option<Transaction>, Failure> {
        let org = self.ours(&unit)?;
        if order.org.as_str() != org {
            return Err(Failure::Misused(
                "`keep_offer` came with a work order of another organisation than the store's.",
            ));
        }
        locked(
            &unit,
            order.card,
            "`keep_offer` came in a unit that has not locked the card's attempts.",
        )?;
        fenced(&unit, "`keep_offer` came in a unit that was not fenced.")?;
        let at = written(at)?;
        let unwritten = |_| Failure::Corrupt("A work order does not write.".to_owned());
        let text = serde_json::to_string(order).map_err(unwritten)?;
        // A kind is a text, one that this program does not know too.
        let kind = serde_json::to_value(&order.kind).map_err(unwritten)?;
        let kept = sqlx::query!(
            "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7::text::json,
                timestamptz 'epoch' + $8::bigint * interval '1 second' + $9::bigint * interval '1 microsecond')
            ON CONFLICT (org, card, turn) DO NOTHING",
            org,
            order.card.as_uuid(),
            i64::from(order.turn.get().get()),
            i64::from(order.attempt.get().get()),
            kind.as_str(),
            order.pool.as_str(),
            text,
            at.seconds,
            at.micros
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        Ok((kept.rows_affected() > 0).then_some(unit))
    }

    async fn offer_of(
        &self,
        mut unit: Transaction,
        card: CardId,
    ) -> Result<(Transaction, Option<KeptOffer>), Failure> {
        let org = self.ours(&unit)?;
        let offer = offers::offer_of(&mut unit, org, card).await?;
        Ok((unit, offer))
    }

    async fn unsigned(&self, mut unit: Transaction) -> Result<(Transaction, Vec<CardId>), Failure> {
        let org = self.ours(&unit)?;
        let cards = offers::unsigned(&mut unit, org).await?;
        Ok((unit, cards))
    }

    async fn keep_signature(
        &self,
        mut unit: Transaction,
        attempt: AttemptRef,
        signed: &SignedOrder,
    ) -> Result<Transaction, Failure> {
        let org = self.ours(&unit)?;
        guarded(
            &unit,
            attempt.card,
            "`keep_signature` came in a unit that has not locked the card's attempts.",
            "`keep_signature` came in a unit that was not fenced.",
        )?;
        offers::keep_signature(&mut unit, org, attempt, signed).await?;
        Ok(unit)
    }

    async fn remove_offer(
        &self,
        mut unit: Transaction,
        card: CardId,
        turn: TurnNumber,
    ) -> Result<Transaction, Failure> {
        let org = self.ours(&unit)?;
        locked(
            &unit,
            card,
            "`remove_offer` came in a unit that has not locked the card's attempts.",
        )?;
        fenced(&unit, "`remove_offer` came in a unit that was not fenced.")?;
        let removed = sqlx::query!(
            "DELETE FROM attempts WHERE org = $1 AND card = $2 AND turn = $3 AND runner IS NULL",
            org,
            card.as_uuid(),
            i64::from(turn.get().get())
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        if removed.rows_affected() == 0 {
            return Err(Failure::Misused(
                "`remove_offer` came for a turn of which the store keeps no attempt that no pool claimed.",
            ));
        }
        Ok(unit)
    }

    async fn remove_gone(
        &self,
        mut unit: Transaction,
        attempt: AttemptRef,
    ) -> Result<Transaction, Failure> {
        let org = self.ours(&unit)?;
        locked(
            &unit,
            attempt.card,
            "`remove_gone` came in a unit that has not locked the card's attempts.",
        )?;
        fenced(&unit, "`remove_gone` came in a unit that was not fenced.")?;
        let removed = sqlx::query!(
            "DELETE FROM attempts
            WHERE org = $1 AND card = $2 AND turn = $3 AND attempt = $4 AND runner IS NOT NULL",
            org,
            attempt.card.as_uuid(),
            i64::from(attempt.turn.get().get()),
            i64::from(attempt.attempt.get().get())
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        if removed.rows_affected() == 0 {
            return Err(Failure::Misused(
                "`remove_gone` came for an attempt that the store does not keep as one that a pool claimed.",
            ));
        }
        Ok(unit)
    }

    async fn keep_stopped(
        &self,
        mut unit: Transaction,
        card: CardId,
        turn: TurnNumber,
        since: Time,
    ) -> Result<Transaction, Failure> {
        let org = self.ours(&unit)?;
        guarded(
            &unit,
            card,
            "`keep_stopped` came in a unit that has not locked the card's attempts.",
            "`keep_stopped` came in a unit that was not fenced.",
        )?;
        let since = written(since)?;
        let stopped = sqlx::query!(
            "UPDATE attempts
            SET stopped_at = timestamptz 'epoch' + $4::bigint * interval '1 second' + $5::bigint * interval '1 microsecond'
            WHERE org = $1 AND card = $2 AND turn = $3 AND runner IS NOT NULL",
            org,
            card.as_uuid(),
            i64::from(turn.get().get()),
            since.seconds,
            since.micros
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        found(
            stopped.rows_affected(),
            "`keep_stopped` came for a turn of which the store keeps no attempt that a pool claimed.",
        )?;
        Ok(unit)
    }

    async fn keep_lapsed(
        &self,
        mut unit: Transaction,
        card: CardId,
        turn: TurnNumber,
        since: Time,
    ) -> Result<Transaction, Failure> {
        let org = self.ours(&unit)?;
        guarded(
            &unit,
            card,
            "`keep_lapsed` came in a unit that has not locked the card's attempts.",
            "`keep_lapsed` came in a unit that was not fenced.",
        )?;
        let since = written(since)?;
        let lapsed = sqlx::query!(
            "UPDATE attempts
            SET lapsed_at = timestamptz 'epoch' + $4::bigint * interval '1 second' + $5::bigint * interval '1 microsecond'
            WHERE org = $1 AND card = $2 AND turn = $3 AND runner IS NOT NULL",
            org,
            card.as_uuid(),
            i64::from(turn.get().get()),
            since.seconds,
            since.micros
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        found(
            lapsed.rows_affected(),
            "`keep_lapsed` came for a turn of which the store keeps no attempt that a pool claimed.",
        )?;
        Ok(unit)
    }
}

/// Reads the driver's `error` of a statement that locks the attempts of a card, or those that a pool claimed, as the store's: a deadlock is [`Failure::Busy`], and every other failure is read as anywhere.
pub(crate) fn tied(error: &sqlx::Error) -> Failure {
    let failure = Postgres::of(error);
    // A unit that locks again holds the rows of its first lock, and so takes the rows out of
    // their order by turn: it can wait for a unit that waits for it, another that locks the
    // card's attempts, or one that locks a pool's. Postgres ends either of the two, the one that
    // is at its first lock too, and a new unit may succeed. No other statement locks out of
    // order, so a deadlock anywhere else means that a unit broke the order, and is read as
    // anywhere.
    if let Postgres::Reported {
        code: Some(code),
        words: _,
    } = &failure
        && code == DEADLOCK_DETECTED
    {
        return Failure::Busy;
    }
    read(failure)
}

/// Reads the attempts of `card` that the organisation `org` keeps, by their turn, and locks none.
///
/// # Errors
///
/// [`Failure::Corrupt`] where a row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
async fn of_card(
    unit: &mut Transaction,
    org: &str,
    card: CardId,
) -> Result<Vec<KeptAttempt>, Failure> {
    let rows = sqlx::query!(
        r#"SELECT turn, attempt, runner IS NOT NULL AS "claimed!", lapsed_at IS NOT NULL AS "lapsed!",
            started_at IS NOT NULL AS "started!",
            (extract(epoch FROM heard_at) * 1000000)::bigint AS heard,
            (extract(epoch FROM stopped_at) * 1000000)::bigint AS stopped, spend
        FROM attempts WHERE org = $1 AND card = $2 ORDER BY turn"#,
        org,
        card.as_uuid()
    )
    .fetch_all(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    let mut kept = Vec::new();
    for row in rows {
        let attempt = named(card.as_uuid(), row.turn, row.attempt)?;
        let says = Row {
            claimed: row.claimed,
            lapsed: row.lapsed,
            started: row.started,
            heard: row.heard,
            stopped: row.stopped,
            spend: row.spend,
        };
        kept.push(as_kept(attempt, says)?);
    }
    Ok(kept)
}

/// What an attempt's row says of where the attempt is, as each statement that reads one takes it. Its fields are named where a row is read, so that neither of two that are alike is taken for the other.
#[derive(Clone, Copy)]
pub(crate) struct Row {
    /// Whether a pool claimed it.
    pub(crate) claimed: bool,
    /// Whether its claim lapsed.
    pub(crate) lapsed: bool,
    /// Whether it reported.
    pub(crate) started: bool,
    /// When its claim was last heard of, in microseconds since 1970, where a pool claimed it.
    pub(crate) heard: Option<i64>,
    /// Since when it is stopped, in microseconds since 1970, where it is.
    pub(crate) stopped: Option<i64>,
    /// What it had spent at its last report, in millionths of a US dollar, where it reported.
    pub(crate) spend: Option<i64>,
}

/// Returns `attempt` where `row`, its own, says that it is: offered until a pool claims it, from then on claimed, and started once it reported, or leaving once its claim lapsed or its turn was stopped, whether it reported or not. The engine's read, a pool's call and a turn host's request each read a row here, so that none can take for claimed what another takes for started or for leaving.
///
/// # Errors
///
/// [`Failure::Corrupt`] where one of the row's times does not read, or its spend is no amount: below 0, or past what an amount holds.
pub(crate) fn as_kept(attempt: AttemptRef, row: Row) -> Result<KeptAttempt, Failure> {
    let is = if !row.claimed {
        Attempt::Offered
    } else if row.lapsed || row.stopped.is_some() {
        Attempt::Leaving
    } else if row.started {
        Attempt::Started
    } else {
        Attempt::Claimed
    };
    let amount = |spend: i64| {
        let amount = u64::try_from(spend).ok().and_then(UsdMicros::new);
        amount.ok_or_else(|| {
            Failure::Corrupt(format!(
                "An attempt of the card `{}` keeps a spend of {spend}, which is no amount.",
                attempt.card
            ))
        })
    };
    Ok(KeptAttempt {
        attempt,
        is,
        heard: row.heard.map(time).transpose()?,
        stopped: row.stopped.map(time).transpose()?,
        spent: row.spend.map(amount).transpose()?,
    })
}

/// Answers whether `unit` has locked the attempts of `card`, and [`Failure::Misused`] with `misused` where it has not.
fn locked(unit: &Transaction, card: CardId, misused: &'static str) -> Result<(), Failure> {
    if unit.taken(ATTEMPTS, card.as_uuid().as_bytes()) {
        return Ok(());
    }
    Err(Failure::Misused(misused))
}

/// Answers whether `unit` may write of an attempt of `card` that the store keeps: [`Failure::Misused`] with `unlocked` where it has not locked the card's attempts, and with `unfenced` where it was not fenced.
fn guarded(
    unit: &Transaction,
    card: CardId,
    unlocked: &'static str,
    unfenced: &'static str,
) -> Result<(), Failure> {
    locked(unit, card, unlocked)?;
    fenced(unit, unfenced)
}

/// Answers whether a statement that keeps that an attempt is to go found it, by the `rows` that it changed, and [`Failure::Misused`] with `misused` where it changed none.
const fn found(rows: u64, misused: &'static str) -> Result<(), Failure> {
    if rows == 0 {
        return Err(Failure::Misused(misused));
    }
    Ok(())
}

/// Returns the attempt that a row names by its card, its turn and its number.
///
/// # Errors
///
/// [`Failure::Corrupt`] where `turn` or `attempt` numbers none: below 1, or past what a number holds.
pub(crate) fn named(card: Uuid, turn: i64, attempt: i64) -> Result<AttemptRef, Failure> {
    let card = CardId::from_uuid(card);
    Ok(AttemptRef {
        card,
        turn: TurnNumber::new(number(card, turn)?),
        attempt: AttemptNumber::new(number(card, attempt)?),
    })
}

/// Returns the number of a turn or of an attempt that a row of `card` holds as `number`.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it numbers none: below 1, or past what a number holds.
fn number(card: CardId, number: i64) -> Result<NonZeroU32, Failure> {
    u32::try_from(number)
        .ok()
        .and_then(NonZeroU32::new)
        .ok_or_else(|| {
            Failure::Corrupt(format!(
                "An attempt of the card `{card}` keeps the number {number}, which numbers no turn and no attempt."
            ))
        })
}
