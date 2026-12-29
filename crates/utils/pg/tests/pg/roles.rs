// SPDX-License-Identifier: Apache-2.0
//! The roles of a test database: the migrations' database role, which owns it, a role that a test names when it is made, which a row rule binds, and the tests' superuser; the role that a database's handle names; and the two roles that a program makes where the server holds none. What keeps a role from serving is in `unready`.

mod unready;

use std::time::Duration;

use firstorder_pg::{Database, DatabaseRoles, Failure, TestDatabase, made_roles};
use sqlx::AssertSqlSafe;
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
            Duration::from_secs(1),
            Duration::from_secs(10),
            &[BOUND],
        ));
    }

    // They are removed at once: to remove one after another takes as long as to make them.
    let mut removing = JoinSet::new();
    let mut handed = Vec::new();
    for made in making.join_all().await {
        handed.push(made.map(|test| {
            let role = test.as_role(BOUND).is_some();
            removing.spawn(test.remove());
            role
        }));
    }
    for removed in removing.join_all().await {
        removed.unwrap();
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

/// Returns the names of a callers' role and of a platform's that no other test makes, since each opens with the name of `test`.
fn own(test: &TestDatabase) -> [String; 2] {
    ["callers", "platform"].map(|key| format!("{}_{key}", test.name()))
}

/// Runs `statement` as the superuser of `test`, in a transaction that it keeps.
async fn ran(test: &TestDatabase, statement: String) {
    let mut writing = test.superuser().begin().await.unwrap();
    sqlx::raw_sql(AssertSqlSafe(statement))
        .execute(writing.connection())
        .await
        .unwrap();
    writing.finish().await.unwrap();
}

/// A role that the server holds: its name, whether it may log in, whether it may make a database, whether it has a password, and its own settings, whatever the database.
type Held = (String, bool, bool, bool, Vec<String>);

/// Returns the settings of a role that was made to wait as [`TestDatabase::TIMEOUTS`] say.
fn waits() -> Vec<String> {
    [
        "lock_timeout=1000ms",
        "idle_in_transaction_session_timeout=10000ms",
    ]
    .map(str::to_owned)
    .to_vec()
}

/// Returns each role of `names` that the server of `test` holds, in the order of their names, as the tests' superuser reads them, who alone may read whether a role has a password.
async fn held(test: &TestDatabase, names: &[String]) -> Vec<Held> {
    let mut reading = test.superuser().begin().await.unwrap();
    sqlx::query_as(
        "SELECT r.rolname::text, r.rolcanlogin, r.rolcreatedb, a.rolpassword IS NOT NULL, coalesce(r.rolconfig, '{}')
        FROM pg_roles AS r JOIN pg_authid AS a ON a.oid = r.oid WHERE r.rolname = ANY ($1) ORDER BY r.rolname",
    )
    .bind(names)
    .fetch_all(reading.connection())
    .await
    .unwrap()
}

/// Drops the roles of `names` that a test made, and then its database.
async fn gone(test: TestDatabase, names: &[String]) {
    ran(&test, format!("DROP ROLE IF EXISTS {}", names.join(", "))).await;
    test.remove().await.unwrap();
}

/// A role that the server lacks is made so that it may log in, with no password, and waits by its own settings, and one that it holds and that may log in keeps its rights and its settings.
///
/// Scenario: the server holds a callers' role that may log in and make a database, and no platform's; the two are made, twice.
///
/// Expected behavior:
/// - each run ends well;
/// - the callers' role may still log in and make a database, and has no password and no setting of its own;
/// - the platform's is there, may log in and make no database, has no password, and has the two timeouts as its own settings.
#[tokio::test]
async fn a_missing_role_is_made_and_one_that_is_there_keeps_its_rights() {
    let test = fresh_with(Duration::from_secs(5), Duration::from_secs(10), &[])
        .await
        .unwrap();
    let names = own(&test);
    let [callers, platform] = &names;
    ran(&test, format!("CREATE ROLE {callers} LOGIN CREATEDB")).await;

    let roles = DatabaseRoles { callers, platform };
    let first = made_roles(test.superuser(), roles, TestDatabase::TIMEOUTS).await;
    let second = made_roles(test.superuser(), roles, TestDatabase::TIMEOUTS).await;
    let held = held(&test, &names).await;
    gone(test, &names).await;

    assert_eq!((first, second), (Ok(()), Ok(())));
    assert_eq!(
        held,
        [
            (callers.clone(), true, true, false, vec![]),
            (platform.clone(), true, false, false, waits())
        ]
    );
}

/// A role that the server holds and that may not log in is let log in, with no password and the two timeouts as its own settings, and keeps its rights.
///
/// Scenario: the server holds the two roles, neither of which may log in, as an earlier program left them, and the callers' may make a database; the two are made.
///
/// Expected behavior:
/// - the run ends well, and each may log in, has no password and has the two timeouts;
/// - the callers' role alone may still make a database.
#[tokio::test]
async fn a_role_that_is_there_and_may_not_log_in_is_let_log_in() {
    let test = fresh_with(Duration::from_secs(5), Duration::from_secs(10), &[])
        .await
        .unwrap();
    let names = own(&test);
    let [callers, platform] = &names;
    ran(
        &test,
        format!("CREATE ROLE {callers} NOLOGIN CREATEDB; CREATE ROLE {platform} NOLOGIN"),
    )
    .await;

    let roles = DatabaseRoles { callers, platform };
    let made = made_roles(test.superuser(), roles, TestDatabase::TIMEOUTS).await;
    let held = held(&test, &names).await;
    gone(test, &names).await;

    assert_eq!(made, Ok(()));
    assert_eq!(
        held,
        [
            (callers.clone(), true, true, false, waits()),
            (platform.clone(), true, false, false, waits())
        ]
    );
}

/// A maker that comes while another makes the same role waits for it, and then ends well.
///
/// Scenario: a transaction makes the callers' role, which may not log in, and is held open; the two roles are made, which comes to wait for a lock; the transaction is then kept.
///
/// Expected behavior:
/// - the second maker waited, and ends well;
/// - the server holds both roles, and each may log in.
#[tokio::test]
async fn two_makers_of_one_role_at_once_both_end_well() {
    let test = fresh_with(Duration::from_secs(5), Duration::from_secs(10), &[])
        .await
        .unwrap();
    let names = own(&test);
    let [callers, platform] = &names;
    let mut holding = test.superuser().begin().await.unwrap();
    sqlx::raw_sql(AssertSqlSafe(format!("CREATE ROLE {callers} NOLOGIN")))
        .execute(holding.connection())
        .await
        .unwrap();

    let roles = DatabaseRoles { callers, platform };
    let (made, waiter) = TestDatabase::both(
        made_roles(test.superuser(), roles, TestDatabase::TIMEOUTS),
        async {
            let waiter = test.waiter().await;
            holding.finish().await.unwrap();
            waiter
        },
    )
    .await;
    let held = held(&test, &names).await;
    gone(test, &names).await;

    assert!(matches!(waiter, Ok(Some(_))), "{waiter:?}");
    assert_eq!(made, Ok(()));
    let logs_in: Vec<bool> = held.iter().map(|role| role.1).collect();
    assert_eq!(logs_in, [true, true], "{held:?}");
}

/// A role that may make none is told so by Postgres's code where a role is missing, and is asked for no right where both are there, though neither may log in: they are left as they are.
///
/// Scenario: the migrations' database role, which may make no role, makes the two where the server holds the callers' alone, and again once the superuser has made the platform's.
///
/// Expected behavior:
/// - the first run is refused with Postgres's code `42501`, and makes nothing;
/// - the second ends well, and neither role may log in, or has a password or a setting of its own.
#[tokio::test]
async fn a_role_that_may_make_none_is_told_so_only_where_one_is_missing() {
    let test = fresh_with(Duration::from_secs(5), Duration::from_secs(10), &[])
        .await
        .unwrap();
    let names = own(&test);
    let [callers, platform] = &names;
    ran(&test, format!("CREATE ROLE {callers} NOLOGIN")).await;

    let roles = DatabaseRoles { callers, platform };
    let refused = made_roles(test.database(), roles, TestDatabase::TIMEOUTS).await;
    let missing = held(&test, &names).await;
    ran(&test, format!("CREATE ROLE {platform} NOLOGIN")).await;
    let found = made_roles(test.database(), roles, TestDatabase::TIMEOUTS).await;
    let left = held(&test, &names).await;
    gone(test, &names).await;

    assert_eq!(
        refused.as_ref().err().map(TestDatabase::code).as_deref(),
        Some("42501"),
        "{refused:?}"
    );
    let shut = |role: &String| (role.clone(), false, false, false, vec![]);
    assert_eq!(missing, [shut(callers)]);
    assert_eq!(found, Ok::<(), Failure>(()));
    assert_eq!(left, [shut(callers), shut(platform)]);
}
