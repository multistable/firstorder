// SPDX-License-Identifier: Apache-2.0
//! A context's migrations, run under a history of its own: the tests' two migrations, in the folder `history` beside this file; and the keys of the roles that a crate's migrations are told, as its manifest declares them and as they read them.

use std::collections::BTreeSet;
use std::num::NonZeroU32;
use std::time::Duration;

use firstorder_pg::{
    Database, Failure, Misfit, TOLD, TestDatabase, Unfit, Unmigrated, migrate, told_declared,
    told_read,
};
use sqlx::migrate::Migrator;

use crate::fresh;

/// The history's table of the tests' migrations.
const HISTORY: &str = "tests_migrations";

/// Returns the tests' two migrations.
fn migrations() -> Migrator {
    sqlx::migrate!("tests/pg/history")
}

/// Returns whether `database` holds a table of the name `table`.
async fn holds(database: &Database, table: &str) -> bool {
    let mut reading = database.begin().await.unwrap();
    sqlx::query_scalar::<_, bool>("SELECT to_regclass($1) IS NOT NULL")
        .bind(table)
        .fetch_one(reading.connection())
        .await
        .unwrap()
}

/// Migrations run once on a database, each under its history, and a history that does not fit them is `Unfit`.
///
/// Scenario: the tests' migrations run on an empty database, and run again; then the checksum that the history keeps of the first migration is changed by hand, and they run once more.
///
/// Expected behavior:
/// - the first run makes both tables, and the history holds the migrations 1 and 2;
/// - the second does nothing, and ends well;
/// - the third is `Unfit`: the migration 1 has changed since it ran.
#[tokio::test]
async fn migrations_run_once_and_a_history_that_does_not_fit_them_is_unfit() {
    let test = fresh(Duration::from_secs(1), Duration::from_secs(10))
        .await
        .unwrap();
    let database = test.database();

    let first = migrate(database, HISTORY, migrations(), &[]).await;
    let made = (
        holds(database, "first").await,
        holds(database, "second").await,
    );
    let again = migrate(database, HISTORY, migrations(), &[]).await;
    let ran = test.versions(HISTORY).await.unwrap();
    test.kept("UPDATE tests_migrations SET checksum = '\\x00' WHERE version = 1")
        .await
        .unwrap();
    let changed = migrate(database, HISTORY, migrations(), &[]).await;
    test.remove().await.unwrap();

    assert_eq!((first, made, again), (Ok(()), (true, true), Ok(())));
    assert_eq!(ran, [1, 2]);
    assert_eq!(
        changed,
        Err(Unmigrated::Unfit(Unfit {
            history: HISTORY,
            version: 1,
            misfit: Misfit::Changed,
        }))
    );
}

/// A history that holds a later migration than the program's, which a newer release ran, fits them: a run leaves it as it is and runs nothing again, and a migration of the program's that has changed since it ran is still `Unfit`.
///
/// Scenario: the tests' migrations run on an empty database; then a newer release's migration 3 is kept in the history by hand, with a table of its own, and the migrations run again, twice; last, the checksum that the history keeps of the migration 1 is changed by hand, and they run once more.
///
/// Expected behavior:
/// - both runs after the migration 3 end well, and the history holds the migrations 1, 2 and 3;
/// - the last run is `Unfit`: the migration 1 has changed since it ran.
#[tokio::test]
async fn a_history_that_holds_a_later_migration_runs_nothing_again_and_a_changed_one_is_unfit() {
    let test = fresh(Duration::from_secs(1), Duration::from_secs(10))
        .await
        .unwrap();
    let database = test.database();
    let first = migrate(database, HISTORY, migrations(), &[]).await;
    test.kept(
        "CREATE TABLE third (n integer);
        INSERT INTO tests_migrations (version, description, success, checksum, execution_time)
        VALUES (3, 'third', true, '\\x03', 1)",
    )
    .await
    .unwrap();

    let runs = [
        migrate(database, HISTORY, migrations(), &[]).await,
        migrate(database, HISTORY, migrations(), &[]).await,
    ];
    let ran = test.versions(HISTORY).await.unwrap();
    test.kept("UPDATE tests_migrations SET checksum = '\\x00' WHERE version = 1")
        .await
        .unwrap();
    let changed = migrate(database, HISTORY, migrations(), &[]).await;
    test.remove().await.unwrap();

    assert_eq!((first, runs), (Ok(()), [Ok(()), Ok(())]));
    assert_eq!(ran, [1, 2, 3]);
    assert_eq!(
        changed,
        Err(Unmigrated::Unfit(Unfit {
            history: HISTORY,
            version: 1,
            misfit: Misfit::Changed,
        }))
    );
}

