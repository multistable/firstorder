// SPDX-License-Identifier: Apache-2.0
//! How long each role's connections wait for a lock and let a transaction sit idle, and how long a transaction of a role that a test limits may run: the role's own settings.

use std::num::NonZeroU32;
use std::time::Duration;

use firstorder_pg::{Database, Failure, TestDatabase, Timeouts, Transaction};

use crate::{fresh, fresh_with, marks};

/// The two roles that the first test names, and of which the tests of a limit take the first.
const NAMED: [&str; 2] = ["firstorder_test_bound", "firstorder_test_other"];

/// What a transaction shows of its connection: its wait for a lock, its idle time and its time zone, then where the wait was set, as `pg_settings` names it.
const SHOWN: &str = "SELECT current_setting('lock_timeout') || ' ' || current_setting('idle_in_transaction_session_timeout') || ' ' || current_setting('TimeZone') || ' ' || source FROM pg_settings WHERE name = 'lock_timeout'";

/// Every role waits for a lock and lets a transaction sit idle as its own settings in the test database say, which the server keeps and no connection sends: in whole milliseconds rounded up from the nanoseconds, and zero as no limit; and each connection is in UTC.
///
/// Scenario: two test databases are made at once. The first's wait for a lock is a nanosecond and its idle time zero; the second's wait is a millisecond and a nanosecond and its idle time 2001 ms. Two connections of the migrations' database role are open at once, and one connection of each of two roles that the test names and of the superuser; each shows its settings, and where its wait was set. Each time under a few milliseconds is a wait for a lock, since a transaction let sit idle that briefly is ended before it can be asked.
///
/// Expected behavior:
/// - the first's connections each wait `1ms` for a lock, since a nanosecond rounds up and no time above zero is written as zero, and let a transaction sit idle with no limit, `0`, which zero is written as;
/// - the second's each wait `2ms`, since the nanosecond rounds up, and let a transaction sit idle for `2001ms`, a whole count that rounds to itself;
/// - each is in the time zone `UTC`, and its wait was set for its role in that database, `database user` in Postgres's words, and not at the connection's start, `client`.
#[tokio::test]
async fn every_role_waits_and_sits_idle_as_its_own_settings_say_and_in_utc() {
    let (briefest, rounded) = tokio::join!(
        fresh_with(Duration::from_nanos(1), Duration::ZERO, &NAMED),
        fresh_with(
            Duration::from_nanos(1_000_001),
            Duration::from_millis(2001),
            &NAMED
        ),
    );
    let (briefest, rounded) = (briefest.unwrap(), rounded.unwrap());

    let (first, second) = tokio::join!(shown(&briefest), shown(&rounded));
    let settings = [first, second];
    let (first, second) = tokio::join!(briefest.remove(), rounded.remove());
    first.unwrap();
    second.unwrap();

    let [first, second] = ["1ms 0 UTC database user", "2ms 2001ms UTC database user"];
    assert_eq!(settings, [[first; 5], [second; 5]]);
}

/// A transaction that sets its own wait for a lock sets it for itself alone: the next transaction on the same connection waits as before.
///
/// Scenario: a test database is made, and connected again through one connection that waits 1500 ms for a lock. A transaction sets its own wait, 5 s, for itself alone, shows it and ends; the next transaction shows its wait. Each says which session it ran on.
///
/// Expected behavior:
/// - the first shows `5s`, and the next `1500ms`, as before;
/// - both ran on one session.
#[tokio::test]
async fn a_transactions_own_wait_ends_with_it() {
    let test = fresh(Duration::from_secs(1), Duration::from_secs(10))
        .await
        .unwrap();
    let timeouts = Timeouts {
        lock: Duration::from_millis(1500),
        idle: Duration::from_secs(10),
    };
    let alone = test.connected(NonZeroU32::MIN, timeouts).await.unwrap();

    let mut own = alone.begin().await.unwrap();
    sqlx::query("SET LOCAL lock_timeout = '5s'")
        .execute(own.connection())
        .await
        .unwrap();
    let set = waited(&mut own).await;
    own.finish().await.unwrap();
    let mut next = alone.begin().await.unwrap();
    let after = waited(&mut next).await;
    drop(next);
    drop(alone);
    test.remove().await.unwrap();

    assert_eq!(set.0, "5s");
    assert_eq!(after.0, "1500ms");
    assert_eq!(set.1, after.1);
}

/// The limit that a test gives a role's transactions: time for the few round trips of one that ends inside it on a loaded machine, and short enough that one that runs past it ends within a test's time.
const LIMIT: Duration = Duration::from_millis(500);

