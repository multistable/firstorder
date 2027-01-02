// SPDX-License-Identifier: Apache-2.0
//! The statements of the tokens, which the store runs in a unit that it has seen is its organisation's: the tokens' lock, alone or with whether an owner holds a live one, a token kept for its bearer, an actor or a pool, one found and ended by its id, and the live ones listed; and a token's row, which it reads outside any unit.

use access_domain::token::{lasts, type_of, word};
use access_domain::{Bearer, Email, Hash, TokenEnding, TokenType};
use access_ports::{Failure, Found, KeptToken, Tokens};
use jiff::Timestamp;
use pg::Transaction;
use uuid::Uuid;
use wire::Time;
use wire::access::TokenId;
use wire::board::ActorId;

use crate::PostgresStore;
use crate::failures::{of, read};

/// The rank of the tokens' lock among a unit's steps: after the grants' lock and before the unit's time, as the board's store leaves room for. It has no key: the unit's organisation names it.
const TOKENS: u16 = 700;

/// Locks the tokens of the organisation `key` until `unit` ends.
///
/// # Errors
///
/// [`Failure::Misused`] where `unit` has taken a lock that comes after the tokens'; and the failure of a statement.
pub(crate) async fn lock(unit: &mut Transaction, key: &str) -> Result<(), Failure> {
    let late = "`lock_tokens` came after a lock that comes after the tokens'.";
    locked(unit, key, late).await?;
    Ok(())
}

/// Returns whether `unit` has locked its organisation's tokens, by [`lock`] or by [`live`].
pub(crate) fn held(unit: &Transaction) -> bool {
    unit.taken(TOKENS, &[])
}

