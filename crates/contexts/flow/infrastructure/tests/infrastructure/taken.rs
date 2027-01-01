// SPDX-License-Identifier: Apache-2.0
//! What the engine has taken, and where its next offer goes, as the store on Postgres keeps each: how far it took each organisation's arrivals, how often it failed to take one, the attempt that it removes once it is gone, and the pool that an offer goes to, held to each clause of the port's suite; and the migrations that keep the first two and grant what each database role reads and writes of them, and of a claim that lapsed.

use firstorder_flow_infrastructure::{HISTORY, migrate};
use flow_ports::suite;
use pg::{Failure as Postgres, TestDatabase, Unmigrated};

use crate::empty::{DatabaseRole, Empty, bound, ours};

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

/// The failures of one arrival are counted one after another, and another arrival's begin at one again.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the platform's database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_failures_of_one_arrival_are_counted_until_another_fails() {
    let empty = Empty::create().await.unwrap();
    suite::the_failures_of_one_arrival_are_counted_until_another_fails(&empty).await;
    empty.remove().await.unwrap();
}

/// The failures of one arrival are counted in its own organisation alone, by the store's own statement, as the migrations' database role runs it, which no row rule binds, so that the store's own filters are what keeps the organisations apart.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_failures_of_one_arrival_are_counted_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::the_failures_of_one_arrival_are_counted_until_another_fails(&empty).await;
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

/// An offer goes to the organisation's first pool made, and to none while the organisation is paused or has no pool.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the platform's database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_offer_goes_to_the_first_pool_made_unless_the_organisation_is_paused() {
    let empty = Empty::create().await.unwrap();
    suite::an_offer_goes_to_the_first_pool_made_unless_the_organisation_is_paused(&empty).await;
    empty.remove().await.unwrap();
}

/// An offer goes to the organisation's first pool made, and to none while the organisation is paused or has no pool, by the store's own statement, as the migrations' database role runs it, which no row rule binds, so that the store's own filters are what keeps the organisations apart.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_offer_goes_to_the_first_pool_made_unless_paused_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::an_offer_goes_to_the_first_pool_made_unless_the_organisation_is_paused(&empty).await;
    empty.remove().await.unwrap();
}

/// The migration that grants the platform's database role the read of where an offer goes is refused, on a database that ran those before it, where its run is not told that role's name; and it keeps nothing, so that a later run told it grants that read, and no other of a pool or of a pause.
///
/// Scenario: an empty database runs the flow's migrations before the ninth, told both names; then every migration, told only the callers'; then the versions that ran are read; then every migration is run, told both, after which the platform's database role reads by hand, bound to `acme`, what a pool proves itself by, and why the organisation is paused.
///
/// Expected behavior:
/// - the second run is refused, with the code of a raised exception, `P0001`, and the sentence that says what to tell it, and the history holds the first eight;
/// - the third runs; each read is refused, with the code of a right not held, `42501`.
#[tokio::test]
async fn a_run_that_grants_the_platform_where_an_offer_goes_untold_is_refused_and_keeps_nothing() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty.migrated_below(9).await.unwrap();
    let callers = &TestDatabase::ROLES.told()[..1];
    let untold = pg::migrate(empty.database(), HISTORY, sqlx::migrate!(), callers).await;
    let versions = empty.versions().await.unwrap();
    migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();
    let mut refused = Vec::new();
    for read in [
        "SELECT issuer FROM pools",
        "SELECT paused_why FROM organisation_flow",
    ] {
        let mut unit = ours(empty.served()).begin().await.unwrap();
        let read = sqlx::query(read).execute(unit.connection()).await;
        refused.push(read.map_err(|error| TestDatabase::code(&Postgres::of(&error))));
    }
    empty.remove().await.unwrap();

    assert_eq!(untold, Err(Unmigrated::Failed(Postgres::Reported {
        code: Some("P0001".to_owned()),
        words: "The flow's migrations grant the platform's database role the read of where an offer goes, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow's `migrate` sets from its `DatabaseRoles`.".to_owned(),
    })));
    assert_eq!(versions, [1, 2, 3, 4, 5, 6, 7, 8]);
    let codes: Vec<_> = refused.into_iter().map(Result::err).collect();
    assert_eq!(codes, vec![Some("42501".to_owned()); 2]);
}

