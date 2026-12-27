// SPDX-License-Identifier: Apache-2.0
//! The store's policies and what it keeps of their objects, held to their clauses of the port's suite, each on a fresh database of the board's shape, with the store run as the callers' database role, one that a row rule binds, and the clause of two organisations as the migrations' too, which no row rule binds; and what only Postgres shows of an object's row.

use board_ports::{Failure, Store, suite};
use firstorder_board_infrastructure::testing::{DatabaseRole, Empty};
use wire::object::SettingsSpec;

use crate::rule::refusal;

/// Policies are numbered from 1 with no gap, `policy` gives the last, and a board is kept once.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn policies_are_numbered_from_one_and_a_board_is_kept_once() {
    let empty = Empty::create().await.unwrap();
    suite::policies_are_numbered_from_one_and_a_board_is_kept_once(&empty).await;
    empty.remove().await.unwrap();
}

/// A second unit that locks the policy while a first holds its lock waits until the first ends, then reads the policy that the first kept, and keeps its own after it.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_second_unit_that_locks_the_policy_waits_and_keeps_its_own_after_the_firsts() {
    let empty = Empty::create().await.unwrap();
    suite::a_second_unit_that_locks_the_policy_waits_and_keeps_its_own_after_the_firsts(&empty)
        .await;
    empty.remove().await.unwrap();
}

/// What the store keeps of an object is read with the last policy, as the last unit that finished kept it.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_object_is_read_as_the_last_unit_kept_it_with_the_last_policy() {
    let empty = Empty::create().await.unwrap();
    suite::an_object_is_read_as_the_last_unit_kept_it_with_the_last_policy(&empty).await;
    empty.remove().await.unwrap();
}

/// The last policy and what is kept of an object are read at one moment.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_policy_and_an_object_are_read_at_one_moment() {
    let empty = Empty::create().await.unwrap();
    suite::a_policy_and_an_object_are_read_at_one_moment(&empty).await;
    empty.remove().await.unwrap();
}

/// Each organisation keeps its policy, and what is kept of its objects, under a lock of its own.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the callers' database role, one that a row rule binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_organisations_policy_and_objects_wait_for_its_own_lock_alone() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::an_organisations_policy_and_objects_wait_for_its_own_lock_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// Each organisation keeps its policy and its objects under a lock of its own, by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_organisations_policy_and_objects_wait_for_its_own_lock_alone_as_the_migrations_database_role()
 {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::an_organisations_policy_and_objects_wait_for_its_own_lock_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// An object's row whose manager does not read is `Corrupt`, never an object that nobody manages; and the table refuses a generation that no object has.
///
/// Scenario: a policy and a row of the settings, whose manager is the text `{}`, are kept by hand, and the two are read; then the row's generation is moved by hand to 0, and to 2^53.
///
/// Expected behavior:
/// - the read is `Corrupt`, saying that what is kept of the object `settings` of `settings` does not read;
/// - each move is refused with the code of a check that does not hold, `23514`.
#[tokio::test]
async fn an_objects_row_that_does_not_read_is_corrupt_and_its_generation_is_bounded() {
    let empty = Empty::create().await.unwrap();
    empty
        .kept(
            "INSERT INTO policies (org, number, files) VALUES ('test', 1, '{}');
            INSERT INTO objects (org, collection, id, generation, manager)
                VALUES ('test', 'settings', 'settings', 1, '{}')",
        )
        .await
        .unwrap();
    let store = empty.store();

    let unit = store.begin().await.unwrap();
    let read = store
        .policy_and_object(unit, SettingsSpec::COLLECTION, &SettingsSpec::id())
        .await
        .err();
    let mut refused = Vec::new();
    for statement in [
        "UPDATE objects SET generation = 0",
        "UPDATE objects SET generation = 9007199254740992",
    ] {
        refused.push(refusal(empty.bound(), statement.to_owned()).await);
    }
    empty.remove().await.unwrap();

    assert_eq!(
        read,
        Some(Failure::Corrupt(
            "What is kept of the object `settings` of `settings` does not read.".to_owned()
        ))
    );
    assert_eq!(refused, vec![Some("23514".to_owned()); 2]);
}
