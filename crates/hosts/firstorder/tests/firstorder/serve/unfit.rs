// SPDX-License-Identifier: Apache-2.0
//! `serve` on a database that nobody made ready for it: one that is empty, or lacks a migration, which it refuses and leaves as it was, since `migrate` alone brings a database to the program's tables; one whose history does not fit the program's migrations, which it refuses as a fault and leaves as it was; and one that holds no organisation, which it serves, with none.

use pg::TestDatabase;
use serde_json::{Value, json};

use super::{LOCAL, LOOPBACK, SCHEMA, VARIABLE, asked, fresh, serve, started, stopped};
use crate::calls::{made_up, settings_of};
use crate::organisations::{listed, migrated};
use crate::running::ended;
use crate::schema::admitted;

/// Runs `serve` on `test`, which it refuses, and returns the details of its refusal, once it is seen to be the one of a database that lacks migrations: `usage`, exit 2, with a fix that says to run `migrate` there and then `serve` again.
fn unfit(test: &TestDatabase) -> Value {
    let mut command = serve(&["--listen", LOOPBACK]);
    test.hand_to(&mut command, VARIABLE);
    let (exit, answer) = ended(&mut command);
    assert!(admitted(SCHEMA, &answer), "{answer}");
    assert_eq!((exit, &answer["error"]["code"]), (Some(2), &json!("usage")));
    assert_eq!(
        answer["fix"],
        "Run `migrate` on the database, which brings it to this program's tables, or name the database that this program serves on; then run `serve` again."
    );
    answer["error"]["details"].clone()
}

/// `serve` on an empty database is refused, since it runs no migration, and leaves the database as empty as it was.
///
/// Scenario: the program serves on an empty test database, and the names of the database's tables are then listed.
///
/// Expected behavior:
/// - it exits 2, refused `usage`, whose fix says to run `migrate` on the database and then `serve` again, and whose details name access, whose migrations come first;
/// - the database holds no table.
#[tokio::test]
async fn serve_on_an_empty_database_is_refused_and_makes_no_table() {
    let test = fresh().await;

    let details = unfit(&test);
    let tables = test.tables().await.unwrap();
    test.remove().await.unwrap();

    assert_eq!(details["context"], "access");
    assert_eq!(tables, [""; 0]);
}

/// `serve` on a database that lacks one migration, of whichever context, is refused with that migration, and runs neither it nor any other.
///
/// Scenario: a test database is brought to the program's tables by `migrate`; the last migration is taken by hand out of the flow's history, then out of the board's, and then out of access's, and after each the program serves on it.
///
/// Expected behavior:
/// - each run exits 2, refused `usage`, whose fix says to run `migrate` on the database and then `serve` again, and whose details give the context whose migration was taken out last, and that migration alone;
/// - after the three, each history still lacks its last migration, and the database holds the tables that it held.
#[tokio::test]
async fn serve_on_a_database_that_lacks_a_migration_is_refused_and_runs_none() {
    let test = fresh().await;
    migrated(&test);
    let before = test.tables().await.unwrap();
    let mut lacked = Vec::new();

    for (context, history) in [
        ("flow", flow_infrastructure::HISTORY),
        ("board", board_infrastructure::HISTORY),
        ("access", access_infrastructure::HISTORY),
    ] {
        let mut held = test.versions(history).await.unwrap();
        let last = held.pop().unwrap();
        test.take_out_the_migration(history, last).await.unwrap();
        let details = unfit(&test);
        assert_eq!(
            (&details["context"], &details["migrations"]),
            (&json!(context), &json!([last]))
        );
        lacked.push((history, held));
    }
    let mut after = Vec::new();
    for (history, _) in &lacked {
        after.push((*history, test.versions(history).await.unwrap()));
    }
    let tables = test.tables().await.unwrap();
    test.remove().await.unwrap();

    assert_eq!(after, lacked);
    assert_eq!(tables, before);
}

/// `serve` on a database whose history does not fit the program's migrations, since one has changed since it ran, is refused as a fault, and leaves the database as it was: its tables are not known to be the program's.
///
/// Scenario: a test database is brought to the program's tables by `migrate`; the board's history is given another checksum of its first migration by hand, and the program serves on it.
///
/// Expected behavior:
/// - it exits 1, refused `bug`, whose message names the migration 1 of the history `board_migrations`, which has changed since it ran;
/// - the database holds the tables that it held, and each history the migrations that it held.
#[tokio::test]
async fn serve_on_a_database_whose_history_does_not_fit_is_refused_and_left_as_it_was() {
    let test = fresh().await;
    migrated(&test);
    test.kept("UPDATE board_migrations SET checksum = '\\x00' WHERE version = 1")
        .await
        .unwrap();
    let before = held(&test).await;
    let mut command = serve(&["--listen", LOOPBACK]);
    test.hand_to(&mut command, VARIABLE);

    let (exit, answer) = ended(&mut command);
    let after = held(&test).await;
    test.remove().await.unwrap();

    assert!(admitted(SCHEMA, &answer), "{answer}");
    assert_eq!((exit, &answer["error"]["code"]), (Some(1), &json!("bug")));
    let message = answer["error"]["message"].as_str().unwrap();
    assert!(
        message.contains("migration 1 of the history `board_migrations` ran and has since changed"),
        "{message}"
    );
    assert_eq!(after, before);
}

/// Returns the names of the tables that `test` holds, and the migrations that the history of access, of the board and of the flow each holds, in that order.
async fn held(test: &TestDatabase) -> (Vec<String>, Vec<Vec<i64>>) {
    let mut histories = Vec::new();
    for history in [
        access_infrastructure::HISTORY,
        board_infrastructure::HISTORY,
        flow_infrastructure::HISTORY,
    ] {
        histories.push(test.versions(history).await.unwrap());
    }
    (test.tables().await.unwrap(), histories)
}

/// `serve` on a database of the program's tables that holds no organisation starts, serves none, and makes none.
///
/// Scenario: a test database is brought to the program's tables by `migrate`, with no organisation; the program serves on it, is asked `/readyz`, and is asked for the settings of `local` by a made-up token of `local`; it is sent a request to end, and `org list` is run.
///
/// Expected behavior:
/// - it is ready, answers the settings 401 `not_signed_in`, and exits 0;
/// - `org list` lists nothing.
#[tokio::test]
async fn serve_on_a_database_with_no_organisation_starts_and_serves_none() {
    let test = fresh().await;
    migrated(&test);
    let mut command = serve(&["--listen", LOOPBACK]);
    test.hand_to(&mut command, VARIABLE);
    let (running, listen) = started(&mut command);

    let ready = asked(listen, "/readyz");
    let (status, settings) = settings_of(LOCAL, listen, &made_up(LOCAL));
    let (exit, answer) = stopped(running, "TERM");
    let organisations = listed(&test);
    test.remove().await.unwrap();

    assert_eq!((ready, exit), (200, Some(0)), "{answer}");
    assert_eq!(
        (status, &settings["error"]["code"]),
        (401, &json!("not_signed_in"))
    );
    assert_eq!(organisations, []);
}
