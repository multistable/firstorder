// SPDX-License-Identifier: Apache-2.0
//! The pools' side of the store on Postgres, held to each clause of its port's suite, on a fresh database of the flow's shape, as the callers' database role, under which a pool is made and its runner's calls run; and to what only Postgres shows: the organisation's row that a pool makes, the runners' rows, the rows that the tables refuse, and those that do not read.

use flow_domain::Slots;
use flow_ports::suite::{self, Stores, at, by_token, runner};
use flow_ports::{Failure, Pools};
use pg::{Failure as Postgres, TestDatabase};

use crate::empty::{DatabaseRole, Empty, texts};

/// A pool is kept once by its id, as its maker said it, and a later one of the id changes nothing; a unit dropped keeps none.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_pool_is_kept_once_by_its_id_as_the_callers_database_role() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_pool_is_kept_once_by_its_id(&empty).await;
    empty.remove().await.unwrap();
}

/// The runner (of a pool) kept last is its pool's active one, whichever was before it, and no other pool's.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_runner_kept_last_is_its_pools_active_one_as_the_callers_database_role() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::the_runner_kept_last_is_its_pools_active_one(&empty).await;
    empty.remove().await.unwrap();
}

/// A pool kept with no active runner (of a pool) has none until one is kept, and no other pool's changes.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_pool_kept_with_none_active_has_none_until_one_is_kept_as_the_callers_database_role() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_pool_kept_with_none_active_has_none_until_one_is_kept(&empty).await;
    empty.remove().await.unwrap();
}

/// How a pool proves itself is read by its id, in its own organisation alone, with the store's time, and in no unit of the caller's.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the callers' database role; and on another, as the migrations', which no row rule binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists, under both.
#[tokio::test]
async fn a_pools_proof_is_read_by_itself_with_the_time_under_each_database_role() {
    for role in [DatabaseRole::Callers, DatabaseRole::Migrations] {
        let empty = Empty::create_as(role).await.unwrap();
        suite::a_pools_proof_is_read_by_itself_with_the_time(&empty).await;
        empty.remove().await.unwrap();
    }
}

/// A pause is kept whole, who, why where they said it, since when and by which line, until it is resumed; and a unit dropped changes none.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_pause_is_kept_whole_until_it_is_resumed_as_the_callers_database_role() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_pause_is_kept_whole_until_it_is_resumed(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit that locks a pool, or the organisation's row, that another holds waits until the other ends, then reads what it kept; and of two units that make a pool of one id at once, the second makes none.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_second_unit_waits_for_the_pools_locks_as_the_callers_database_role() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_second_unit_waits_for_the_pools_locks(&empty).await;
    empty.remove().await.unwrap();
}

/// A call of the pools' side out of the unit's order is `Misused`, and the order that the port states is not.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_call_of_the_pools_out_of_order_is_misused_as_the_callers_database_role() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_call_of_the_pools_out_of_order_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// One id names a pool in each of two organisations, each with its own slots and active runner (of a pool), and each organisation's pause is its own.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn one_pools_id_is_kept_in_each_of_two_organisations_apart_as_the_callers_database_role() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::one_pools_id_is_kept_in_each_of_two_organisations_apart(&empty).await;
    empty.remove().await.unwrap();
}

/// One id names a pool in each of two organisations, by the store's own statements, as the migrations' database role runs them, which no row rule binds, so that the store's own filters are what keeps the organisations apart.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn one_pools_id_is_kept_in_each_of_two_organisations_apart_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::one_pools_id_is_kept_in_each_of_two_organisations_apart(&empty).await;
    empty.remove().await.unwrap();
}