/// A role's limit ends its transaction that runs past it, which keeps nothing, and binds no transaction that ends inside it, nor one of the migrations' database role.
///
/// Scenario: a role that the test names is given a limit of 500 ms on each of its transactions. One of them writes the row 1 and is finished at once. A transaction of the migrations' database role, on a connection opened after the limit was set, since one opened before would keep none whatever its role was given, writes the row 2 and stays open, while another of the named role writes the row 3, sleeps on the server for 2 s, and is finished; then the open one is finished. It began before the one that the server ended and ended after it, so it ran past the same limit.
///
/// Expected behavior:
/// - the first is kept;
/// - the one that sleeps fails as `Failure::Lost`, at the sleep and at `finish`;
/// - the one of the migrations' database role is kept;
/// - the table holds the rows 1 and 2, and not 3.
#[tokio::test]
async fn a_roles_limit_ends_its_transaction_that_runs_past_it_and_no_other() {
    let role = NAMED[0];
    let test = fresh_with(Duration::from_secs(1), Duration::from_secs(10), &[role])
        .await
        .unwrap();
    test.kept(
        "CREATE TABLE marks (n integer);
        GRANT INSERT ON marks TO firstorder_test_bound",
    )
    .await
    .unwrap();
    let limited = test.as_role_within(role, LIMIT).await.unwrap().unwrap();
    let own = test
        .connected(NonZeroU32::MIN, TestDatabase::TIMEOUTS)
        .await
        .unwrap();

    let inside = marked(&limited, 1).await.finish().await;
    let open = marked(&own, 2).await;
    let mut past = marked(&limited, 3).await;
    let slept = sqlx::query("SELECT pg_sleep(2)")
        .execute(past.connection())
        .await
        .err()
        .map(|error| Failure::of(&error));
    let past = past.finish().await;
    let open = open.finish().await;
    let rows = marks(test.database()).await;
    test.remove().await.unwrap();

    assert_eq!(inside, Ok(()));
    assert_eq!((slept, past), (Some(Failure::Lost), Err(Failure::Lost)));
    assert_eq!(open, Ok(()));
    assert_eq!(rows, Ok(vec![1, 2]));
}

/// No limit is given to the migrations' database role, to the tests' superuser, or to a role that the test database was not made with.
///
/// Scenario: a test database is made with the migrations' database role and the superuser among the roles that the test names, and is asked for each within a limit of 500 ms, and for a role that it was not made with; then a new connection of each of the first two shows its limit.
///
/// Expected behavior:
/// - none of the three is handed out;
/// - the first two have no limit, `0`.
#[tokio::test]
async fn the_migrations_database_role_and_the_superuser_are_given_no_limit() {
    let wait = Duration::from_secs(1);
    let asked = fresh(wait, wait).await.unwrap();
    let [owner, superuser] = [asked.database().role(), asked.superuser().role()];
    asked.remove().await.unwrap();
    let test = fresh_with(wait, wait, &[&owner, &superuser]).await.unwrap();

    let mut handed = Vec::new();
    for role in [owner.as_str(), superuser.as_str(), NAMED[0]] {
        let within = test.as_role_within(role, LIMIT).await;
        handed.push(within.map(|database| database.is_some()));
    }
    let mut limits = Vec::new();
    for role in [&owner, &superuser] {
        let database = test.as_role(role).unwrap();
        let mut reading = database.begin().await.unwrap();
        let limit: String = sqlx::query_scalar("SELECT current_setting('transaction_timeout')")
            .fetch_one(reading.connection())
            .await
            .unwrap();
        limits.push(limit);
    }
    test.remove().await.unwrap();

    assert_eq!(handed, [Ok(false), Ok(false), Ok(false)]);
    assert_eq!(limits, ["0", "0"]);
}

/// Begins a transaction of `database` and writes the row `n` to the table `marks` in it.
async fn marked(database: &Database, n: i32) -> Transaction {
    let mut transaction = database.begin().await.unwrap();
    sqlx::query("INSERT INTO marks VALUES ($1)")
        .bind(n)
        .execute(transaction.connection())
        .await
        .unwrap();
    transaction
}

/// Returns the settings that two connections of `test`'s migrations' database role, open at once, and one of each of two roles that it names and of its superuser each show. The roles are asked at once, since most of the time goes to opening each one's connection.
async fn shown(test: &TestDatabase) -> [String; 5] {
    let owners = async {
        let mut both = (
            test.database().begin().await.unwrap(),
            test.database().begin().await.unwrap(),
        );
        (show(&mut both.0).await, show(&mut both.1).await)
    };
    let [bound, other] = NAMED.map(|role| test.as_role(role).unwrap());
    let ((first, second), bound, other, superuser) = tokio::join!(
        owners,
        alone(&bound),
        alone(&other),
        alone(test.superuser())
    );
    [first, second, bound, other, superuser]
}

/// Returns what a transaction of its own of `database` shows.
async fn alone(database: &Database) -> String {
    show(&mut database.begin().await.unwrap()).await
}

/// Returns what `transaction` shows of its connection.
async fn show(transaction: &mut Transaction) -> String {
    sqlx::query_scalar(SHOWN)
        .fetch_one(transaction.connection())
        .await
        .unwrap()
}

/// Returns `transaction`'s wait for a lock, and the session that it runs on.
async fn waited(transaction: &mut Transaction) -> (String, i32) {
    sqlx::query_as("SELECT current_setting('lock_timeout'), pg_backend_pid()")
        .fetch_one(transaction.connection())
        .await
        .unwrap()
}
