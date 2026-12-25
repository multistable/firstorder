// SPDX-License-Identifier: Apache-2.0
//! What only Postgres shows of the store: its history of migrations, and how a shape that is not whole, a value that does not read and a connection gone read as the store's failures.

use firstorder_flow_infrastructure::migrate;
use flow_ports::suite::{Stores, at, card, lease};
use flow_ports::{Failure, Store};
use pg::Transaction;

use crate::empty::Empty;

/// The flow's migrations run once on a database, in a history of their own; a history that holds a later migration, which a newer release ran, fits them, and one whose migration has changed since it ran is `Corrupt`.
///
/// Scenario: a database is brought to the flow's shape, and its migrations are run again; then a newer release's migration 2 is kept in the history by hand, with a table of its own, and the migrations are run again; last, the checksum that the history keeps of the first migration is changed by hand, and they are run once more.
///
/// Expected behavior:
/// - the second run does nothing, and succeeds, and the history `flow_migrations` holds the first migration once;
/// - the run after the migration 2 succeeds, and the history holds the migrations 1 and 2, each once;
/// - the last is `Corrupt`, saying that the migration 1 has changed since it ran.
#[tokio::test]
async fn the_migrations_run_once_beside_a_later_one_and_a_changed_one_is_corrupt() {
    let empty = Empty::create().await;

    let again = migrate(empty.database()).await;
    let versions = history(&empty).await;
    empty
        .kept(
            "CREATE TABLE later (one boolean);
            INSERT INTO flow_migrations (version, description, success, checksum, execution_time)
            VALUES (2, 'later', true, '\\x02', 1)",
        )
        .await;
    let beside = migrate(empty.database()).await;
    let with_later = history(&empty).await;
    empty
        .kept("UPDATE flow_migrations SET checksum = '\\x00' WHERE version = 1")
        .await;
    let changed = migrate(empty.database()).await;
    empty.remove().await;

    assert_eq!(again, Ok(()));
    assert_eq!(versions, [1]);
    assert_eq!(beside, Ok(()));
    assert_eq!(with_later, [1, 2]);
    assert_eq!(
        changed,
        Err(Failure::Corrupt(
            "A history of migrations does not fit them: migration 1 of the history `flow_migrations` ran and has since changed.".to_owned()
        ))
    );
}

/// A migration that Postgres fails is `Corrupt`, with Postgres's code, and keeps nothing.
///
/// Scenario: an empty database already holds a table of the name `fleet`; the flow's migrations run on it.
///
/// Expected behavior:
/// - the run is `Corrupt`, with the code of a table that already exists, `42P07`;
/// - the database keeps no history of the flow's migrations.
#[tokio::test]
async fn a_migration_that_postgres_fails_is_corrupt_with_its_code() {
    let empty = Empty::unshaped().await;
    empty.kept("CREATE TABLE fleet (one boolean)").await;

    let failed = migrate(empty.database()).await;
    let mut reading = empty.database().begin().await.unwrap();
    let kept: Option<String> = sqlx::query_scalar("SELECT to_regclass('flow_migrations')::text")
        .fetch_one(reading.connection())
        .await
        .unwrap();
    drop(reading);
    empty.remove().await;

    assert_eq!(
        failed,
        Err(Failure::Corrupt("Postgres failed with `42P07`.".to_owned()))
    );
    assert_eq!(kept, None);
}

/// Two runs of the flow's migrations at once take turns, and each migration runs once.
///
/// Scenario: on an empty database, a session holds the lock that a run of the flow's migrations takes first, named by the history's table; two runs start, and the session ends once one of them waits for the lock.
///
/// Expected behavior:
/// - a run waits for the lock that the session holds, which the server shows, so that lock is the run's own;
/// - both runs end well;
/// - the history holds the first migration once.
#[tokio::test]
async fn two_runs_of_the_migrations_at_once_take_turns_and_run_each_migration_once() {
    let empty = Empty::unshaped().await;
    let holding = empty.hold_migrations().await;

    let (first, second, ended) = tokio::join!(
        migrate(empty.database()),
        migrate(empty.database()),
        let_go_once_waited_for(&empty, holding),
    );
    let versions = history(&empty).await;
    empty.remove().await;

    assert_eq!(ended, (true, Ok(())));
    assert_eq!((first, second), (Ok(()), Ok(())));
    assert_eq!(versions, [1]);
}