/// An organisation has a pool once one is kept in it, and another organisation's is none of its, as the callers' database role reads it, and by the store's own statement, as the migrations' does, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the callers' database role, and on another as the migrations'.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists, on both.
#[tokio::test]
async fn an_organisation_has_a_pool_once_one_is_kept_in_it_as_either_database_role() {
    for role in [DatabaseRole::Callers, DatabaseRole::Migrations] {
        let empty = Empty::create_as(role).await.unwrap();
        suite::an_organisation_has_a_pool_once_one_is_kept_in_it(&empty).await;
        empty.remove().await.unwrap();
    }
}

/// A unit bound to another organisation than the store's, or to none, is misused by each call of the pools' side, and keeps nothing.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_unit_that_is_not_the_pools_organisations_is_misused_as_the_callers_database_role() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_unit_that_is_not_the_pools_organisations_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit bound to another organisation than the store's, or to none, is misused by each call of the pools' side, as the migrations' database role runs them, which no row rule binds, so that the store's own refusals are what keeps the organisations apart.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_unit_that_is_not_the_pools_organisations_is_misused_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_unit_that_is_not_the_pools_organisations_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// A pool kept makes the organisation's row where there is none, in its own unit, so that whoever locks the row once a pool is kept finds it.
///
/// Scenario: as the callers' database role, a unit of `acme` keeps the pool `main`, and another the pool `spare`; the rows of the organisations are read before the first, and after each.
///
/// Expected behavior:
/// - there is none at first, then `acme`'s, and `acme`'s alone after the second.
#[tokio::test]
async fn a_pool_kept_makes_the_organisations_row_once() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    let rows = "SELECT org FROM organisation_flow";
    let mut read = vec![texts(&empty, rows).await];
    for id in ["main", "spare"] {
        let unit = empty.begin(at(0, 0)).await;
        let unit = empty.pools().keep_pool(unit, &by_token(id, 1)).await;
        empty.finish(unit.unwrap().unwrap()).await;
        read.push(texts(&empty, rows).await);
    }
    empty.remove().await.unwrap();

    assert_eq!(read, [vec![], vec!["acme"], vec!["acme"]]);
}

/// Each runner (of a pool) that registered is kept once, with the release and the build that it last said and when it was last heard, one that is active no longer among them, whether another took its place or the pool was kept with none.
///
/// Scenario: as the callers' database role, the pool `main` is kept; the runner `one`, of the build `a`, is kept as its active one at 1 s, `two`, of `a`, at 2 s, and `one`, of `b`, at 3 s and 5 µs; then the pool is kept with none active, at 4 s. The runners' rows are read by hand.
///
/// Expected behavior:
/// - `one` is there once, with `b` and the last time, and `two` with `a` and its own, each of the release `1.2.3`.
#[tokio::test]
async fn a_runner_is_kept_once_with_what_it_last_said() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    let pools = empty.pools();
    let pool = by_token("main", 1);
    let unit = empty.begin(at(0, 0)).await;
    let unit = pools.keep_pool(unit, &pool).await.unwrap();
    empty.finish(unit.unwrap()).await;
    for (id, build, time) in [
        ("one", "a", at(1, 0)),
        ("two", "a", at(2, 0)),
        ("one", "b", at(3, 5)),
    ] {
        let unit = empty.begin(time).await;
        let (unit, _) = pools.lock_pool(unit, &pool.id).await.unwrap();
        let runner = runner(id, build);
        let unit = pools.keep_active(unit, &pool.id, &runner, time).await;
        empty.finish(unit.unwrap()).await;
    }
    let unit = empty.begin(at(4, 0)).await;
    let (unit, _) = pools.lock_pool(unit, &pool.id).await.unwrap();
    let unit = pools.keep_none_active(unit, &pool.id).await;
    empty.finish(unit.unwrap()).await;
    let read = texts(
        &empty,
        "SELECT concat_ws(' ', org, pool, runner, version, build,
            to_char(heard_at AT TIME ZONE 'UTC', 'HH24:MI:SS.US'))
        FROM runners ORDER BY runner",
    )
    .await;
    empty.remove().await.unwrap();

    assert_eq!(
        read,
        [
            "acme main one 1.2.3 b 10:00:03.000005",
            "acme main two 1.2.3 a 10:00:02.000000",
        ]
    );
}

