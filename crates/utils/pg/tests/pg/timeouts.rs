// SPDX-License-Identifier: Apache-2.0
//! How long each role's connections wait for a lock and let a transaction sit idle: the role's own settings.

use std::num::NonZeroU32;
use std::time::Duration;

use firstorder_pg::{Database, TestDatabase, Timeouts, Transaction};

use crate::{fresh, fresh_with};

/// The two roles that the first test names.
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

    let settings = [shown(&briefest).await, shown(&rounded).await];
    briefest.remove().await.unwrap();
    rounded.remove().await.unwrap();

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

/// Returns the settings that two connections of `test`'s migrations' database role, open at once, and one of each of two roles that it names and of its superuser each show.
async fn shown(test: &TestDatabase) -> [String; 5] {
    let mut both = (
        test.database().begin().await.unwrap(),
        test.database().begin().await.unwrap(),
    );
    [
        show(&mut both.0).await,
        show(&mut both.1).await,
        alone(&test.as_role(NAMED[0]).unwrap()).await,
        alone(&test.as_role(NAMED[1]).unwrap()).await,
        alone(test.superuser()).await,
    ]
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
