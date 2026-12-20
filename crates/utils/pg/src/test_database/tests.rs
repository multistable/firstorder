// SPDX-License-Identifier: Apache-2.0
//! The reading of the tests' server, held here since no caller can show it: a test cannot unset the variable, as `set_var` is `unsafe` and the workspace forbids it, nor make a test database against another password.

use std::ffi::OsString;
use std::time::Duration;

use super::{TestDatabase, TestFailure, address, server};
use crate::{Failure, Timeouts};

/// An unset variable and an empty one are both unset.
///
/// Scenario: the variable's value is read where it is absent, and where it is the empty text.
///
/// Expected behavior:
/// - both are `TestFailure::Unset`.
#[test]
fn an_unset_or_empty_variable_is_unset() {
    let unset = address(None).err();
    let empty = address(Some(OsString::new())).err();

    assert_eq!(
        [unset, empty],
        [Some(TestFailure::Unset), Some(TestFailure::Unset)]
    );
}

/// A value that is no Postgres address is unreadable, and a Postgres address is read.
///
/// Scenario: the variable's value is read where it holds words that are no address, and where it holds the address of a server on the loopback address.
///
/// Expected behavior:
/// - the words are `TestFailure::Unreadable`;
/// - the address is read as its host, its port, its user and its database.
#[test]
fn a_value_that_is_no_address_is_unreadable() {
    let words = address(Some(OsString::from("not an address"))).err();
    let read = address(Some(OsString::from(
        "postgresql://keeper@127.0.0.1:5432/postgres",
    )))
    .unwrap();

    assert_eq!(words, Some(TestFailure::Unreadable));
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

    let failure = TestDatabase::create_on(server.password("not-the-password"), timeouts)
        .await
        .err()
        .unwrap();

    assert_eq!(
        failure,
        TestFailure::Failed(Failure::Reported {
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
