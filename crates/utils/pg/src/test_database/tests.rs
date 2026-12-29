// SPDX-License-Identifier: Apache-2.0
//! The reading of the tests' server, held here since no caller can show it: a test cannot unset the variable, as `set_var` is `unsafe` and the workspace forbids it, nor make a test database against another password. So is a login by an address that holds the server's password, since the crate hands that address to a program's environment alone.

use std::ffi::OsString;
use std::time::Duration;

use sqlx::ConnectOptions as _;
use uuid::Uuid;

use super::{NotMade, PREFIX, TestDatabase, address, server};
use crate::{Address, Database, Failure, Flaw, Timeouts, Unready, unready};

/// An unset variable and an empty one are both unset.
///
/// Scenario: the variable's value is read where it is absent, and where it is the empty text.
///
/// Expected behavior:
/// - both are `NotMade::Unset`.
#[test]
fn an_unset_or_empty_variable_is_unset() {
    let unset = address(None).err();
    let empty = address(Some(OsString::new())).err();

    assert_eq!([unset, empty], [Some(NotMade::Unset), Some(NotMade::Unset)]);
}

/// A value that is no Postgres address is unreadable, and a Postgres address is read.
///
/// Scenario: the variable's value is read where it holds words that are no address, and where it holds the address of a server on the loopback address.
///
/// Expected behavior:
/// - the words are `NotMade::Unreadable`;
/// - the address is read as its host, its port, its user and its database.
#[test]
fn a_value_that_is_no_address_is_unreadable() {
    let words = address(Some(OsString::from("not an address"))).err();
    let read = address(Some(OsString::from(
        "postgresql://keeper@127.0.0.1:5432/postgres",
    )))
    .unwrap();

    assert_eq!(words, Some(NotMade::Unreadable));
    assert_eq!(
        (
            read.get_host(),
            read.get_port(),
            read.get_username(),
            read.get_database()
        ),
        ("127.0.0.1", 5432, "keeper", Some("postgres"))
    );
}

/// A test database that the server refuses to make says neither the server's address nor the password that it was given.
///
/// Scenario: a test database is made on the tests' server with a password that is not the server's.
///
/// Expected behavior:
/// - the failure is the server's own, reported with Postgres's code for a password that fails, `28P01`, and its words, which name the user;
/// - neither its words nor its debug text hold the password, or the server's host and port.
#[tokio::test]
async fn a_failure_says_neither_the_address_nor_the_password() {
    let server = server().unwrap();
    let place = format!("{}:{}", server.get_host(), server.get_port());
    let user = server.get_username().to_owned();
    let timeouts = Timeouts {
        lock: Duration::from_secs(1),
        idle: Duration::from_secs(1),
    };

    let failure = TestDatabase::create_on(server.password("not-the-password"), timeouts, &[])
        .await
        .err()
        .unwrap();

    assert_eq!(
        failure,
        NotMade::Failed(Failure::Reported {
            code: Some("28P01".to_owned()),
            words: format!("password authentication failed for user \"{user}\""),
        })
    );
    for text in [failure.to_string(), format!("{failure:?}")] {
        for secret in ["not-the-password", place.as_str()] {
            assert!(!text.contains(secret), "{text}");
        }
    }
}

/// A test database whose roles' settings the server refuses is dropped, and the server's failure is told.
///
/// Scenario: a test database of a known name is made on the tests' server with a wait for a lock of thirty days, longer than Postgres allows, so that the server refuses it as each role's setting in the database; then a second test database asks the server for a database of that name.
///
/// Expected behavior:
/// - the failure is the server's own, reported with Postgres's code for a value that a setting does not take, `22023`;
/// - the server holds no database of that name.
#[tokio::test]
async fn a_test_database_whose_settings_are_refused_is_dropped() {
    let server = server().unwrap();
    let name = format!("{PREFIX}{}", Uuid::new_v4().simple());
    let timeouts = Timeouts {
        lock: Duration::from_hours(30 * 24),
        idle: Duration::from_secs(1),
    };

    let failure = TestDatabase::create_named(server, name.clone(), timeouts, &[])
        .await
        .err()
        .unwrap();
    let asking = TestDatabase::create(Timeouts {
        lock: Duration::from_secs(1),
        idle: Duration::from_secs(1),
    })
    .await
    .unwrap();
    let mut transaction = asking.database().begin().await.unwrap();
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM pg_database WHERE datname = $1")
        .bind(&name)
        .fetch_one(transaction.connection())
        .await
        .unwrap();
    drop(transaction);
    asking.remove().await.unwrap();

    let code = match &failure {
        NotMade::Failed(failure) => TestDatabase::code(failure),
        NotMade::Unset | NotMade::Unreadable => format!("{failure:?}"),
    };
    assert_eq!(code, "22023");
    assert_eq!(left, 0);
}