/// The tables refuse a pause that lacks who, since when or by which line, and a reason with no pause; and a pool that names an issuer or a subject without the other, whoever writes them.
///
/// Scenario: as the callers' database role, bound to `acme`, a row of the organisation's is made by hand with who paused it, since when and by which line missing in turn, and then with a reason alone, and a pool with an issuer alone, then with a subject alone.
///
/// Expected behavior:
/// - each of the six is refused with the code of a check that a row breaks, `23514`.
#[tokio::test]
async fn a_part_of_a_pause_or_of_a_proof_is_refused() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    let mut refused = Vec::new();
    for statement in [
        "INSERT INTO organisation_flow (org, paused_by, paused_line) VALUES ('acme', gen_random_uuid(), 1)",
        "INSERT INTO organisation_flow (org, paused_since, paused_line) VALUES ('acme', now(), 1)",
        "INSERT INTO organisation_flow (org, paused_since, paused_by) VALUES ('acme', now(), gen_random_uuid())",
        "INSERT INTO organisation_flow (org, paused_why) VALUES ('acme', 'why')",
        "INSERT INTO pools (org, id, slots, issuer) VALUES ('acme', 'main', '{}', 'issuer')",
        "INSERT INTO pools (org, id, slots, subject) VALUES ('acme', 'main', '{}', 'subject')",
    ] {
        let mut writing = empty.begin(at(0, 0)).await;
        let written = sqlx::query(statement).execute(writing.connection()).await;
        let error = written.err();
        refused.push(error.map(|error| TestDatabase::code(&Postgres::of(&error))));
    }
    empty.remove().await.unwrap();

    assert_eq!(refused, vec![Some("23514".to_owned()); 6]);
}

/// A pool's row reads a kind of session that it does not name as having no slot, and passes over one that this program does not know; and a count that is none, or a runner (of a pool) with no name, is `Corrupt`.
///
/// Scenario: as the callers' database role, bound to `acme`, four pools are kept by hand: `newer`, whose slots name an investigation and a kind `review` alone; `below`, with −1 slots of a build; `past`, with 65536; and `nameless`, whose active runner's id is empty. Each is locked and read.
///
/// Expected behavior:
/// - `newer` has 3 slots of an investigation, and none of a build;
/// - `below` and `past` are each `Corrupt`, saying the count, and `nameless` is `Corrupt`, saying that a runner's id is never empty.
#[tokio::test]
async fn a_pools_row_that_does_not_read_is_corrupt() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    empty
        .kept_in(
            "acme",
            r#"INSERT INTO pools (org, id, slots, active) VALUES
                ('acme', 'newer', '{"investigate": 3, "review": 9}', NULL),
                ('acme', 'below', '{"build": -1}', NULL),
                ('acme', 'past', '{"build": 65536}', NULL),
                ('acme', 'nameless', '{}', '')"#,
        )
        .await
        .unwrap();
    let mut read = Vec::new();
    for id in ["newer", "below", "past", "nameless"] {
        let unit = empty.begin(at(0, 0)).await;
        let locked = empty.pools().lock_pool(unit, &id.parse().unwrap()).await;
        read.push(locked.map(|(_, kept)| kept.unwrap().pool.slots));
    }
    empty.remove().await.unwrap();

    let corrupt = |sentence: &str| Err(Failure::Corrupt(sentence.to_owned()));
    assert_eq!(
        read,
        [
            Ok(Slots {
                build: 0,
                investigate: 3
            }),
            corrupt("The pool `below` keeps -1 slots of a kind, which is no count of slots."),
            corrupt("The pool `past` keeps 65536 slots of a kind, which is no count of slots."),
            corrupt("A runner's id is never empty."),
        ]
    );
}
