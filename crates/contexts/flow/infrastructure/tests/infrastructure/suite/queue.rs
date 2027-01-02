// SPDX-License-Identifier: Apache-2.0
//! A pool's queue (of offers) on Postgres, held to each clause of the port's suite, on a fresh database of the flow's shape; and what only Postgres shows of it: how an offer (of an attempt) that a release before left is read after the migration that keeps what one is ordered by, what that migration grants, and a run of it untold.

use firstorder_flow_infrastructure::{HISTORY, migrate};
use flow_ports::suite::{self, Stores as _, at, queued};
use flow_ports::{Pools as _, Queue};
use jiff::Timestamp;
use pg::{Failure as Postgres, TestDatabase, Unmigrated};

use crate::claims::first;
use crate::empty::{DatabaseRole, Empty, ours};

/// What an offer (of an attempt) is ordered by is kept with it, and a pool's queue (of offers) is each that waits for it, with that and the time of the read.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role, since the clause calls the attempts' side and the pools' side, which run as two.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn what_orders_an_offer_is_kept_with_it_and_read_as_its_queue() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::what_orders_an_offer_is_kept_with_it_and_read_as_its_queue(&empty).await;
    empty.remove().await.unwrap();
}

/// The priority of an offer (of an attempt) changes while it waits, and nothing else of it does.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role, since the clause calls the attempts' side and the pools' side, which run as two.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_priority_of_an_offer_changes_while_no_pool_claimed_it() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::the_priority_of_an_offer_changes_while_no_pool_claimed_it(&empty).await;
    empty.remove().await.unwrap();
}

/// An offer (of an attempt) that a release before this one left is read, once this one's migrations ran, as of a card of which nobody said a priority and of a turn that asked when the attempt was offered; and so is one that an engine of that release leaves after them.
///
/// Scenario: an empty database runs each of the flow's migrations before the twenty-third, and the card 1's attempt is made by hand, as offered at 5 s and 9 µs and signed, as that release writes one. Every migration is then run, and the card 2's is made by the same statement, as offered at 6 s. The queue (of offers) of their pool is read at 7 s, as the callers' database role.
///
/// Expected behavior:
/// - both are in the queue, each of no priority, and as asked when it was offered.
#[tokio::test]
async fn an_offer_that_a_release_before_left_is_read_as_asked_when_it_was_offered() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty.migrated_below(23).await.unwrap();
    empty
        .kept(
            "INSERT INTO pools (org, id, slots) VALUES ('acme', 'main', '{}');
            INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, signed_by, signature)
            VALUES ('acme', '00000000-0000-0000-0000-000000000001', 1, 1, 'build', 'main', '{}', '2026-12-20 10:00:05.000009+00', 'a-key', 'a-signature')",
        )
        .await
        .unwrap();
    migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();
    empty
        .kept(
            "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, signed_by, signature)
            VALUES ('acme', '00000000-0000-0000-0000-000000000002', 1, 1, 'build', 'main', '{}', '2026-12-20 10:00:06+00', 'a-key', 'a-signature')",
        )
        .await
        .unwrap();
    let (pools, main) = (empty.pools(), "main".parse().unwrap());
    let callers = ours(&empty.callers()).fixed(Timestamp::from(at(7, 0)).as_microsecond());
    let unit = callers.begin().await.unwrap();
    let (unit, _) = pools.lock_pool(unit, &main).await.unwrap();
    let (unit, _) = pools.lock_claims(unit, &main).await.unwrap();
    let (_, queue) = pools.queue(unit, &main).await.unwrap();
    empty.remove().await.unwrap();

    let waits = Queue {
        offers: vec![
            (first(1), queued(0, at(5, 9))),
            (first(2), queued(0, at(6, 0))),
        ],
        at: at(7, 0),
    };
    assert_eq!(queue, waits);
}

/// The migration that grants the platform's database role the write of a card's priority is refused, on a database that ran those before it, where its run is not told that role's name; and it keeps nothing, so that a later run told it grants that write, and no write of when a turn asked, and the table then refuses what is no priority.
///
/// Scenario: an empty database runs the flow's migrations before the twenty-third, told both names; then every migration, told only the callers'; then the versions that ran are read; then every migration is run, told both, after which an offer is made by hand, and the platform's database role writes by hand, bound to `acme`, the priority 4, then the priority 5, then when the turn asked.
///
/// Expected behavior:
/// - the second run is refused, with the code of a raised exception, `P0001`, and the sentence that says what to tell it, and the history does not hold the twenty-third;
/// - the third runs; the priority 4 is written, the priority 5 refused with the code of a check that a row breaks, `23514`, and the time with that of a write that is not granted, `42501`.
#[tokio::test]
async fn a_run_that_grants_the_platform_the_priority_untold_is_refused_and_keeps_nothing() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty.migrated_below(23).await.unwrap();
    let callers = &TestDatabase::ROLES.told()[..1];
    let untold = pg::migrate(empty.database(), HISTORY, sqlx::migrate!(), callers).await;
    let versions = empty.versions().await.unwrap();
    migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();
    empty
        .kept(
            "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at)
            VALUES ('acme', '00000000-0000-0000-0000-000000000001', 1, 1, 'build', 'main', '{}', now())",
        )
        .await
        .unwrap();
    let mut written = Vec::new();
    for statement in [
        "UPDATE attempts SET priority = 4",
        "UPDATE attempts SET priority = 5",
        "UPDATE attempts SET asked_at = now()",
    ] {
        let mut unit = ours(empty.served()).begin().await.unwrap();
        let done = sqlx::query(statement).execute(unit.connection()).await;
        let done = done.map(|done| done.rows_affected());
        written.push(done.map_err(|error| TestDatabase::code(&Postgres::of(&error))));
    }
    empty.remove().await.unwrap();

    assert_eq!(untold, Err(Unmigrated::Failed(Postgres::Reported {
        code: Some("P0001".to_owned()),
        words: "The flow's migrations grant the platform's database role the write of the priority of a card whose offer waits, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow's `migrate` sets from its `DatabaseRoles`.".to_owned(),
    })));
    assert!(!versions.contains(&23), "{versions:?}");
    let refused = |code: &str| Err(code.to_owned());
    assert_eq!(written, [Ok(1), refused("23514"), refused("42501")]);
}
