// SPDX-License-Identifier: Apache-2.0
//! `up` where no run of the built program can show it: roles that the server lacks, which every other test of the server may have made, and a log that an earlier release kept without digests. What `up` leaves on a database is held by the built program's tests, and what it does with a Postgres of its own by `machine`.

mod machine;

use pg::{Address, DatabaseRoles, Failure, TestDatabase};
use serde_json::json;
use wire::Code;

use super::{ROLES, prepared};
use crate::handed::address;
use crate::refusals::unmade;
use crate::refused::parts;
use crate::tables::tests::{both, undigested};

/// Two roles that could not be made are refused by why: where the role of the address may make none, as a wrong line that says which two are missing; and where the database was busy or went, as anywhere.
///
/// Scenario: the making of the two roles fails with Postgres's code for a right that is not held, `42501`; then as `Busy`; then as `Lost`; then with another code.
///
/// Expected behavior:
/// - the first is `usage`, whose details name the database and the two roles, and whose fix is to have the server's administrator make whichever is missing;
/// - the others are `busy`, `away` and `bug`.
#[test]
fn roles_that_could_not_be_made_are_refused_by_why() {
    let address = Address::read("postgresql://keeper@db.example/firstorder").unwrap();
    let reported = |code: &str| Failure::Reported {
        code: Some(code.to_owned()),
        words: "the server's own words".to_owned(),
    };

    let missing = unmade(reported("42501"), ROLES, &address, "up");
    let others = [Failure::Busy, Failure::Lost, reported("22023")]
        .map(|failure| unmade(failure, ROLES, &address, "up").refusal.code());

    let (code, _, fix, details) = parts(&missing);
    assert_eq!(code, Code::Usage);
    assert_eq!(
        fix,
        "Have the server's administrator make whichever of the two roles that the details name is missing, then run `up` again."
    );
    assert_eq!(
        details,
        json!({
            "database": "db.example/firstorder",
            "roles": ["firstorder_front", "firstorder_engine"],
        })
    );
    assert_eq!(others, [Code::Busy, Code::Away, Code::Bug]);
}

/// The two roles are made before the tables, whose migrations grant to them: where they cannot be made, no migration has run.
///
/// Scenario: the migrations' database role of an empty test database, which may make no role, prepares it for two roles that the server does not hold, whose names open with the database's own.
///
/// Expected behavior:
/// - it is refused `usage`, whose details name the two roles, and not for a migration that found no such role;
/// - the database holds no table.
#[tokio::test]
async fn the_roles_are_made_before_the_tables() {
    let test = TestDatabase::create(TestDatabase::TIMEOUTS).await.unwrap();
    let address = Address::read("postgresql://keeper@db.example/firstorder").unwrap();
    let [callers, platform] = ["callers", "platform"].map(|key| format!("{}_{key}", test.name()));
    let roles = DatabaseRoles {
        callers: &callers,
        platform: &platform,
    };

    let answer = prepared(test.database(), roles, &address, "up").await;
    let tables = test.tables().await.unwrap();
    test.remove().await.unwrap();

    let refused = answer.err().unwrap();
    let (code, message, _, details) = parts(&refused);
    assert_eq!(code, Code::Usage, "{message}");
    assert_eq!(details["roles"], json!([callers, platform]));
    assert!(tables.is_empty(), "{tables:?}");
}

/// A database whose log holds a line kept without a digest is refused by `up` as by `migrate`, before any context's migrations run on it, and is left as it was.
///
/// Scenario: a database whose log an earlier release kept without digests is prepared for `up`, for the role that the test connects as; the names of its tables and its history are listed before and after.
///
/// Expected behavior:
/// - it is refused `usage`, whose message says that the log holds lines kept without a digest, and why they are given none, and whose fix says to begin the log again on a new, empty database;
/// - the database holds the tables that it held, and its history the migrations that it held.
#[tokio::test]
async fn up_refuses_a_log_kept_without_digests_and_makes_nothing() {
    let empty = undigested().await;
    let before = (
        empty.tables().await.unwrap(),
        empty.versions().await.unwrap(),
    );
    let at = Address::read(&address(&empty)).unwrap();

    let database = empty.database();
    let answer = prepared(database, both(&database.role()), &at, "up").await;
    let after = (
        empty.tables().await.unwrap(),
        empty.versions().await.unwrap(),
    );
    empty.remove().await.unwrap();

    let (code, message, fix, _) = parts(&answer.err().unwrap());
    assert_eq!(code, Code::Usage, "{message} {fix}");
    assert!(
        message.ends_with("Its log holds lines that were kept without a digest, and a digest given to them now would vouch for nothing."),
        "{message}"
    );
    assert!(fix.starts_with("Name a new, empty database, "), "{fix}");
    assert!(fix.contains("begin the log again there"), "{fix}");
    assert_eq!(after, before);
}
