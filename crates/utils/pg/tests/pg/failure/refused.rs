// SPDX-License-Identifier: Apache-2.0
//! A new connection that is refused since the database was opened: what a store reads it as, and the one log line that says why.

use firstorder_pg::{Failure, Reading, TestDatabase};
use serde_json::json;
use uuid::Uuid;

use crate::logged::{lines_of, logging};

/// A login that the server refuses since the database was opened is reported with Postgres's code, and read by a store as a connection that is lost: a password that has ended says nothing of the store's rows.
///
/// Scenario: a role of the test's own begins a transaction and holds it, so that each next one takes a new connection; the role then loses its right to log in, and a transaction is begun; it is given the right back and loses its password, and another is begun.
///
/// Expected behavior:
/// - neither is begun: the first fails with Postgres's code for a role that may not log in, `28000`, and the second with that for a password that fails, `28P01`;
/// - a store reads each as lost, and not as corrupt.
#[tokio::test]
async fn a_login_refused_since_the_database_was_opened_is_lost() {
    let login = format!("firstorder_planted_{}_login", Uuid::new_v4().simple());
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[&login])
        .await
        .unwrap();
    let database = test.as_role(&login).unwrap();

    let held = database.begin().await.unwrap();
    let mut refused = Vec::new();
    for change in ["NOLOGIN", "LOGIN PASSWORD NULL"] {
        test.administered(format!("ALTER ROLE {login} {change}"))
            .await
            .unwrap();
        refused.push(database.begin().await.err().unwrap());
    }
    drop(held);
    test.administered(format!("DROP ROLE {login}"))
        .await
        .unwrap();
    test.remove().await.unwrap();

    let codes: Vec<String> = refused.iter().map(TestDatabase::code).collect();
    let read: Vec<Reading> = refused.into_iter().map(Reading::from).collect();
    assert_eq!(codes, ["28000", "28P01"]);
    assert_eq!(read, [Reading::Lost, Reading::Lost]);
}

/// A connection that was refused since the database was opened is one log line, of its code or its case alone, where a store reads it as lost and drops why.
///
/// Scenario: a store reads five failures, with words that name between them a user, a database and a host: a login refused as `28000` and as `28P01`, a database that is not there, a server whose certificate was refused, and one that declined to speak TLS; then a connection that broke, one that was not given in time, and a right to connect that the role lost, `42501`.
///
/// Expected behavior:
/// - each of the first five is lost, and is one line, in order: a warning that holds the event, the outcome and the code or the case, and nothing else, so no word of Postgres's or of the TLS library's, no host and no user's name;
/// - the other three are lost, busy and corrupt, and none of them is a line.
#[test]
fn a_refused_connection_is_one_line_of_its_code_or_its_case_alone() {
    let reported = |code: &str, words: &str| Failure::Reported {
        code: Some(code.to_owned()),
        words: words.to_owned(),
    };
    let refused = [
        reported("28000", "role \"keeper\" is not permitted to log in"),
        reported(
            "28P01",
            "password authentication failed for user \"keeper\"",
        ),
        reported("3D000", "database \"served\" does not exist"),
        Failure::Unbelieved {
            words: "certificate not valid for name \"db.example\"".to_owned(),
        },
        Failure::Declined {
            words: "received fatal alert: UnknownCA".to_owned(),
        },
    ];
    let others = [
        Failure::Lost,
        Failure::Busy,
        reported("42501", "permission denied for database \"served\""),
    ];
    let logged = logging();

    let read = refused.map(Reading::from);
    let read_others = others.map(Reading::from);
    let lines = lines_of(&logged, "");

    let line = |code: &str| {
        json!({
            "level": "WARN",
            "target": "firstorder_pg::failure",
            "event": "database.connection",
            "outcome": "failed",
            "code": code,
        })
    };
    assert_eq!(
        lines,
        ["28000", "28P01", "3D000", "unbelieved", "declined"].map(line)
    );
    assert!(read.iter().all(|read| *read == Reading::Lost), "{read:?}");
    assert_eq!(
        read_others,
        [
            Reading::Lost,
            Reading::Busy,
            Reading::Corrupt("Postgres failed with `42501`.".to_owned()),
        ]
    );
}
