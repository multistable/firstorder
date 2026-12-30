// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres, held to each clause of an automation's making of its port's suite, each on an empty database of access's shape, as the migrations' database role, which alone may make one. Then what only Postgres shows of it: the ids that its table takes.

use access_ports::suite;
use firstorder_access_infrastructure::testing::{DatabaseRole, Empty};
use wire::object::Id;

/// An organisation keeps one automation of an id, and another organisation keeps one of its own.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the migrations' database role, which makes an automation.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_automation_is_kept_once_by_its_id_in_each_organisation() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::an_automation_is_kept_once_by_its_id_in_each_organisation(&empty).await;
    empty.remove().await.unwrap();
}

/// No automation is kept in an organisation that is not there, or that was removed, even one of an id that is taken there.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the migrations' database role, which makes an automation.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn no_automation_is_kept_in_an_organisation_that_is_not_there() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::no_automation_is_kept_in_an_organisation_that_is_not_there(&empty).await;
    empty.remove().await.unwrap();
}

/// An automation kept in a unit that has not locked the tokens is misused, and is not kept.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the migrations' database role, which makes an automation.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_automation_kept_without_the_tokens_lock_is_misused() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::an_automation_kept_without_the_tokens_lock_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// Texts at each edge of an automation's id: its length, its first character, its last, and those between.
const EDGES: [&str; 13] = [
    "",
    "a",
    "a1",
    "a-b",
    "abcdefghijklmnopqrstuvwxyz0123456789-abcdefghijklmnopqrstuvwxyz",
    "abcdefghijklmnopqrstuvwxyz0123456789-abcdefghijklmnopqrstuvwxyz0",
    "a-",
    "1a",
    "-a",
    "aB",
    "a_b",
    "a b",
    "aé",
];

/// The table takes a text as an automation's id exactly where the id's type takes it, at each of its edges.
///
/// Scenario: `acme` and an automation's actor are kept; each text at an edge of an id (none, one character, 63 and 64, a first character that is a digit or a hyphen, a last one that is a hyphen, and one between that is upper case, an underscore, a space or not ASCII) is read as an `Id`, and inserted by hand as the id of that actor's row, in a transaction of its own that is dropped.
///
/// Expected behavior:
/// - the table takes the four texts that the type takes, and refuses each other, by the check `automations_id_check`.
#[tokio::test]
async fn the_table_takes_the_automations_ids_that_the_type_takes() {
    let empty = Empty::create().await.unwrap();
    let acme = "acme".parse().unwrap();
    empty.keep_members(&acme, &[]).await.unwrap();
    let actor = suite::actor(1);
    empty.keep_automation(&acme, actor).await.unwrap();
    let mut table = Vec::new();
    for text in EDGES {
        let mut writing = empty.database().begin().await.unwrap();
        let error = sqlx::query("INSERT INTO automations (org, id, actor) VALUES ('acme', $1, $2)")
            .bind(text)
            .bind(actor.as_uuid())
            .execute(writing.connection())
            .await
            .err();
        drop(writing);
        table.push(error.map(|error| {
            let error = error.into_database_error().unwrap();
            error.constraint().map(ToOwned::to_owned)
        }));
    }
    empty.remove().await.unwrap();

    let typed: Vec<Option<Option<String>>> = EDGES
        .iter()
        .map(|text| {
            let refused = text.parse::<Id>().err();
            refused.map(|_| Some("automations_id_check".to_owned()))
        })
        .collect();
    assert_eq!(table, typed);
    assert_eq!(typed.iter().filter(|refused| refused.is_none()).count(), 4);
}