/// Locks the tokens of the organisation `key` until `unit` ends, and returns the unit's time, read after the lock.
///
/// # Errors
///
/// [`Failure::Misused`], by the sentence `late`, which names the store's call that locks, where `unit` has taken a lock that comes after the tokens'; and the failure of a statement.
async fn locked(unit: &mut Transaction, key: &str, late: &'static str) -> Result<i64, Failure> {
    unit.take(TOKENS, &[]).map_err(|_| Failure::Misused(late))?;
    // The lock is the organisation's, so that one organisation's token waits for no other's.
    sqlx::query!(
        "SELECT FROM pg_advisory_xact_lock(hashtextextended('access tokens ' || $1::text, 0))",
        key
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    // The time is read after the lock, so that a unit that waited for it reads its time
    // after the unit before it ended.
    unit.time().await.map_err(read)
}

/// Locks the tokens of the organisation `key` until `unit` ends, and returns whether any actor there whose address is among `owners` holds one that has not ended by the unit's time.
///
/// # Errors
///
/// [`Failure::Misused`] where `unit` has taken a lock that comes after the tokens'; and the failure of a statement.
pub(crate) async fn live(
    unit: &mut Transaction,
    key: &str,
    owners: &[Email],
) -> Result<bool, Failure> {
    let late = "`live` came after a lock that comes after the tokens'.";
    let now = locked(unit, key, late).await?;
    let owners: Vec<String> = owners
        .iter()
        .map(|owner| owner.as_str().to_owned())
        .collect();
    sqlx::query_scalar!(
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
    .map_err(|error| of(&error))
}

impl Tokens for PostgresStore {
    async fn kept_token(
        &self,
        mut unit: Transaction,
        id: TokenId,
    ) -> Result<(Transaction, Option<KeptToken>), Failure> {
        let key = self.ours(&unit)?;
        let unlocked =
            "`kept_token` came in a unit that has not locked the tokens by `lock_tokens`.";
        let now = under_lock(&mut unit, unlocked).await?;
        let row = sqlx::query_as!(
            KeptRow,
            r#"SELECT id, actor, pool, kind,
                (extract(epoch FROM made) * 1000000)::bigint AS "made!",
                (extract(epoch FROM ends) * 1000000)::bigint AS "ends!"
            FROM tokens WHERE org = $1::text AND id = $2"#,
            key,
            id.as_uuid()
        )
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        let kept = row.map(|row| row.kept(now)).transpose()?;
        Ok((unit, kept))
    }

    async fn end_token(
        &self,
        mut unit: Transaction,
        id: TokenId,
    ) -> Result<(Transaction, KeptToken), Failure> {
        let key = self.ours(&unit)?;
        let unlocked =
            "`end_token` came in a unit that has not locked the tokens by `lock_tokens`.";
        let now = under_lock(&mut unit, unlocked).await?;
        let row = sqlx::query_as!(
            KeptRow,
            r#"UPDATE tokens SET ends = timestamptz 'epoch' + $3::bigint * interval '1 microsecond'
            WHERE org = $1::text AND id = $2
            AND ends > timestamptz 'epoch' + $3::bigint * interval '1 microsecond'
            RETURNING id, actor, pool, kind,
                (extract(epoch FROM made) * 1000000)::bigint AS "made!",
                (extract(epoch FROM ends) * 1000000)::bigint AS "ends!""#,
            key,
            id.as_uuid(),
            now
        )
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?
        .ok_or_else(|| {
            Failure::Corrupt(format!(
                "The token `{id}` was to be ended, and the organisation keeps no live token of that id."
            ))
        })?;
        let ended = row.kept(now)?;
        Ok((unit, ended))
    }

    async fn live_tokens(
        &self,
        mut unit: Transaction,
        whose: Option<ActorId>,
    ) -> Result<(Transaction, Vec<KeptToken>), Failure> {
        let key = self.ours(&unit)?;
        let now = unit.time().await.map_err(read)?;
        let rows = sqlx::query_as!(
            KeptRow,
            r#"SELECT id, actor, pool, kind,
                (extract(epoch FROM made) * 1000000)::bigint AS "made!",
                (extract(epoch FROM ends) * 1000000)::bigint AS "ends!"
            FROM tokens WHERE org = $1::text
            AND ends > timestamptz 'epoch' + $2::bigint * interval '1 microsecond'
            AND ($3::uuid IS NULL OR actor = $3) ORDER BY id"#,
            key,
            now,
            whose.map(ActorId::as_uuid)
        )
        .fetch_all(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        let live = rows.into_iter().map(|row| row.kept(now));
        Ok((unit, live.collect::<Result<_, _>>()?))
    }
}

/// Returns the time of `unit`, in microseconds since the Unix epoch, where it has locked its organisation's tokens, by [`lock`] or by [`live`].
///
/// # Errors
///
/// [`Failure::Misused`], by the sentence `unlocked`, which names the store's call, where it has not; and the failure of a statement.
async fn under_lock(unit: &mut Transaction, unlocked: &'static str) -> Result<i64, Failure> {
    if !held(unit) {
        return Err(Failure::Misused(unlocked));
    }
    unit.time().await.map_err(read)
}

/// Keeps the token of `hash` for `bearer` in the organisation `key`, at the unit's time, as long as its type lasts, and returns the id that the table draws for it.
///
/// # Errors
///
/// [`Failure::Misused`] where `unit` has not locked the tokens by [`lock`] or by [`live`]; [`Failure::Corrupt`] where `bearer` is an actor of another kind than its type of token is for; and the failure of a statement, which refuses an actor that the organisation does not keep, and a token that it keeps already.
pub(crate) async fn keep(
    unit: &mut Transaction,
    key: &str,
    hash: &Hash,
    bearer: &Bearer,
) -> Result<TokenId, Failure> {
    let unlocked = "`keep_token` came in a unit that has not locked the tokens by `lock_tokens`.";
    let made = under_lock(unit, unlocked).await?;
    let (actor, pool) = match bearer {
        Bearer::Laptop(actor) => {
            of_kind(unit, key, *actor, "person", "A token").await?;
            (Some(actor.as_uuid()), None)
        }
        Bearer::Automation(actor) => {
            of_kind(unit, key, *actor, "automation", "A token").await?;
            (Some(actor.as_uuid()), None)
        }
        Bearer::Pool(pool) => (None, Some(pool.as_str())),
    };
    let r#type = bearer.r#type();
    let id = sqlx::query_scalar!(
        "INSERT INTO tokens (org, hash, actor, pool, kind, made, ends) VALUES (
            $1::text, $2, $3, $4, $5,
            timestamptz 'epoch' + $6::bigint * interval '1 microsecond',
            timestamptz 'epoch' + $6::bigint * interval '1 microsecond'
                + $7::bigint * interval '1 second'
        )
        RETURNING id",
        key,
        &hash.bytes()[..],
        actor,
        pool,
        word(r#type),
        made,
        i64::from(lasts(r#type))
    )
    .fetch_one(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(TokenId::from_uuid(id))
}

/// Reads that `actor` is of `kind`, the one kind of actor that `what`, which is to be kept for it, is for, in the organisation `key`: so that no token of a person's is an automation's, nor the other way about, and the platform holds none, and that nobody but a person is invited or bound; an actor that the organisation does not keep is left to the reference to refuse.
///
/// # Errors
///
/// [`Failure::Corrupt`] where `actor` is of another kind; and the failure of the statement.
pub(crate) async fn of_kind(
    unit: &mut Transaction,
    key: &str,
    actor: ActorId,
    kind: &'static str,
    what: &'static str,
) -> Result<(), Failure> {
    let found = sqlx::query_scalar!(
        "SELECT kind FROM actors WHERE org = $1::text AND id = $2",
        key,
        actor.as_uuid()
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    match found {
        Some(found) if found != kind => Err(Failure::Corrupt(format!(
            "{what} for an actor of the kind `{kind}` was to be kept for {actor}, which is of the kind `{found}`."
        ))),
        Some(_) | None => Ok(()),
    }
}

/// A token's row, as its reading finds it.
pub(crate) struct Row {
    /// The actor whose token it is, where it is an actor's.
    actor: Option<Uuid>,
    /// The pool whose token it is, by its id, where it is a pool's.
    pool: Option<String>,
    /// The word of its type, in the column that keeps its first name.
    kind: String,
    /// When it was made, in microseconds since the Unix epoch.
    made: i64,
    /// When it ends, or ended, in the same.
    ends: i64,
    /// Whether it has not ended, by the database's clock.
    live: bool,
}

/// Returns the row of the token of `hash` in the organisation `key`, as `reading` reads it; none where the organisation keeps no such token.
///
/// # Errors
///
/// The failure of the statement.
pub(crate) async fn row(
    reading: &mut Transaction,
    key: &str,
    hash: &Hash,
) -> Result<Option<Row>, Failure> {
    sqlx::query_as!(
        Row,
        r#"SELECT actor, pool, kind,
            (extract(epoch FROM made) * 1000000)::bigint AS "made!",
            (extract(epoch FROM ends) * 1000000)::bigint AS "ends!",
            ends > clock_timestamp() AS "live!"
        FROM tokens WHERE org = $1::text AND hash = $2"#,
        key,
        &hash.bytes()[..]
    )
    .fetch_optional(reading.connection())
    .await
    .map_err(|error| of(&error))
}

impl Row {
    /// Returns what the store finds of the token.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where a live token's bearer does not read, as [`bearer`] says, or an ended one's type or a time of it does not.
    pub(crate) fn found(self) -> Result<Found, Failure> {
        if self.live {
            return bearer(&self.kind, self.actor, self.pool).map(Found::Live);
        }
        let (made, ends) = (at(self.made)?, at(self.ends)?);
        Ok(Found::Ended(TokenEnding::of(
            typed(&self.kind)?,
            made,
            ends,
        )))
    }
}

/// Returns the type (of a token) whose word in a token's row is `kind`.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it is no type's.
fn typed(kind: &str) -> Result<TokenType, Failure> {
    type_of(kind)
        .ok_or_else(|| Failure::Corrupt(format!("A token's type, `{kind}`, is no type's word.")))
}

/// Returns the time that a token's row writes as `micros`, in microseconds since the Unix epoch.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it is past what a time holds.
fn at(micros: i64) -> Result<Time, Failure> {
    Timestamp::from_microsecond(micros)
        .map(Time::from)
        .map_err(|_| Failure::Corrupt("A token's row holds a time past what one holds.".to_owned()))
}

/// Returns the bearer that a token's row says: the actor or the pool that it holds, as the word of its type says.
///
/// # Errors
///
/// [`Failure::Corrupt`] where the word is no type's, the pool's id does not read, or the row is not of its type's bearer alone, which the table's checks keep out.
fn bearer(kind: &str, actor: Option<Uuid>, pool: Option<String>) -> Result<Bearer, Failure> {
    let r#type = typed(kind)?;
    match (r#type, actor, pool) {
        (TokenType::Laptop, Some(actor), None) => Ok(Bearer::Laptop(ActorId::from_uuid(actor))),
        (TokenType::Automation, Some(actor), None) => {
            Ok(Bearer::Automation(ActorId::from_uuid(actor)))
        }
        (TokenType::Pool, None, Some(pool)) => pool.parse().map(Bearer::Pool).map_err(|_| {
            Failure::Corrupt(format!(
                "A token's pool, `{pool}`, does not read as a pool's id."
            ))
        }),
        (TokenType::Laptop | TokenType::Pool | TokenType::Automation, _, _) => {
            Err(Failure::Corrupt(format!(
                "A token of the type `{}` is not of its type's bearer alone: a laptop's and an automation's are an actor's, and a pool's a pool's.",
                word(r#type)
            )))
        }
    }
}

/// A token's row, as its id finds it in a unit.
struct KeptRow {
    /// Its id.
    id: Uuid,
    /// The actor whose token it is, where it is an actor's.
    actor: Option<Uuid>,
    /// The pool whose token it is, by its id, where it is a pool's.
    pool: Option<String>,
    /// The word of its type.
    kind: String,
    /// When it was made, in microseconds since the Unix epoch.
    made: i64,
    /// When it ends, or ended, in the same.
    ends: i64,
}

impl KeptRow {
    /// Returns what the row says, live where it ends after `now`, the unit's time in microseconds since the Unix epoch.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] as [`bearer`]'s, or where a time of it does not read.
    fn kept(self, now: i64) -> Result<KeptToken, Failure> {
        Ok(KeptToken {
            id: TokenId::from_uuid(self.id),
            bearer: bearer(&self.kind, self.actor, self.pool)?,
            made: at(self.made)?,
            ends: at(self.ends)?,
            live: self.ends > now,
        })
    }
}
