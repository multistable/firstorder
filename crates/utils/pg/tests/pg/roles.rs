// SPDX-License-Identifier: Apache-2.0
//! The roles of a test database: the migrations' database role, which owns it, a role that a test names when it is made, which a row rule binds, and the tests' superuser; and the role that a database's handle names.

use std::time::Duration;

use firstorder_pg::Database;
use tokio::task::JoinSet;

use crate::fresh_with;

/// The role that these tests name: one that owns nothing, so that a row rule binds it.
const BOUND: &str = "firstorder_test_bound";

/// What a handle's role is, as its own transaction reads it: its name, whether it is a superuser, whether it may pass a row rule by, how many rows of the table `marks` it reads, how many roles it is a member of, and how many of the database's relations it owns.
type Seen = (String, bool, bool, i64, i64, i64);

/// Each handle runs as its own role: a role that a test names owns nothing, is a member of no role, is no superuser and may pass no row rule by, so that a rule binds it; the migrations' database role owns the tables and is not bound by their rules, since none is forced; the tests' superuser reads every row.
///
/// Scenario: a test database is made with the role `firstorder_test_bound`; the migrations' database role makes the table `marks`, keeps two rows in it, turns on its row rules with no policy, which lets no bound role read a row, and lets that role read it. Each of the three handles, that role's taken twice, reads what its role is.
///
/// Expected behavior:
/// - the named role is itself each time, is no superuser, may pass no rule by, reads no row, is a member of no role and owns nothing;
/// - the migrations' database role is no superuser and may pass no rule by, reads both rows as the table's owner, owns the one table, and is a member of one role alone, the one that reads every session's activity;
/// - the superuser's handle is a superuser, and reads both rows.
#[tokio::test]
async fn each_handle_is_its_own_role_and_a_row_rule_binds_a_named_one() {
    let test = fresh_with(Duration::from_secs(1), Duration::from_secs(10), &[BOUND])
        .await
        .unwrap();
    let bound = test.as_role(BOUND).unwrap();
    test.kept(
        "CREATE TABLE marks (n integer);
        INSERT INTO marks VALUES (1), (2);
        ALTER TABLE marks ENABLE ROW LEVEL SECURITY;
        GRANT SELECT ON marks TO firstorder_test_bound",
    )
    .await
    .unwrap();

    let named = seen(&bound).await;
    let again = seen(&test.as_role(BOUND).unwrap()).await;
    let owner = seen(test.database()).await;
    let superuser = seen(test.superuser()).await;
    drop(bound);
    test.remove().await.unwrap();

    let bound = (BOUND.to_owned(), false, false, 0, 0, 0);
    assert_eq!(
        (named, again, owner, (superuser.1, superuser.3)),
        (
            bound.clone(),
            bound,
            ("firstorder_test_owner".to_owned(), false, false, 2, 1, 1),
            (true, 2)
        )
    );
}