/// The migration that grants the platform's database role the read of a pool's slots is refused, on a database that ran those before it, where its run is not told that role's name; and it keeps nothing, so that a later run told it grants that read, and no change of them.
///
/// Scenario: an empty database runs the flow's migrations before the twentieth, told both names; then every migration, told only the callers'; then the versions that ran are read; then every migration is run, told both, after which the platform's database role reads by hand, bound to `acme`, the slots of its pools, of which it has none, and changes them.
///
/// Expected behavior:
/// - the second run is refused, with the code of a raised exception, `P0001`, and the sentence that says what to tell it, and the history holds those before the twentieth;
/// - the third runs; the read is let through, and the change is refused, with the code of a right not held, `42501`.
#[tokio::test]
async fn a_run_that_grants_the_platform_a_pools_slots_untold_is_refused_and_keeps_nothing() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty.migrated_below(20).await.unwrap();
    let before = empty.versions().await.unwrap();
    let callers = &TestDatabase::ROLES.told()[..1];
    let untold = pg::migrate(empty.database(), HISTORY, sqlx::migrate!(), callers).await;
    let versions = empty.versions().await.unwrap();
    migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();
    let mut answered = Vec::new();
    for asked in ["SELECT slots FROM pools", "UPDATE pools SET slots = '{}'"] {
        let mut unit = ours(empty.served()).begin().await.unwrap();
        let asked = sqlx::query(asked).execute(unit.connection()).await;
        answered.push(match asked {
            Ok(done) => Ok(done.rows_affected()),
            Err(error) => Err(TestDatabase::code(&Postgres::of(&error))),
        });
    }
    empty.remove().await.unwrap();

    assert_eq!(untold, Err(Unmigrated::Failed(Postgres::Reported {
        code: Some("P0001".to_owned()),
        words: "The flow's migrations grant the platform's database role the read of how many slots a pool has, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow's `migrate` sets from its `DatabaseRoles`.".to_owned(),
    })));
    assert_eq!(versions, before);
    assert_eq!(answered, [Ok(0), Err("42501".to_owned())]);
}

/// The migration that grants the platform's database role the write of when a claim lapsed is refused, on a database that ran those before it, where its run is not told that role's name; and it keeps nothing, so that a later run told it keeps an arrival's failures too, which the callers' database role does not read.
///
/// Scenario: an empty database runs the flow's migrations before the tenth, told both names; then every migration, told only the callers'; then the versions that ran are read; then every migration is run, told both, after which the callers' database role reads by hand, bound to `acme`, how often an arrival failed.
///
/// Expected behavior:
/// - the second run is refused, with the code of a raised exception, `P0001`, and the sentence that says what to tell it, and the history holds the first nine;
/// - the third runs, and the read is refused, with the code of a right not held, `42501`.
#[tokio::test]
async fn a_run_that_grants_the_platform_the_write_of_a_lapse_untold_is_refused_and_keeps_nothing() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty.migrated_below(10).await.unwrap();
    let callers = &TestDatabase::ROLES.told()[..1];
    let untold = pg::migrate(empty.database(), HISTORY, sqlx::migrate!(), callers).await;
    let versions = empty.versions().await.unwrap();
    migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();
    let mut unit = ours(&empty.callers()).begin().await.unwrap();
    let read = sqlx::query("SELECT failures FROM places");
    let read = read.execute(unit.connection()).await;
    drop(unit);
    empty.remove().await.unwrap();

    assert_eq!(untold, Err(Unmigrated::Failed(Postgres::Reported {
        code: Some("P0001".to_owned()),
        words: "The flow's migrations grant the platform's database role the write of when a claim lapsed, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow's `migrate` sets from its `DatabaseRoles`.".to_owned(),
    })));
    assert_eq!(versions, [1, 2, 3, 4, 5, 6, 7, 8, 9]);
    let code = read.map_err(|error| TestDatabase::code(&Postgres::of(&error)));
    assert_eq!(code.err(), Some("42501".to_owned()));
}
