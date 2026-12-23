// SPDX-License-Identifier: Apache-2.0
//! The roles of a test database, as a deployment's database has them, and the handle that the tests' superuser takes.

use std::time::Duration;

use firstorder_pg::{Address, Database, TestDatabase};

use crate::fresh;

/// What a handle's role is, as its own transaction reads it: its name, whether it is a superuser, whether it may pass a row rule by, how many rows of the table `marks` it reads, how many roles it is a member of, and how many of the database's relations it owns.
type Seen = (String, bool, bool, i64, i64, i64);

/// Each handle runs as its own role: the server's two own nothing, are members of no role, are no superusers and may pass no row rule by, so that a rule binds them; the migrations' role owns the tables and is not bound by their rules, since none is forced; the tests' superuser reads every row.
///
/// Scenario: the migrations' role makes the table `marks`, keeps two rows in it, turns on its row rules with no policy, which lets no bound role read a row, and lets the server's two roles read it. Each of the four handles reads what its role is.
///
/// Expected behavior:
/// - the front's role and the engine's are the tests' own, are no superusers, may pass no rule by, read no row, are members of no role and own nothing;
/// - the migrations' role is no superuser and may pass no rule by, reads both rows as the table's owner, owns the one table, and is a member of one role alone, the one that reads every session's activity;
/// - the superuser's handle is a superuser, and reads both rows.
#[tokio::test]
async fn each_handle_is_its_own_role_and_a_row_rule_binds_the_servers_two() {
    let test = fresh(Duration::from_secs(1), Duration::from_secs(10))
        .await
        .unwrap();
    test.kept(
        "CREATE TABLE marks (n integer);
        INSERT INTO marks VALUES (1), (2);
        ALTER TABLE marks ENABLE ROW LEVEL SECURITY;
        GRANT SELECT ON marks TO firstorder_test_front, firstorder_test_engine",
    )
    .await
    .unwrap();

    let front = seen(test.front()).await;
    let engine = seen(test.engine()).await;
    let owner = seen(test.database()).await;
    let superuser = seen(test.superuser()).await;
    test.remove().await.unwrap();

    let bound = |role: &str| (format!("firstorder_test_{role}"), false, false, 0, 0, 0);
    assert_eq!(
        (front, engine, owner, (superuser.1, superuser.3)),
        (
            bound("front"),
            bound("engine"),
            ("firstorder_test_owner".to_owned(), false, false, 2, 1, 1),
            (true, 2)
        )
    );
}

/// The test database's address opens it as the migrations' role, and is the one that it gives a program's environment.
///
/// Scenario: a test database is made; its address is read and opened, and given to a command's environment.
///
/// Expected behavior:
/// - the opened database is the test database, and its role the migrations' role;
/// - the command's environment holds the same address.
#[tokio::test]
async fn the_address_opens_the_database_as_the_migrations_role() {
    let test = fresh(Duration::from_secs(1), Duration::from_secs(10))
        .await
        .unwrap();
    let address = Address::read(&test.address()).unwrap();
    let opened = Database::open(&address, TestDatabase::TIMEOUTS)
        .await
        .unwrap();
    let mut reading = opened.begin().await.unwrap();
    let (database, user): (String, String) =
        sqlx::query_as("SELECT current_database()::text, current_user::text")
            .fetch_one(reading.connection())
            .await
            .unwrap();
    drop(reading);
    drop(opened);
    let mut command = std::process::Command::new("firstorder");
    test.hand_to(&mut command, "FIRSTORDER_DATABASE");
    let given = command
        .get_envs()
        .find_map(|(name, value)| (name == "FIRSTORDER_DATABASE").then_some(value))
        .flatten()
        .and_then(|value| value.to_str())
        .map(str::to_owned);
    let name = test.name().to_owned();
    let whole = test.address();
    test.remove().await.unwrap();

    assert_eq!((database, user), (name, "firstorder_test_owner".to_owned()));
    assert_eq!(given, Some(whole));
}

/// The waiter is the session that waits for a lock, whichever role it runs as.
///
/// Scenario: the migrations' role holds the table `marks`'s lock that every other lock waits for; a transaction of the front's role, which may read the table, asks for the lock that a read takes, and says its session first; the waiter is asked; the hold ends.
///
/// Expected behavior:
/// - the waiter is the front's session;
/// - once the hold ends, the front's transaction takes its lock.
#[tokio::test]
async fn the_waiter_is_the_session_that_waits_whichever_role_it_runs_as() {
    let test = fresh(Duration::from_secs(5), Duration::from_secs(10))
        .await
        .unwrap();
    test.kept(
        "CREATE TABLE marks (n integer);
        GRANT SELECT ON marks TO firstorder_test_front",
    )
    .await
    .unwrap();
    let mut holding = test.database().begin().await.unwrap();
    sqlx::query("LOCK TABLE marks IN ACCESS EXCLUSIVE MODE")
        .execute(holding.connection())
        .await
        .unwrap();
    let mut waiting = test.front().begin().await.unwrap();
    let session: i32 = sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(waiting.connection())
        .await
        .unwrap();

    let (locked, waiter) = tokio::join!(
        sqlx::query("LOCK TABLE marks IN ACCESS SHARE MODE").execute(waiting.connection()),
        async {
            let waiter = test.waiter().await;
            holding.finish().await.unwrap();
            waiter
        },
    );
    let locked = locked.map(drop).map_err(|error| error.to_string());
    drop(waiting);
    test.remove().await.unwrap();

    assert_eq!(waiter, Ok(Some(session)));
    assert_eq!(locked, Ok(()));
}

/// Returns what `database`'s role is, as a transaction of its own reads it.
async fn seen(database: &Database) -> Seen {
    let mut reading = database.begin().await.unwrap();
    sqlx::query_as(
        "SELECT rolname::text, rolsuper, rolbypassrls,
            (SELECT count(*) FROM marks),
            (SELECT count(*) FROM pg_auth_members WHERE member = r.oid),
            (SELECT count(*) FROM pg_class WHERE relowner = r.oid)
        FROM pg_roles r WHERE rolname = current_user",
    )
    .fetch_one(reading.connection())
    .await
    .unwrap()
}
