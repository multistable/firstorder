// SPDX-License-Identifier: Apache-2.0
//! The store's policies and what it keeps of their objects, held to their clauses of the port's suite, each on a fresh database of the board's shape, with the store run as the callers' database role, one that a row rule binds, and the clause of two organisations as the migrations' too, which no row rule binds; and what only Postgres shows: of a policy's number that a writer with no lock kept first, and of an object's row.

use board_ports::suite::Stores;
use board_ports::{Busy, Failure, Store, suite};
use firstorder_board_infrastructure::testing::{DatabaseRole, Empty};
use wire::object::SettingsSpec;
use wire::policy::default_policy;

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

/// A policy's number that a writer with no lock kept first is `Busy` to the unit that holds the policy's lock, since the store's rows are sound and a new unit passes: it reads that writer's policy as the last, and keeps its own after it.
///
/// Scenario: a policy 1 is kept by hand. The tables' owner, in a transaction that takes no lock of the policy, keeps the policy 2; a unit of the store locks the policy, reads the last and keeps the next, and the owner finishes once that unit waits. Then a new unit does the same.
///
/// Expected behavior:
/// - the first unit gets the lock, reads the policy 1 as the last, and is `Busy`, since the number was taken;
/// - the new unit reads the policy 2 as the last, and keeps the policy 3.
#[tokio::test]
async fn a_policys_number_that_a_writer_with_no_lock_kept_first_is_busy() {
    let empty = Empty::create().await.unwrap();
    empty
        .kept("INSERT INTO policies (org, number, files) VALUES ('test', 1, '{}')")
        .await
        .unwrap();
    let store = empty.store();
    let files = default_policy();
    let next = async || {
        let unit = store.lock_policy(store.begin().await?).await?;
        let (unit, last) = store.policy(unit).await?;
        let last = last.map(|kept| kept.number.get().get());
        let kept = match store.keep_policy(unit, &files).await {
            Ok((unit, number)) => store.finish(unit).await.map(|()| number.get().get()),
            Err(failure) => Err(failure),
        };
        Ok::<_, Failure>((last, kept))
    };

    let mut owner = empty.database().begin().await.unwrap();
    sqlx::raw_sql("INSERT INTO policies (org, number, files) VALUES ('test', 2, '{}')")
        .execute(owner.connection())
        .await
        .unwrap();
    let (beaten, finished) = empty
        .both(next(), async {
            empty.waiting().await;
            owner.finish().await
        })
        .await;
    finished.unwrap();
    let again = next().await;
    empty.remove().await.unwrap();

    let taken = Failure::Busy(Busy::NumberTaken);
    assert_eq!(beaten, Ok((Some(1), Err(taken))));
    assert_eq!(again, Ok((Some(2), Ok(3))));
}

/// The last policy and what is kept of an object are read by one statement: a read that waits while a unit keeps both answers both as that unit left them, whichever of the two tables it waits for. Two statements would read the table that is free as it was before the unit, and the other as the unit left it.
///
/// Scenario: a policy 1 and a row of the settings at generation 1 are kept by hand. Then the tables' owner, in a transaction, locks `objects` whole, keeps the policy 2 and moves the row to generation 2, and finishes once the store's read of the two waits; and again with `policies` locked, for the policy 3 and generation 3.
///
/// Expected behavior:
/// - the first read is the policy 2 with generation 2, and the second the policy 3 with generation 3.
#[tokio::test]
async fn the_last_policy_and_an_object_are_read_by_one_statement() {
    let empty = Empty::create().await.unwrap();
    empty
        .kept(
            "INSERT INTO policies (org, number, files) VALUES ('test', 1, '{}');
            INSERT INTO objects (org, collection, id, generation)
                VALUES ('test', 'settings', 'settings', 1)",
        )
        .await
        .unwrap();
    let (store, id) = (empty.store(), SettingsSpec::id());
    let mut read = Vec::new();

    for keeping in [
        "LOCK TABLE objects IN ACCESS EXCLUSIVE MODE;
        INSERT INTO policies (org, number, files) VALUES ('test', 2, '{}');
        UPDATE objects SET generation = 2",
        "LOCK TABLE policies IN ACCESS EXCLUSIVE MODE;
        INSERT INTO policies (org, number, files) VALUES ('test', 3, '{}');
        UPDATE objects SET generation = 3",
    ] {
        let mut owner = empty.database().begin().await.unwrap();
        sqlx::raw_sql(keeping)
            .execute(owner.connection())
            .await
            .unwrap();
        let unit = store.begin().await.unwrap();
        let reading = store.policy_and_object(unit, SettingsSpec::COLLECTION, &id);
        let (kept, finished) = empty
            .both(reading, async {
                empty.waiting().await;
                owner.finish().await
            })
            .await;
        finished.unwrap();
        let kept = kept.unwrap().1.unwrap();
        read.push((
            kept.policy.number.get().get(),
            kept.object.generation.get().get(),
        ));
    }
    empty.remove().await.unwrap();

    assert_eq!(read, [(2, 2), (3, 3)]);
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