/// The waiter is the session that waits for a lock, whichever role it runs as.
///
/// Scenario: a test database is made with a named role; the migrations' database role makes the table `marks`, lets that role read it, and holds the lock that every other lock waits for; a transaction of the named role asks for the lock that a read takes, and says its session first; the waiter is asked; the hold ends.
///
/// Expected behavior:
/// - the waiter is the named role's session;
/// - once the hold ends, its transaction takes its lock.
#[tokio::test]
async fn the_waiter_is_the_session_that_waits_whichever_role_it_runs_as() {
    let test = fresh_with(Duration::from_secs(5), Duration::from_secs(10), &[BOUND])
        .await
        .unwrap();
    let bound = test.as_role(BOUND).unwrap();
    test.kept(
        "CREATE TABLE marks (n integer);
        GRANT SELECT ON marks TO firstorder_test_bound",
    )
    .await
    .unwrap();
    let mut holding = test.database().begin().await.unwrap();
    sqlx::query("LOCK TABLE marks IN ACCESS EXCLUSIVE MODE")
        .execute(holding.connection())
        .await
        .unwrap();
    let mut waiting = bound.begin().await.unwrap();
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

/// Makers of one named role on several test databases at once take turns, and each is handed the role.
///
/// Scenario: six test databases are made at once, each with the role `firstorder_test_bound`; each is asked for it.
///
/// Expected behavior:
/// - every test database is made, and none fails as the row of a role changed under it;
/// - each hands out the role.
#[tokio::test]
async fn makers_of_one_role_on_several_databases_at_once_take_turns() {
    let mut making = JoinSet::new();
    for _ in 0..6 {
        making.spawn(fresh_with(
            Duration::from_secs(5),
            Duration::from_secs(10),
            &[BOUND],
        ));
    }

    let mut handed = Vec::new();
    for made in making.join_all().await {
        let made = match made {
            Ok(test) => {
                let role = test.as_role(BOUND).is_some();
                test.remove().await.unwrap();
                Ok(role)
            }
            Err(failure) => Err(failure),
        };
        handed.push(made);
    }

    assert_eq!(
        handed,
        vec![Ok(true); 6],
        "Each is made and hands out the role."
    );
}

/// A test database hands out no role that it was not made with, whether or not the server holds it, so that a test's grant cannot come before a role that it takes.
///
/// Scenario: a test database is made with the role `firstorder_test_bound`, which the server then holds; a second is made with no role; each is asked for that role, and the first for `firstorder_test_other`, which it was not made with.
///
/// Expected behavior:
/// - the first hands out the role that it was made with, and not the other;
/// - the second hands out none, though the server holds the role.
#[tokio::test]
async fn a_role_that_a_test_database_was_not_made_with_is_not_handed_out() {
    let with = fresh_with(Duration::from_secs(1), Duration::from_secs(10), &[BOUND])
        .await
        .unwrap();
    let without = fresh_with(Duration::from_secs(1), Duration::from_secs(10), &[])
        .await
        .unwrap();

    let handed = [
        with.as_role(BOUND).is_some(),
        with.as_role("firstorder_test_other").is_some(),
        without.as_role(BOUND).is_some(),
    ];
    with.remove().await.unwrap();
    without.remove().await.unwrap();

    assert_eq!(handed, [true, false, false]);
}

/// Making a test database never changes the password of the server's own user, though a test names that user among the roles.
///
/// Scenario: the tests' superuser, whom the server's address logs in as, reads which transaction last wrote the row in which the server keeps that user and its password; a test database is made with that user among the roles that it names; the superuser reads it again. A password that is set writes the row anew, the same password too, and no other test writes it.
///
/// Expected behavior:
/// - the row's last writer is the same: no password was set or cleared.
#[tokio::test]
async fn making_a_test_database_never_changes_the_password_of_the_servers_own_user() {
    let wait = Duration::from_secs(1);
    let before = fresh_with(wait, wait, &[]).await.unwrap();
    let user = before.superuser().role();
    let first = last_writer(before.superuser()).await;

    let test = fresh_with(wait, wait, &[&user]).await.unwrap();
    let second = last_writer(before.superuser()).await;
    before.remove().await.unwrap();
    test.remove().await.unwrap();

    assert_eq!(second, first);
}

/// Returns the transaction that last wrote the row in which the server keeps the role that `database` logs in as, its password among the row's columns.
async fn last_writer(database: &Database) -> String {
    let mut reading = database.begin().await.unwrap();
    sqlx::query_scalar("SELECT xmin::text FROM pg_authid WHERE rolname = current_user")
        .fetch_one(reading.connection())
        .await
        .unwrap()
}

/// A database names the role that its connections log in as, which is the role that its transactions run as.
///
/// Scenario: a test database is made with the role `firstorder_test_bound`; its handle as the migrations' database role and its handle as that role each name their role, and a transaction of each reads its own.
///
/// Expected behavior:
/// - each names the role that its transaction reads: the migrations' database role, then the named one.
#[tokio::test]
async fn a_database_names_the_role_that_its_connections_log_in_as() {
    let test = fresh_with(Duration::from_secs(1), Duration::from_secs(10), &[BOUND])
        .await
        .unwrap();
    let mut named = Vec::new();
    let mut read = Vec::new();
    for database in [test.database().clone(), test.as_role(BOUND).unwrap()] {
        named.push(database.role());
        let mut reading = database.begin().await.unwrap();
        let role: String = sqlx::query_scalar("SELECT current_user::text")
            .fetch_one(reading.connection())
            .await
            .unwrap();
        drop(reading);
        read.push(role);
    }
    test.remove().await.unwrap();

    assert_eq!(named, ["firstorder_test_owner", BOUND]);
    assert_eq!(named, read);
}
