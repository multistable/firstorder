// SPDX-License-Identifier: Apache-2.0
//! An empty database of its own for each test.

use std::cell::Cell;
use std::num::NonZeroU32;
use std::time::Duration;

use firstorder_pg::{Database, Failure, NotMade, TestDatabase, Timeouts, Transaction};

use crate::{fresh, session};

mod asked;

/// Returns the number of tables of `database`, and its name, as the server says them.
async fn tables_and_name(database: &Database) -> (i64, String) {
    let mut transaction = database.begin().await.unwrap();
    sqlx::query_as(
        "SELECT (SELECT count(*) FROM pg_tables WHERE schemaname = 'public'), current_database()::text",
    )
    .fetch_one(transaction.connection())
    .await
    .unwrap()
}

/// Two test databases made at once are empty and apart, and one is gone once it is removed.
///
/// Scenario: two test databases are made at once, and a table is made in the first; the first is removed, and the second asks the server for it.
///
/// Expected behavior:
/// - their names differ, and each is the prefix `firstorder_test_` and 32 hexadecimal digits;
/// - the second holds no table, though the first holds one;
/// - once the first is removed, the server no longer holds it.
#[tokio::test]
async fn two_test_databases_made_at_once_are_empty_and_apart() {
    let wait = Duration::from_secs(1);
    let (first, second) = tokio::join!(fresh(wait, wait), fresh(wait, wait));
    let (first, second) = (first.unwrap(), second.unwrap());
    first.kept("CREATE TABLE marks (n integer)").await.unwrap();
    let (first_tables, first_name) = tables_and_name(first.database()).await;
    let (second_tables, second_name) = tables_and_name(second.database()).await;

    first.remove().await.unwrap();
    let mut asking = second.database().begin().await.unwrap();
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM pg_database WHERE datname = $1")
        .bind(&first_name)
        .fetch_one(asking.connection())
        .await
        .unwrap();
    drop(asking);
    second.remove().await.unwrap();

    assert_ne!(first_name, second_name);
    for name in [&first_name, &second_name] {
        let digits = name.strip_prefix("firstorder_test_").unwrap_or_default();
        assert!(
            digits.len() == 32 && digits.bytes().all(|byte| byte.is_ascii_hexdigit()),
            "{name}"
        );
    }
    assert_eq!((first_tables, second_tables), (1, 0));
    assert_eq!(left, 0);
}

/// A test database is removed while a transaction of it is still held, and the held transaction is lost.
///
/// Scenario: a transaction of a test database is begun and held while the test database is removed; the held transaction then reads.
///
/// Expected behavior:
/// - the test database is removed;
/// - the held transaction's read fails as `Failure::Lost`.
#[tokio::test]
async fn a_test_database_is_removed_while_a_transaction_of_it_is_held() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    let mut held = test.database().begin().await.unwrap();

    let removed = test.remove().await;
    let read = sqlx::query("SELECT 1")
        .execute(held.connection())
        .await
        .err()
        .map(|error| Failure::of(&error));
    drop(held);

    assert_eq!(removed, Ok(()));
    assert_eq!(read, Some(Failure::Lost));
}

/// A test database opened by its name is the one that its maker made, and stays once the opener lets it go; a name that the server holds no database of is not opened.
///
/// Scenario: a test database is made, and a table is made in it; it is opened by its name, as another process of the tests opens it, and the opener reads it and is let go; a name that no database has is opened.
///
/// Expected behavior:
/// - the opener reads the one table, under the maker's name;
/// - once the opener is let go, the maker still reads its table;
/// - the name that no database has is not opened, and the server's failure says so.
#[tokio::test]
async fn a_test_database_opened_by_its_name_is_its_makers_and_outlives_the_opener() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    test.kept("CREATE TABLE marks (n integer)").await.unwrap();
    let timeouts = Timeouts {
        lock: wait,
        idle: wait,
    };

    let opened = TestDatabase::open(test.name(), timeouts).await.unwrap();
    let read = tables_and_name(&opened).await;
    drop(opened);
    let kept_after = tables_and_name(test.database()).await;
    let none = TestDatabase::open("firstorder_test_none", timeouts)
        .await
        .err();
    test.remove().await.unwrap();

    assert_eq!(read, (1, kept_after.1.clone()));
    assert_eq!(kept_after.0, 1);
    let failed = match &none {
        Some(NotMade::Failed(_)) => true,
        Some(NotMade::Unset | NotMade::Unreadable) | None => false,
    };
    assert!(failed, "{none:?}");
}

