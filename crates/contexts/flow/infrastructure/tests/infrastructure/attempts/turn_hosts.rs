// SPDX-License-Identifier: Apache-2.0
//! The turn hosts' side of the store on Postgres, held to each clause of its port's suite, on a fresh database of the flow's shape, as the callers' database role, as which a turn host's request is judged; and to what only Postgres shows: the rows that do not read.

use std::num::NonZeroU32;

use flow_ports::suite::{self, ORGANISATION, Stores, card};
use flow_ports::{Failure, TurnHosts};
use wire::flow::{AttemptNumber, AttemptRef, TurnNumber};

use crate::empty::{DatabaseRole, Empty};

/// An attempt that a unit shares is read as it stands, by its number, and one that is gone, or whose turn has another now, reads as none.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the turn hosts' side run as the callers' database role, and what it reads kept as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_attempt_that_a_unit_shares_is_read_as_it_stands() {
    let empty = Empty::create().await.unwrap();
    suite::an_attempt_that_a_unit_shares_is_read_as_it_stands(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit that shares an attempt reads the work order that it was offered with, whole, and that of no other attempt of its card.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the turn hosts' side run as the callers' database role, and what it reads kept as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_attempts_work_order_is_read_as_it_was_offered() {
    let empty = Empty::create().await.unwrap();
    suite::an_attempts_work_order_is_read_as_it_was_offered(&empty).await;
    empty.remove().await.unwrap();
}

/// Units that share one attempt wait for no other that shares it, and for one that changes it, which waits for them.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the turn hosts' side run as the callers' database role, and what it reads kept as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn units_that_share_an_attempt_wait_for_a_change_of_it_alone() {
    let empty = Empty::create().await.unwrap();
    suite::units_that_share_an_attempt_wait_for_a_change_of_it_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit shares an attempt of its own organisation alone, where another has one of the same card's id, turn and number; and a unit that is not bound to the store's organisation is misused.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the turn hosts' side run as the callers' database role, and what it reads kept as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_unit_shares_an_attempt_of_its_own_organisation_alone() {
    let empty = Empty::create().await.unwrap();
    suite::a_unit_shares_an_attempt_of_its_own_organisation_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit shares an attempt of its own organisation alone by the store's own statements, as the migrations' database role runs them, which no row rule binds, so that the store's own filters and refusals are what keeps the organisations apart.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with every side of the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_unit_shares_an_attempt_of_its_own_organisation_alone_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_unit_shares_an_attempt_of_its_own_organisation_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// A call of the turn hosts' side out of the unit's order, or for an attempt that the unit does not share, is `Misused`, and the order that the port states is not.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the turn hosts' side run as the callers' database role, and what it reads kept as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_call_of_the_turn_hosts_out_of_order_is_misused() {
    let empty = Empty::create().await.unwrap();
    suite::a_call_of_the_turn_hosts_out_of_order_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// A shared attempt whose row holds a time past what a time holds is `Corrupt`, and so is a work order that is no object.
///
/// Scenario: as the migrations' database role, two claimed attempts of the card 1 are made by hand: that of the turn 1 stopped in the year 20000, and that of the turn 2 with a list for its work order. A unit of its own shares each, and reads the order of the second.
///
/// Expected behavior:
/// - the first is `Corrupt` as it is shared, saying the time;
/// - the second is shared, and its order is `Corrupt`, saying the card.
#[tokio::test]
async fn a_shared_attempt_or_a_work_order_that_does_not_read_is_corrupt() {
    let empty = Empty::create().await.unwrap();
    empty
        .kept(
            "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, runner, heard_at, stopped_at)
            VALUES
                ('acme', '00000000-0000-0000-0000-000000000001', 1, 1, 'build', 'main', '{}', now(), 'one', now(), '20000-01-01 00:00:00+00'),
                ('acme', '00000000-0000-0000-0000-000000000001', 2, 1, 'build', 'main', '[]', now(), 'one', now(), NULL)",
        )
        .await
        .unwrap();
    let acme = ORGANISATION.parse().unwrap();
    let hosts = empty.hosts_of(&acme);
    let [first, second] = [1, 2].map(|turn| AttemptRef {
        card: card(1),
        turn: TurnNumber::new(NonZeroU32::new(turn).unwrap()),
        attempt: AttemptNumber::FIRST,
    });

    let unit = empty.begin_for_a_host(&acme).await;
    let unread = hosts.share_attempt(unit, first).await.err();
    let unit = empty.begin_for_a_host(&acme).await;
    let (unit, _) = hosts.share_attempt(unit, second).await.unwrap();
    let unordered = hosts.work_order(unit, second).await.err();
    empty.remove().await.unwrap();

    let corrupt = |sentence: &str| Some(Failure::Corrupt(sentence.to_owned()));
    assert_eq!(
        [unread, unordered],
        [
            corrupt(
                "A time that the store keeps, 568971820800000000 µs since 1970, is past what a time holds."
            ),
            corrupt(
                "An attempt of the card `00000000-0000-0000-0000-000000000001` keeps a work order that is no object."
            ),
        ]
    );
}