/// An address with another user keeps its password and its database, so that the other user logs in there by it.
///
/// Scenario: a test database is made with a named role, which has the server's own password, as each role of the tests has; its address, as the migrations' database role takes it, is read, given the named role as its user, and opened with that; a transaction there reads the role that its session logged in as, and its database.
///
/// Expected behavior:
/// - both addresses hold a password;
/// - the server lets the named role in, by the password that it checks;
/// - the session logged in as the named role, to the test database.
#[tokio::test]
async fn an_address_with_another_user_logs_in_by_the_same_password() {
    let role = "firstorder_test_bound";
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[role])
        .await
        .unwrap();
    let given = Address::read(test.address.to_url_lossy().as_str()).unwrap();
    let other = given.with_user(role).unwrap();

    let opened = Database::open(&other).await;
    let read: Result<(String, String), Failure> = match opened {
        Ok(database) => {
            let mut reading = database.begin().await.unwrap();
            sqlx::query_as("SELECT session_user::text, current_database()::text")
                .fetch_one(reading.connection())
                .await
                .map_err(|error| Failure::of(&error))
        }
        Err(failure) => Err(failure),
    };
    let name = test.name().to_owned();
    test.remove().await.unwrap();

    assert_eq!(
        (given.holds_password(), other.holds_password(), read),
        (true, true, Ok((role.to_owned(), name)))
    );
}

/// A superuser's login is read as itself, though its address asks for another session's role: Postgres sets `session_authorization` itself as a login completes, over what a client sends as it opens, and says nothing of what was sent. So no login hides behind a role that a row rule binds.
///
/// Scenario: a role of the test's own is made a superuser; the test database is opened as it by two addresses, whose options set `session_authorization`, and then `role`, to the named role, which a row rule binds; of each, what keeps it from serving is read, and the two roles that a connection shows.
///
/// Expected behavior:
/// - the server lets both in, and each logged in as the test's own role;
/// - the first runs as that role too, and its one reason is that it is a superuser;
/// - the second runs as the named role, and its one reason is that it is switched: so the server was sent what each address's options hold.
#[tokio::test]
async fn a_superusers_login_that_asks_for_another_sessions_role_is_read_as_itself() {
    let bound = "firstorder_test_bound";
    let login = format!("firstorder_planted_{}_session", Uuid::new_v4().simple());
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[&login, bound])
        .await
        .unwrap();
    test.administered(format!("ALTER ROLE {login} SUPERUSER"))
        .await
        .unwrap();

    let mut read = Vec::new();
    for setting in ["session_authorization", "role"] {
        let mut given = test.address.to_url_lossy();
        let option = format!("options[{setting}]");
        given.query_pairs_mut().append_pair(&option, bound);
        let asking = Address::read(given.as_str()).unwrap();
        let database = Database::open(&asking.with_user(&login).unwrap())
            .await
            .unwrap();
        let reasons = unready(&database).await.unwrap();
        let mut reading = database.begin().await.unwrap();
        let shown: (String, String) =
            sqlx::query_as("SELECT session_user::text, current_user::text")
                .fetch_one(reading.connection())
                .await
                .unwrap();
        read.push((shown, reasons));
    }
    test.administered(format!("DROP ROLE {login}"))
        .await
        .unwrap();
    test.remove().await.unwrap();

    let itself = (login.clone(), login.clone());
    let superuser = Flaw::Superuser {
        role: login.clone(),
    };
    let role = bound.to_owned();
    let other = (login.clone(), role.clone());
    assert_eq!(
        read,
        [
            (itself, vec![Unready::Passes(superuser)]),
            (other, vec![Unready::Switched { login, role }]),
        ]
    );
}