/// A run of the flow's migrations that failed keeps no lock, so the next run is not kept waiting.
///
/// Scenario: an empty database already holds a table of the name `fleet`, and the flow's migrations run on it. A second session takes the run's own lock, which waits until the failed run's transaction has rolled back, and then counts the locks of the advisory kind that other sessions hold. The table is dropped, and the migrations run again while the second session still holds the lock, which it lets go once the run waits for it.
///
/// Expected behavior:
/// - the first run is `Corrupt`, with the code of a table that already exists, `42P07`;
/// - once the second session holds the run's lock, no other session holds a lock of the advisory kind on the database;
/// - the second run waits for the lock that the second session holds, which the server shows, so that lock is the run's own;
/// - the second run ends well, and the history holds the first migration.
#[tokio::test]
async fn a_run_of_the_migrations_that_failed_keeps_no_lock() {
    let empty = Empty::unshaped().await;
    empty.kept("CREATE TABLE fleet (one boolean)").await;

    let failed = migrate(empty.database()).await;
    let mut reading = empty.hold_migrations().await;
    let held: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_locks WHERE locktype = 'advisory' AND pid <> pg_backend_pid()
        AND database = (SELECT oid FROM pg_database WHERE datname = current_database())",
    )
    .fetch_one(reading.connection())
    .await
    .unwrap();
    empty.kept("DROP TABLE fleet").await;
    let (again, waited) = tokio::join!(
        migrate(empty.database()),
        let_go_once_waited_for(&empty, reading),
    );
    let versions = history(&empty).await;
    empty.remove().await;

    assert_eq!(
        failed,
        Err(Failure::Corrupt("Postgres failed with `42P07`.".to_owned()))
    );
    assert_eq!(held, 0);
    assert_eq!(waited, (true, Ok(())));
    assert_eq!(again, Ok(()));
    assert_eq!(versions, [1]);
}

/// The fleet's row missing is `Corrupt`, for a claim, a renewal and a fence alike.
///
/// Scenario: the fleet's row is deleted by hand; units at 0 s claim the lease, renew the lease 1, and are fenced for it.
///
/// Expected behavior:
/// - each of the three is `Corrupt`, saying that the fleet's row is missing.
#[tokio::test]
async fn the_fleets_row_missing_is_corrupt() {
    let empty = Empty::create().await;
    let store = empty.store();
    empty.kept("DELETE FROM fleet").await;

    let unit = empty.begin(at(0, 0)).await;
    let claim = store.claim(unit).await.err();
    let unit = empty.begin(at(0, 0)).await;
    let renew = store.renew(unit, lease(1)).await.err();
    let unit = empty.begin(at(0, 0)).await;
    let fence = store.fence(unit, lease(1)).await.err();
    empty.remove().await;

    let missing = Some(Failure::Corrupt("The fleet's row is missing.".to_owned()));
    assert_eq!((&claim, &renew, &fence), (&missing, &missing, &missing));
}

