// SPDX-License-Identifier: Apache-2.0
//! What only Postgres shows of the store: its history of migrations, and how a shape that is not whole, a value that does not read and a connection gone read as the store's failures.

use firstorder_flow_infrastructure::migrate;
use flow_ports::suite::{Stores, at, card, lease};
use flow_ports::{Cell, Failure, Store};
use pg::TestDatabase;

use crate::empty::Empty;

/// The flow's migrations run once on a database, in a history of their own; a history that holds a later migration, which a newer release ran, fits them, and one whose migration has changed since it ran is `Corrupt`.
///
/// Scenario: a database is brought to the flow's shape, and its migrations are run again; then a newer release's migration 25 is kept in the history by hand, with a table of its own, and the migrations are run again; last, the checksum that the history keeps of the first migration is changed by hand, and they are run once more.
///
/// Expected behavior:
/// - the second run does nothing, and succeeds, and the history `flow_migrations` holds the migrations 1 to 17 and 19 to 24, each once;
/// - the run after the migration 25 succeeds, and the history holds that one beside those, each once;
/// - the last is `Corrupt`, saying that the migration 1 has changed since it ran.
#[tokio::test]
async fn the_migrations_run_once_beside_a_later_one_and_a_changed_one_is_corrupt() {
    let empty = Empty::create().await.unwrap();

    let again = migrate(empty.database(), TestDatabase::ROLES).await;
    let versions = empty.versions().await.unwrap();
    empty
        .kept("CREATE TABLE later (one boolean)")
        .await
        .unwrap();
    empty.keep_a_later_migration().await.unwrap();
    let beside = migrate(empty.database(), TestDatabase::ROLES).await;
    let with_later = empty.versions().await.unwrap();
    empty
        .kept("UPDATE flow_migrations SET checksum = '\\x00' WHERE version = 1")
        .await
        .unwrap();
    let changed = migrate(empty.database(), TestDatabase::ROLES).await;
    empty.remove().await.unwrap();

    assert_eq!(again, Ok(()));
    assert_eq!(
        versions,
        [
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 19, 20, 21, 22, 23, 24
        ]
    );
    assert_eq!(beside, Ok(()));
    assert_eq!(
        with_later,
        [
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 19, 20, 21, 22, 23, 24, 25
        ]
    );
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
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty
        .kept("CREATE TABLE fleet (one boolean)")
        .await
        .unwrap();

    let failed = migrate(empty.database(), TestDatabase::ROLES).await;
    let mut reading = empty.database().begin().await.unwrap();
    let kept: Option<String> = sqlx::query_scalar("SELECT to_regclass('flow_migrations')::text")
        .fetch_one(reading.connection())
        .await
        .unwrap();
    drop(reading);
    empty.remove().await.unwrap();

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
/// - the history holds each migration once.
#[tokio::test]
async fn two_runs_of_the_migrations_at_once_take_turns_and_run_each_migration_once() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    let mut holding = empty.hold_migrations().await.unwrap();

    let (first, second, ended) = tokio::join!(
        migrate(empty.database(), TestDatabase::ROLES),
        migrate(empty.database(), TestDatabase::ROLES),
        async {
            empty.waiting().await;
            let waited = TestDatabase::holds_a_waiter(&mut holding).await;
            (waited, holding.finish().await)
        },
    );
    let versions = empty.versions().await.unwrap();
    empty.remove().await.unwrap();

    assert_eq!(ended, (Ok(true), Ok(())));
    assert_eq!((first, second), (Ok(()), Ok(())));
    assert_eq!(
        versions,
        [
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 19, 20, 21, 22, 23, 24
        ]
    );
}

/// A run of the flow's migrations that failed keeps no lock, so the next run is not kept waiting.
///
/// Scenario: an empty database already holds a table of the name `fleet`, and the flow's migrations run on it. A second session takes the run's own lock, which waits until the failed run's transaction has rolled back, and then counts the locks of the advisory kind that other sessions hold. The table is dropped, and the migrations run again while the second session still holds the lock, which it lets go once the run waits for it.
///
/// Expected behavior:
/// - the first run is `Corrupt`, with the code of a table that already exists, `42P07`;
/// - once the second session holds the run's lock, no other session holds a lock of the advisory kind on the database;
/// - the second run waits for the lock that the second session holds, which the server shows, so that lock is the run's own;
/// - the second run ends well, and the history holds every migration.
#[tokio::test]
async fn a_run_of_the_migrations_that_failed_keeps_no_lock() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty
        .kept("CREATE TABLE fleet (one boolean)")
        .await
        .unwrap();

    let failed = migrate(empty.database(), TestDatabase::ROLES).await;
    let mut reading = empty.hold_migrations().await.unwrap();
    let held: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_locks WHERE locktype = 'advisory' AND pid <> pg_backend_pid()
        AND database = (SELECT oid FROM pg_database WHERE datname = current_database())",
    )
    .fetch_one(reading.connection())
    .await
    .unwrap();
    empty.kept("DROP TABLE fleet").await.unwrap();
    let (again, waited) = tokio::join!(migrate(empty.database(), TestDatabase::ROLES), async {
        empty.waiting().await;
        let waited = TestDatabase::holds_a_waiter(&mut reading).await;
        (waited, reading.finish().await)
    },);
    let versions = empty.versions().await.unwrap();
    empty.remove().await.unwrap();

    assert_eq!(
        failed,
        Err(Failure::Corrupt("Postgres failed with `42P07`.".to_owned()))
    );
    assert_eq!(held, 0);
    assert_eq!(waited, (Ok(true), Ok(())));
    assert_eq!(again, Ok(()));
    assert_eq!(
        versions,
        [
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 19, 20, 21, 22, 23, 24
        ]
    );
}