/// How many pauses of 5 ms the maker's transaction sleeps on the server before the new handle's first transaction ends: time for a second connection to open, where the handle were not bound to one.
const PAUSES: u32 = 40;

/// A test database connected again through one connection runs each of that handle's transactions on that one session, and none on the maker's: a transaction begun while another holds the connection waits for it.
///
/// Scenario: a test database is made, and connected again through a handle of one connection. A transaction of the maker's handle is held, and one of the new handle's. A second transaction of the new handle is begun; meanwhile the maker's transaction sleeps [`PAUSES`] times 5 ms on the server, and then the new handle's first transaction ends.
///
/// Expected behavior:
/// - the second transaction of the new handle runs on the first's session;
/// - the maker's transaction runs on another.
#[tokio::test]
async fn a_test_database_connected_through_one_connection_runs_on_one_session() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    let timeouts = Timeouts {
        lock: wait,
        idle: wait,
    };
    let alone = test.connected(NonZeroU32::MIN, timeouts).await.unwrap();

    let mut maker = test.database().begin().await.unwrap();
    let maker_session = session(&mut maker).await.unwrap();
    let mut first = alone.begin().await.unwrap();
    let first_session = session(&mut first).await.unwrap();
    let (second_session, ()) = tokio::join!(
        async { session(&mut alone.begin().await.unwrap()).await.unwrap() },
        async {
            for _ in 0..PAUSES {
                sqlx::query("SELECT pg_sleep(0.005)")
                    .execute(maker.connection())
                    .await
                    .unwrap();
            }
            drop(first);
        },
    );
    drop(maker);
    drop(alone);
    test.remove().await.unwrap();

    assert_eq!(second_session, first_session);
    assert_ne!(first_session, maker_session);
}

/// How many times the test looks, at most, for a session of the superuser's that pauses between two asks, a pause of 5 ms between two looks: past a first connection on a loaded machine, and within a test's time.
const LOOKS: u32 = 300;

/// Returns whether the server shows, within [`LOOKS`] looks from `watching`, a session of the superuser's of this database whose statement is the pause between two asks of [`TestDatabase::ended`], which it runs only after an ask that found its session living. The migrations' database role reads every session's statement. A transaction reads the sessions from the one snapshot that its first read took, so each look lets that snapshot go first.
async fn paused(watching: &mut Transaction) -> bool {
    for _ in 0..LOOKS {
        sqlx::query("SELECT pg_stat_clear_snapshot()")
            .execute(watching.connection())
            .await
            .unwrap();
        let found: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT FROM pg_stat_activity AS a JOIN pg_roles AS r ON r.oid = a.usesysid
            WHERE a.datname = current_database() AND r.rolsuper
            AND a.query = 'SELECT clock_timestamp() < $1::timestamptz FROM pg_sleep(0.005)')",
        )
        .fetch_one(watching.connection())
        .await
        .unwrap();
        if found {
            return true;
        }
        sqlx::query("SELECT pg_sleep(0.005)")
            .execute(watching.connection())
            .await
            .unwrap();
    }
    false
}

/// A session reads as ended once the server has ended it, and not while it still lives; a process id of no session reads as ended at once.
///
/// Scenario: on a test database whose transactions may sit idle past the test's time, a transaction says its session, which the test then asks whether it has ended. Meanwhile a second transaction, begun first, watches the server until the asking pauses between two asks, which it does only once an ask has found the session living; only then does the test mark that it ends the session, and the second transaction ends it. So the order, and no length of time, says that the session was found living before it was ended. Last, the test asks of the process id 0, which no session has.
///
/// Expected behavior:
/// - the asking paused, so an ask found the session living;
/// - the session reads as ended, and the answer came after the mark;
/// - the server ended the session;
/// - the process id 0 reads as ended.
#[tokio::test]
async fn a_session_reads_as_ended_once_the_server_ended_it_and_not_while_it_lives() {
    let test = fresh(Duration::from_secs(1), Duration::from_secs(10))
        .await
        .unwrap();
    let mut living = test.database().begin().await.unwrap();
    let pid = session(&mut living).await.unwrap();
    let mut ending = test.database().begin().await.unwrap();
    let marked = Cell::new(false);

    let asking = async { (test.ended(pid).await, marked.get()) };
    let lived = async {
        let found_living = paused(&mut ending).await;
        marked.set(true);
        let gone = sqlx::query_scalar::<_, bool>("SELECT pg_terminate_backend($1, 3000)")
            .bind(pid)
            .fetch_one(ending.connection())
            .await
            .unwrap();
        (found_living, gone)
    };
    let ((ended, after_mark), (found_living, gone)) = tokio::join!(asking, lived);
    drop(living);
    drop(ending);
    let never = test.ended(0).await;
    test.remove().await.unwrap();

    assert!(found_living);
    assert_eq!((ended, after_mark), (Ok(true), true));
    assert!(gone);
    assert_eq!(never, Ok(true));
}

