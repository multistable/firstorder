// SPDX-License-Identifier: Apache-2.0
//! The board's history of migrations, which brings a database to the shape that the store's queries were described against.

use board_ports::Failure;
use pg::{Database, DatabaseRoles, Failure as Postgres, Fit, Unmigrated};

use uuid::Uuid;

use crate::failures::{of, read, unmigrated};
use crate::log;

/// The table that keeps which of the board's migrations a database has run: the board's own, so that it numbers its migrations from 1, and named so since its first migration. A run of the migrations takes the lock of this name first, which the tests' empty database holds by it.
pub const HISTORY: &str = "board_migrations";

/// The version of the migration from which each line is kept with its digest, which refuses a log that holds a line already.
pub const DIGESTS: i64 = 9;

/// The code that the migration [`DIGESTS`] raises where it refuses a log, which no failure of Postgres's own carries.
const REFUSED: &str = "UD001";

/// Why the migration [`DIGESTS`] refuses a log, in the program's own sentence.
const UNDIGESTED: &str = "Its log holds lines that were kept without a digest, and a digest given to them now would vouch for nothing.";

/// Why the board's migrations do not run on a database, from a closed set. The migrations of a run that did not end well are kept together or not at all; where they are, so are the cards that it had filled by then, as [`migrate`] says, and the next run goes on from there. Until one ends well, [`fits`] says that the database fits, and a card that is not filled is in no list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotMigrated {
    /// The database's log holds lines that a release before kept without a digest, as the sentence says: no run brings it to the board's shape. The caller says the sentence, and that the log begins again on a new, empty database.
    Undigested(&'static str),
    /// The store failed, or the history that the database keeps does not fit the migrations.
    Failed(Failure),
}

/// Reads whether [`migrate`] would refuse the log that `database` holds, and writes nothing: a caller that runs another context's migrations first asks it before them, so that a database that is refused is left as it was. A line may still be kept between the two, and then [`migrate`] refuses it.
///
/// # Errors
///
/// [`NotMigrated::Undigested`] where the log holds a line and the history lacks the migration that gives each line its digest; [`NotMigrated::Failed`] as [`fits`] fails.
pub async fn migratable(database: &Database) -> Result<(), NotMigrated> {
    let digested = match fits(database).await.map_err(NotMigrated::Failed)? {
        Fit::Behind { versions } => !versions.contains(&DIGESTS),
        // A database that keeps no history of the board's keeps no log either.
        Fit::Fits | Fit::Unkept { versions: _ } => true,
    };
    if digested {
        return Ok(());
    }
    let failed = |failure| NotMigrated::Failed(read(failure));
    let mut reading = database.begin().await.map_err(failed)?;
    let holds = sqlx::query_scalar!(r#"SELECT EXISTS (SELECT FROM events) AS "holds!""#)
        .fetch_one(reading.connection())
        .await
        .map_err(|error| NotMigrated::Failed(of(&error)))?;
    reading.finish().await.map_err(failed)?;
    if holds {
        return Err(NotMigrated::Undigested(UNDIGESTED));
    }
    Ok(())
}

/// Runs each migration of the board, from the crate's folder `migrations`, that `database` has not run, in one transaction, and keeps them together, as `firstorder-pg`'s `migrate` says: two runs at once take turns, and the second runs nothing again. The migrations put the row rule on each of the board's tables, and grant the database roles of `roles`, the callers' and the platform's, what each may do of them, as the board's page states it. A server that runs as one role, as the migrations' database role, names that role for both, as the role that its database names.
///
/// Once they are kept, it gives each card whose row lacks what a list tells of a card, or which of its asks wait, as one that a release before kept, what its lines say, a few cards at a time, each few kept as they end: so a run that did not end is taken on by the next, and a run that finds none does nothing. A card that holds a line that this program cannot read is left as it is, and stops nothing.
///
/// # Errors
///
/// [`NotMigrated::Undigested`] where the log holds a line that was kept without a digest. Else [`NotMigrated::Failed`]: [`Failure::Busy`] where the lock or a connection was not given in time, and [`Failure::Lost`] as anywhere; [`Failure::Corrupt`] where a migration fails, with Postgres's code, as one that grants does where `roles` names an empty name, or where the history that the database keeps does not fit the board's migrations, as one that was run and has since changed.
pub async fn migrate(database: &Database, roles: DatabaseRoles<'_>) -> Result<(), NotMigrated> {
    pg::migrate(database, HISTORY, sqlx::migrate!(), &roles.told())
        .await
        .map_err(refused)?;
    listed(database).await.map_err(NotMigrated::Failed)
}

/// Gives each card of `database` whose row lacks what a list tells of it, or which of its asks wait, what its lines say, as [`migrate`] says, each organisation's by their ids, at most 200 in one transaction: so few that a unit that waits for one of them waits for a moment.
async fn listed(database: &Database) -> Result<(), Failure> {
    let mut reading = database.begin().await.map_err(read)?;
    let organisations = sqlx::query_scalar!(
        "SELECT DISTINCT org FROM cards WHERE created IS NULL OR asks IS NULL ORDER BY org"
    )
    .fetch_all(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    reading.finish().await.map_err(read)?;
    for org in organisations {
        let mut after: Option<Uuid> = None;
        loop {
            let mut unit = database.begin().await.map_err(read)?;
            let cards = sqlx::query_scalar!(
                "SELECT id FROM cards
                WHERE org = $1 AND (created IS NULL OR asks IS NULL)
                    AND ($2::uuid IS NULL OR id > $2)
                ORDER BY id LIMIT 200 FOR UPDATE",
                org,
                after
            )
            .fetch_all(unit.connection())
            .await
            .map_err(|error| of(&error))?;
            log::list(&mut unit, &org, &cards).await?;
            unit.finish().await.map_err(read)?;
            let Some(last) = cards.last() else { break };
            after = Some(*last);
        }
    }
    Ok(())
}

/// Reads why a run of the board's migrations did not end well, the refusal of the migration [`DIGESTS`] told apart by its code.
fn refused(run: Unmigrated) -> NotMigrated {
    if let Unmigrated::Failed(Postgres::Reported {
        code: Some(code),
        words: _,
    }) = &run
        && code == REFUSED
    {
        return NotMigrated::Undigested(UNDIGESTED);
    }
    NotMigrated::Failed(unmigrated(run))
}

/// Reads whether the history that `database` keeps fits the board's migrations, in a transaction that only reads, and writes nothing, as `firstorder-pg`'s `fits` says: `Fits` where each ran as it is now, later ones beside them or not, `Behind`, with the versions that have not run, where some have not, and `Unkept`, with every version, where the database keeps no history of the board's.
///
/// # Errors
///
/// [`Failure::Busy`] where a lock or a connection was not given in time, and [`Failure::Lost`] as anywhere; [`Failure::Corrupt`] where Postgres reports any other failure, with its code, or where the history does not fit the board's migrations, as [`migrate`] reads it.
pub async fn fits(database: &Database) -> Result<Fit, Failure> {
    pg::fits(database, HISTORY, sqlx::migrate!())
        .await
        .map_err(unmigrated)
}