/// The fleet's row missing is `Corrupt`, for a claim, a renewal, a give-back and a fence alike.
///
/// Scenario: the fleet's row is deleted by hand; the cell's side at 0 s claims the lease, renews the lease 1 and gives it back; a unit at 0 s is fenced for it.
///
/// Expected behavior:
/// - each of the four is `Corrupt`, saying that the fleet's row is missing.
#[tokio::test]
async fn the_fleets_row_missing_is_corrupt() {
    let empty = Empty::create().await.unwrap();
    empty.kept("DELETE FROM fleet").await.unwrap();

    let cell = empty.cell(at(0, 0));
    let claim = cell.claim().await.err();
    let renew = cell.renew(lease(1), 0).await.err();
    let give_back = cell.give_back(lease(1)).await.err();
    let unit = empty.begin(at(0, 0)).await;
    let fence = empty.store().fence(unit, lease(1)).await.err();
    empty.remove().await.unwrap();

    let missing = Some(Failure::Corrupt("The fleet's row is missing.".to_owned()));
    for each in [claim, renew, give_back, fence] {
        assert_eq!(each, missing);
    }
}

/// A value that does not read as its type is `Corrupt`: a place that is no line's number, or no arrival's, a lease's number below 1, and a due time, or since when a card has failed, past what a time holds.
///
/// Scenario: the cell's side claims a lease at 0 s. In a transaction of the suite's organisation, as the platform's database role, the engine's place is set by hand to −1, and what it has taken in `beta` to −2, and the card 1's due time, and since when it has failed, to the year 20000. A unit of the lease reads the place, another the due time and a third since when the card has failed, and the cell's side reads every place; a unit of `beta` reads what is taken. Then the sequence of the leases is set by hand to give −1 next, and the cell's side at 100 s claims the lease.
///
/// Expected behavior:
/// - the place is `Corrupt`, saying that −1 is no line's number, as the unit reads it and as the cell's side reads it;
/// - what is taken is `Corrupt`, saying that −2 is no arrival's number;
/// - the due time, as `due_at` reads it, and since when the card has failed, as `failing_since` does, are each `Corrupt`, saying that it is past what a time holds;
/// - the claim is `Corrupt`, saying that −1 numbers no lease.
#[tokio::test]
async fn a_value_that_does_not_read_as_its_type_is_corrupt() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    let number = empty.cell(at(0, 0)).claim().await.unwrap().unwrap().number;
    empty
        .kept_in(
            "acme",
            "INSERT INTO places (org, followed) VALUES ('acme', -1);
            INSERT INTO runs (org, card, due_at, failing_since) VALUES ('acme', '00000000-0000-0000-0000-000000000001', '20000-01-01 00:00:00+00', '20000-01-01 00:00:00+00')",
        )
        .await
        .unwrap();

    empty
        .kept_in(
            "beta",
            "INSERT INTO places (org, followed, taken) VALUES ('beta', 0, -2)",
        )
        .await
        .unwrap();

    let beta = "beta".parse().unwrap();
    let unit = empty.begin_in(beta, at(1, 0)).await;
    let taken = empty.store_of(&"beta".parse().unwrap()).taken(unit).await;
    let unit = empty.begin(at(1, 0)).await;
    let unit = store.fence(unit, number).await.unwrap();
    let place = store.place(unit).await.err();
    let unit = empty.begin(at(1, 0)).await;
    let unit = store.fence(unit, number).await.unwrap();
    let due = store.due_at(unit, card(1)).await.err();
    let unit = empty.begin(at(1, 0)).await;
    let unit = store.fence(unit, number).await.unwrap();
    let since = store.failing_since(unit, card(1)).await.err();
    let places = empty.cell(at(1, 0)).places().await.err();
    empty
        .kept("ALTER SEQUENCE leases MINVALUE -1 RESTART WITH -1")
        .await
        .unwrap();
    let claim = empty.cell(at(100, 0)).claim().await.err();
    empty.remove().await.unwrap();

    let no_line = Some(Failure::Corrupt(
        "The engine's place, -1, is no line's number.".to_owned(),
    ));
    assert_eq!((&place, &places), (&no_line, &no_line));
    assert_eq!(
        taken.map(|(_, taken)| taken),
        Err(Failure::Corrupt(
            "The last arrival taken, -2, is no arrival's number.".to_owned()
        ))
    );
    let past = Some(Failure::Corrupt(
        "A time that the store keeps, 568971820800000000 µs since 1970, is past what a time holds."
            .to_owned(),
    ));
    assert_eq!((&due, &since), (&past, &past));
    assert_eq!(
        claim,
        Some(Failure::Corrupt(
            "The lease claimed was numbered -1, which numbers no lease.".to_owned()
        ))
    );
}

/// A unit whose connection the server ended is `Lost`.
///
/// Scenario: a unit begins; a session of the tests' superuser, who may end another role's, ends the unit's connection; the unit is fenced for the lease 1.
///
/// Expected behavior:
/// - the fence is `Lost`.
#[tokio::test]
async fn a_unit_whose_connection_went_is_lost() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    let mut unit = empty.begin(at(0, 0)).await;
    let pid: i32 = sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(unit.connection())
        .await
        .unwrap();
    let mut ending = empty.superuser().begin().await.unwrap();
    let ended: bool = sqlx::query_scalar("SELECT pg_terminate_backend($1)")
        .bind(pid)
        .fetch_one(ending.connection())
        .await
        .unwrap();
    ending.finish().await.unwrap();

    let lost = store.fence(unit, lease(1)).await.err();
    empty.remove().await.unwrap();

    assert!(ended);
    assert_eq!(lost, Some(Failure::Lost));
}