/// A value that does not read as its type is `Corrupt`: a place that is no line's number, a lease's number below 1, and a due time past what a time holds.
///
/// Scenario: a lease is claimed at 0 s. The engine's place is set by hand to −1, and a unit of the lease reads it. The card 1's due time is set by hand to the year 20000, and a unit of the lease reads it. Then the sequence of the leases is set by hand to give −1 next, and a unit at 100 s claims the lease.
///
/// Expected behavior:
/// - the place is `Corrupt`, saying that −1 is no line's number;
/// - the due time, as `due_at` reads it, is `Corrupt`, saying that it is past what a time holds;
/// - the claim is `Corrupt`, saying that −1 numbers no lease.
#[tokio::test]
async fn a_value_that_does_not_read_as_its_type_is_corrupt() {
    let empty = Empty::create().await;
    let store = empty.store();
    let unit = empty.begin(at(0, 0)).await;
    let (unit, claimed) = store.claim(unit).await.unwrap();
    let number = claimed.unwrap().number;
    empty.finish(unit).await;
    empty.kept("UPDATE fleet SET followed = -1").await;
    empty
        .kept("INSERT INTO runs (card, due_at) VALUES ('00000000-0000-0000-0000-000000000001', '20000-01-01 00:00:00+00')")
        .await;

    let unit = empty.begin(at(1, 0)).await;
    let unit = store.fence(unit, number).await.unwrap();
    let place = store.place(unit).await.err();
    let unit = empty.begin(at(1, 0)).await;
    let unit = store.fence(unit, number).await.unwrap();
    let due = store.due_at(unit, card(1)).await.err();
    empty
        .kept("ALTER SEQUENCE leases MINVALUE -1 RESTART WITH -1")
        .await;
    let unit = empty.begin(at(100, 0)).await;
    let claim = store.claim(unit).await.err();
    empty.remove().await;

    assert_eq!(
        place,
        Some(Failure::Corrupt(
            "The engine's place, -1, is no line's number.".to_owned()
        ))
    );
    assert_eq!(
        due,
        Some(Failure::Corrupt(
            "A time that the store keeps, 568971820800000000 µs since 1970, is past what a time holds.".to_owned()
        ))
    );
    assert_eq!(
        claim,
        Some(Failure::Corrupt(
            "The lease claimed was numbered -1, which numbers no lease.".to_owned()
        ))
    );
}

/// A unit whose connection the server ended is `Lost`.
///
/// Scenario: a unit begins; another session of the database ends the unit's connection; the unit claims the lease.
///
/// Expected behavior:
/// - the claim is `Lost`.
#[tokio::test]
async fn a_unit_whose_connection_went_is_lost() {
    let empty = Empty::create().await;
    let store = empty.store();
    let mut unit = empty.begin(at(0, 0)).await;
    let pid: i32 = sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(unit.connection())
        .await
        .unwrap();
    let mut ending = empty.database().begin().await.unwrap();
    let ended: bool = sqlx::query_scalar("SELECT pg_terminate_backend($1)")
        .bind(pid)
        .fetch_one(ending.connection())
        .await
        .unwrap();
    ending.finish().await.unwrap();

    let lost = store.claim(unit).await.err();
    empty.remove().await;

    assert!(ended);
    assert_eq!(lost, Some(Failure::Lost));
}

/// Returns the versions of the flow's migrations that `empty`'s history holds, in order.
async fn history(empty: &Empty) -> Vec<i64> {
    let mut reading = empty.database().begin().await.unwrap();
    sqlx::query_scalar("SELECT version FROM flow_migrations ORDER BY version")
        .fetch_all(reading.connection())
        .await
        .unwrap()
}

/// Lets `holding` go once a session of `empty`'s database waits for a lock, and returns whether a session waited for a lock that `holding` holds, as the server shows it before the lock is let go, with how it was let go: a run of the migrations waits so only where `holding` holds the lock that the run takes first.
async fn let_go_once_waited_for(
    empty: &Empty,
    mut holding: Transaction,
) -> (bool, Result<(), pg::Failure>) {
    empty.waiting().await;
    let waited = sqlx::query_scalar(
        "SELECT EXISTS (SELECT FROM pg_stat_activity WHERE pg_backend_pid() = ANY (pg_blocking_pids(pid)))",
    )
    .fetch_one(holding.connection())
    .await
    .unwrap();
    (waited, holding.finish().await)
}