/// A migration that Postgres fails is `Failed`, with Postgres's code, and the run keeps nothing.
///
/// Scenario: an empty database already holds a table of the name `second`; the tests' migrations run on it.
///
/// Expected behavior:
/// - the run is `Failed`, with the code of a table that already exists, `42P07`;
/// - the database holds no table `first`, which the run made before it failed, and no history.
#[tokio::test]
async fn a_migration_that_postgres_fails_is_failed_with_its_code_and_keeps_nothing() {
    let test = fresh(Duration::from_secs(1), Duration::from_secs(10))
        .await
        .unwrap();
    let database = test.database();
    test.kept("CREATE TABLE second (n integer)").await.unwrap();

    let failed = migrate(database, HISTORY, migrations(), &[]).await;
    let left = (
        holds(database, "first").await,
        holds(database, HISTORY).await,
    );
    test.remove().await.unwrap();

    assert_eq!(reported(failed).as_deref(), Some("42P07"));
    assert_eq!(left, (false, false));
}

/// How long a run waits for the other's: 3 s, within the 4 s that a test may take, so that the run that waits for the other's migrations on a loaded machine still takes its turn.
const TURN: Duration = Duration::from_secs(3);

/// Two runs at once take turns, and each migration runs once.
///
/// Scenario: on an empty database whose units wait for a lock as [`TURN`] says, a session holds the lock that a run takes first, named by the history's table; two runs start, and the session ends once one of them waits for the lock.
///
/// Expected behavior:
/// - a run waits for the lock, which the server shows;
/// - both runs end well;
/// - the history holds each migration once, in order.
#[tokio::test]
async fn two_runs_at_once_take_turns_and_run_each_migration_once() {
    let test = fresh(TURN, Duration::from_secs(10)).await.unwrap();
    let database = test.database();
    let holding = test.hold(HISTORY).await.unwrap();

    let (first, second, ended) = tokio::join!(
        migrate(database, HISTORY, migrations(), &[]),
        migrate(database, HISTORY, migrations(), &[]),
        async {
            let waited = test.waiter().await.unwrap().is_some();
            (waited, holding.finish().await)
        },
    );
    let ran = test.versions(HISTORY).await.unwrap();
    test.remove().await.unwrap();

    assert_eq!(ended, (true, Ok(())));
    assert_eq!((first, second), (Ok(()), Ok(())));
    assert_eq!(ran, [1, 2]);
}

/// A run whose lock another session holds past the connection's wait is busy, and runs nothing.
///
/// Scenario: on an empty database whose connections wait 200 ms for a lock, a test holds the lock that a run takes first, named by the history's table; the migrations run.
///
/// Expected behavior:
/// - the run fails as `Busy`;
/// - once the lock is let go, the history holds no migration, and the run's tables are not made.
#[tokio::test]
async fn a_run_whose_lock_is_held_past_its_wait_is_busy() {
    let test = fresh(Duration::from_millis(200), Duration::from_secs(10))
        .await
        .unwrap();
    let database = test.database();
    let holding = test.hold(HISTORY).await.unwrap();

    let run = migrate(database, HISTORY, migrations(), &[]).await;
    holding.finish().await.unwrap();
    let made = holds(database, "first").await;
    test.remove().await.unwrap();

    assert_eq!(run, Err(Unmigrated::Failed(Failure::Busy)));
    assert!(!made);
}

/// A run that failed keeps no lock, so the next run is not kept waiting.
///
/// Scenario: an empty database already holds a table of the name `second`, and the tests' migrations run on it. A second session takes the run's own lock, then counts the locks of the advisory kind that other sessions hold. The table is dropped, and the migrations run again.
///
/// Expected behavior:
/// - the first run fails;
/// - once the second session holds the run's lock, no other session holds a lock of the advisory kind on the database;
/// - the second run ends well, and the history holds each migration, in order.
#[tokio::test]
async fn a_run_that_failed_keeps_no_lock() {
    let test = fresh(Duration::from_secs(1), Duration::from_secs(10))
        .await
        .unwrap();
    let database = test.database();
    test.kept("CREATE TABLE second (n integer)").await.unwrap();

    let failed = migrate(database, HISTORY, migrations(), &[]).await;
    let mut reading = database.begin().await.unwrap();
    sqlx::query("SELECT FROM pg_advisory_xact_lock(hashtext('tests_migrations'))")
        .execute(reading.connection())
        .await
        .unwrap();
    let held: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_locks WHERE locktype = 'advisory' AND pid <> pg_backend_pid()
        AND database = (SELECT oid FROM pg_database WHERE datname = current_database())",
    )
    .fetch_one(reading.connection())
    .await
    .unwrap();
    drop(reading);
    assert!(failed.is_err(), "{failed:?}");
    assert_eq!(held, 0);

    test.kept("DROP TABLE second").await.unwrap();
    let again = migrate(database, HISTORY, migrations(), &[]).await;
    let ran = test.versions(HISTORY).await.unwrap();
    test.remove().await.unwrap();

    assert_eq!(again, Ok(()));
    assert_eq!(ran, [1, 2]);
}

