// SPDX-License-Identifier: Apache-2.0
//! An empty database of its own for each test.

use std::cell::Cell;
use std::num::NonZeroU32;
use std::time::Duration;

use firstorder_pg::{Database, Failure, NotMade, TestDatabase, Timeouts};

use crate::{fresh, session};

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

/// How many pauses of 5 ms a living session sleeps on the server while it is asked whether it has ended: long past the first ask, and well within the asks that [`TestDatabase::ended`] makes.
const LIVES: u32 = 40;

/// A session reads as ended once the server has ended it, and not while it still lives.
///
/// Scenario: a transaction of a test database says its session, which the test then asks whether it has ended. Meanwhile the transaction sleeps [`LIVES`] times 5 ms on the server, still living; once its pauses are over, the test marks that it ends the session, and a second transaction ends it.
///
/// Expected behavior:
/// - the session reads as ended;
/// - the answer came after the test marked the session's end, and so not while the session lived;
/// - the server ended the session.
#[tokio::test]
async fn a_session_reads_as_ended_once_the_server_ended_it_and_not_while_it_lives() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    let mut living = test.database().begin().await.unwrap();
    let pid = session(&mut living).await.unwrap();
    let marked = Cell::new(false);

    let asking = async { (test.ended(pid).await, marked.get()) };
    let lived = async {
        for _ in 0..LIVES {
            sqlx::query("SELECT pg_sleep(0.005)")
                .execute(living.connection())
                .await
                .unwrap();
        }
        marked.set(true);
        let mut ending = test.database().begin().await.unwrap();
        sqlx::query_scalar::<_, bool>("SELECT pg_terminate_backend($1, 3000)")
            .bind(pid)
            .fetch_one(ending.connection())
            .await
            .unwrap()
    };
    let ((ended, after_mark), gone) = tokio::join!(asking, lived);
    drop(living);
    test.remove().await.unwrap();

    assert_eq!(ended, Ok(true));
    assert!(after_mark);
    assert!(gone);
}
