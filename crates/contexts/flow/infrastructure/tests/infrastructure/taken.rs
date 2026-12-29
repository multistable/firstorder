// SPDX-License-Identifier: Apache-2.0
//! What the engine has taken, as the store on Postgres keeps it: how far it took each organisation's arrivals and the attempt that it removes once it is gone, held to each clause of the port's suite; and the migration that keeps the first, and lets the callers' database role read it.

use firstorder_flow_infrastructure::{HISTORY, migrate};
use flow_ports::suite;
use pg::{Failure as Postgres, TestDatabase, Unmigrated};

use crate::empty::{DatabaseRole, Empty, bound};

/// How far the engine has taken an organisation's arrivals is kept beside how far it has followed its log, and moves only forward.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn what_the_engine_has_taken_moves_only_forward_beside_what_it_followed() {
    let empty = Empty::create().await.unwrap();
    suite::what_the_engine_has_taken_moves_only_forward_beside_what_it_followed(&empty).await;
    empty.remove().await.unwrap();
}

/// How far the engine has taken an organisation's arrivals is kept beside how far it has followed its log, and moves only forward, by the store's own statements, as the migrations' database role runs them, which no row rule binds, so that the store's own filters are what keeps the organisations apart.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn what_the_engine_has_taken_moves_only_forward_beside_what_it_followed_as_the_migrations_database_role()
 {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::what_the_engine_has_taken_moves_only_forward_beside_what_it_followed(&empty).await;
    empty.remove().await.unwrap();
}

/// A claimed attempt that is known to be gone is removed by its number, and no other with it.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_attempt_that_is_gone_is_removed_by_its_number() {
    let empty = Empty::create().await.unwrap();
    suite::an_attempt_that_is_gone_is_removed_by_its_number(&empty).await;
    empty.remove().await.unwrap();
}

/// A claimed attempt that is known to be gone is removed by its number, and no other with it, by the store's own statements, as the migrations' database role runs them, which no row rule binds, so that the store's own filters are what keeps the organisations apart.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_attempt_that_is_gone_is_removed_by_its_number_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::an_attempt_that_is_gone_is_removed_by_its_number(&empty).await;
    empty.remove().await.unwrap();
}

/// The migration that grants the callers' database role the read of what the engine has taken is refused, on a database that ran those before it, where its run is not told that role's name; and it keeps nothing, so that a later run told it grants that read, and no other of a place.
///
/// Scenario: an empty database runs the flow's migrations before the eighth, told both names; then every migration, told only the platform's; then the versions that ran are read; then every migration is run, told both, after which the callers' database role reads by hand, bound to `acme`, what is taken in each organisation, and then how far the log is followed; `acme` and `beta` each have a place.
///
/// Expected behavior:
/// - the second run is refused, with the code of a raised exception, `P0001`, and the sentence that says what to tell it, and the history holds the first seven;
/// - the third runs; the callers' database role reads `acme`'s alone, and the second read is refused, with the code of a right not held, `42501`.
#[tokio::test]
async fn a_run_that_grants_the_callers_what_is_taken_untold_is_refused_and_keeps_nothing() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty.migrated_below(8).await.unwrap();
    let platforms = &TestDatabase::ROLES.told()[1..];
    let untold = pg::migrate(empty.database(), HISTORY, sqlx::migrate!(), platforms).await;
    let versions = empty.versions().await.unwrap();
    migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();
    empty
        .kept("INSERT INTO places (org, followed, taken) VALUES ('acme', 1, 2), ('beta', 3, 4)")
        .await
        .unwrap();
    let acme = bound(&empty.callers(), &"acme".parse().unwrap());
    let mut unit = acme.begin().await.unwrap();
    let taken: Vec<(String, i64)> = sqlx::query_as("SELECT org, taken FROM places")
        .fetch_all(unit.connection())
        .await
        .unwrap();
    let followed = sqlx::query("SELECT followed FROM places")
        .execute(unit.connection())
        .await
        .map(|read| read.rows_affected())
        .map_err(|error| TestDatabase::code(&Postgres::of(&error)));
    drop(unit);
    empty.remove().await.unwrap();

    assert_eq!(untold, Err(Unmigrated::Failed(Postgres::Reported {
        code: Some("P0001".to_owned()),
        words: "The flow's migrations grant the callers' database role the read of what the engine has taken, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow's `migrate` sets from its `DatabaseRoles`.".to_owned(),
    })));
    assert_eq!(versions, [1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(taken, [("acme".to_owned(), 2)]);
    assert_eq!(followed, Err("42501".to_owned()));
}