/// Each history is its own: two contexts' migrations, under two histories on one database, are each numbered from 1, and one's history does not stand for the other's.
///
/// Scenario: on an empty database, the tests' migrations run under the history `tests_migrations`; then the migrations of a second context, the same two files, run under `other_migrations`.
///
/// Expected behavior:
/// - the first run ends well, and its history holds the migrations 1 and 2;
/// - the second reads no history of its own, so it runs its first migration again, which Postgres fails, since the table `first` exists;
/// - `other_migrations` holds nothing, since the failed run kept nothing.
#[tokio::test]
async fn each_history_is_its_own_and_numbers_its_migrations_from_one() {
    let test = fresh(Duration::from_secs(1), Duration::from_secs(10))
        .await
        .unwrap();
    let database = test.database();

    let first = migrate(database, HISTORY, migrations(), &[]).await;
    let ran = test.versions(HISTORY).await.unwrap();
    let other = migrate(database, "other_migrations", migrations(), &[]).await;
    let other_kept = holds(database, "other_migrations").await;
    test.remove().await.unwrap();

    assert_eq!(first, Ok(()));
    assert_eq!(ran, [1, 2]);
    assert_eq!(reported(other).as_deref(), Some("42P07"));
    assert!(!other_kept);
}

/// Returns the code that Postgres reported where `run` failed so, and none for any other outcome.
fn reported(run: Result<(), Unmigrated>) -> Option<String> {
    match run {
        Err(Unmigrated::Failed(Failure::Reported { code, words: _ })) => code,
        Err(
            Unmigrated::Failed(
                Failure::Busy
                | Failure::Lost
                | Failure::Unique { constraint: _ }
                | Failure::OutOfOrder
                | Failure::BoundAgain
                | Failure::Unbelieved { words: _ },
            )
            | Unmigrated::Unfit(_),
        )
        | Ok(()) => None,
    }
}

/// A run tells its migrations the role under each key that its caller gives, for its transaction alone.
///
/// Scenario: on an empty database, through a handle of one connection, a migration that keeps what the settings of two keys and of a third, untold, read runs under a history of its own, told a role under each of the two keys; then the same connection reads the two settings.
///
/// Expected behavior:
/// - the migration read each role under its key, and nothing under the untold one;
/// - once the run has ended, each setting is empty on its connection.
#[tokio::test]
async fn a_run_tells_its_migrations_the_roles_by_their_keys_for_its_transaction_alone() {
    let test = fresh(Duration::from_secs(1), Duration::from_secs(10))
        .await
        .unwrap();
    let one = test
        .connected(NonZeroU32::MIN, TestDatabase::TIMEOUTS)
        .await
        .unwrap();

    let run = migrate(
        &one,
        "told_migrations",
        sqlx::migrate!("tests/pg/told"),
        &[
            ("bound", "firstorder_test_bound"),
            ("other", "firstorder_test_other"),
        ],
    )
    .await;
    let mut reading = one.begin().await.unwrap();
    let told: (String, String, Option<String>) =
        sqlx::query_as("SELECT bound, other, untold FROM told")
            .fetch_one(reading.connection())
            .await
            .unwrap();
    let after: Vec<String> = sqlx::query_scalar(
        "SELECT coalesce(current_setting($1 || key, true), '') FROM unnest($2::text[]) AS key",
    )
    .bind(TOLD)
    .bind(["bound", "other"])
    .fetch_all(reading.connection())
    .await
    .unwrap();
    drop(reading);
    drop(one);
    test.remove().await.unwrap();

    assert_eq!(run, Ok(()));
    assert_eq!(
        told,
        (
            "firstorder_test_bound".to_owned(),
            "firstorder_test_other".to_owned(),
            None
        )
    );
    assert_eq!(after, ["", ""]);
}

/// A manifest that names the keys of `told` under the table of migrations on one line, after another table's `told`, as [`the_keys_told_are_read_from_a_manifest_and_from_migrations`] reads it.
const MANIFEST: &str = r#"[package]
name = "store"

[package.metadata.other]
told = ["elsewhere"]

[package.metadata.migrations]
told = ["platform", "callers"]
"#;

/// The keys that a crate declares its migrations are told, and those that they read, are each read as they are written: a manifest's from its one line under the table of migrations alone, and a migration's from each told setting that it reads, but the key's own.
///
/// Scenario: the manifest [`MANIFEST`] is read, and a manifest that writes that list over two lines; then the migration of the folder `told`, which reads the settings `bound`, `other` and `untold`, and the key's own.
///
/// Expected behavior:
/// - the manifest declares `callers` and `platform`, and none of the other table's; the one over two lines declares none;
/// - the migration reads `bound`, `other` and `untold`, and not the key's own setting.
#[test]
fn the_keys_told_are_read_from_a_manifest_and_from_migrations() {
    let over_two = "[package.metadata.migrations]\ntold = [\n    \"callers\", \"platform\"]\n";

    let declared = told_declared(MANIFEST);
    let split = told_declared(over_two);
    let read = told_read(&sqlx::migrate!("tests/pg/told"));

    assert_eq!(
        declared,
        BTreeSet::from(["callers", "platform"].map(str::to_owned))
    );
    assert_eq!(split, BTreeSet::new());
    assert_eq!(
        read,
        BTreeSet::from(["bound", "other", "untold"].map(str::to_owned))
    );
}