/// The waiter stops asking within its own time where no session comes to wait, and answers none, so that a test whose session never waits fails in its own words before the runner's time limit.
///
/// Scenario: on a test database where no session waits for a lock, the test asks the waiter, at once with a transaction of that database that sleeps 3 s on the server: past the waiter's own 2 s and under the runner's 4 s. Whichever ends first is the answer.
///
/// Expected behavior:
/// - the waiter answers before the sleep ends, and answers that no session waits.
#[tokio::test]
async fn the_waiter_stops_within_its_own_time_where_no_session_waits() {
    let test = fresh(Duration::from_secs(1), Duration::from_secs(10))
        .await
        .unwrap();
    let mut sleeping = test.database().begin().await.unwrap();

    let answered = tokio::select! {
        waiter = test.waiter() => Some(waiter),
        _ = sqlx::query("SELECT pg_sleep(3)").execute(sleeping.connection()) => None,
    };
    drop(sleeping);
    test.remove().await.unwrap();

    assert_eq!(answered, Some(Ok(None)));
}

/// A transaction holds a waiter where a session waits for a lock that it holds, and not where the session waits for another transaction's.
///
/// Scenario: on a test database, two transactions each hold the lock of a history of their own, `first` and `second`; a third asks for the lock of `second`, and waits. Once the server shows a session waiting, each holder asks whether it holds a waiter, and then the holder of `second` lets its lock go.
///
/// Expected behavior:
/// - a session waits, which the server shows;
/// - the holder of `first` holds no waiter, and the holder of `second` holds one;
/// - the third transaction then takes the lock.
#[tokio::test]
async fn a_transaction_holds_a_waiter_only_where_the_session_waits_for_its_own_lock() {
    let test = fresh(Duration::from_secs(1), Duration::from_secs(10))
        .await
        .unwrap();
    let mut first = test.hold("first").await.unwrap();
    let mut second = test.hold("second").await.unwrap();

    let (taken, (waited, answers)) = tokio::join!(test.hold("second"), async {
        let waited = test.waiter().await.map(|waiter| waiter.is_some());
        let answers = (
            TestDatabase::holds_a_waiter(&mut first).await,
            TestDatabase::holds_a_waiter(&mut second).await,
        );
        second.finish().await.unwrap();
        (waited, answers)
    });
    let took = taken.is_ok();
    drop(taken);
    drop(first);
    test.remove().await.unwrap();

    assert_eq!(waited, Ok(true));
    assert_eq!(answers, (Ok(false), Ok(true)));
    assert!(took);
}

/// Two units given to `both` run at once, and `waiting` returns once one of them waits for the other's lock.
///
/// Scenario: on a test database whose sessions wait 1 s for a lock, a transaction holds the lock of the history `first`. Through `both`, a second transaction asks for the same lock, while the test waits, through `waiting`, until a session waits, then asks whether a session waits for the lock that it holds, and only then lets the held lock go.
///
/// Expected behavior:
/// - once `waiting` has returned, a session waits for the held lock, which the server shows, and the lock is then let go;
/// - the second transaction takes the lock. Run one after the other, it would have waited its 1 s out before the lock was let go, and failed.
#[tokio::test]
async fn both_runs_two_units_at_once_and_waiting_returns_once_one_waits() {
    let test = fresh(Duration::from_secs(1), Duration::from_secs(10))
        .await
        .unwrap();
    let mut holding = test.hold("first").await.unwrap();

    let (taken, let_go) = TestDatabase::both(test.hold("first"), async {
        test.waiting().await;
        let waited = TestDatabase::holds_a_waiter(&mut holding).await;
        (waited, holding.finish().await)
    })
    .await;
    let took = taken.is_ok();
    drop(taken);
    test.remove().await.unwrap();

    assert_eq!(let_go, (Ok(true), Ok(())));
    assert!(took);
}
