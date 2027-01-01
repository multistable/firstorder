// SPDX-License-Identifier: Apache-2.0
//! Since when the oldest work of the cell is due, a card's and an effect's (an act owed outside), as each renewal of the engine's lease writes it beside the lease and the front reads it, as the callers' database role: over every organisation, by what the engine itself reads as due, only once the renewal is kept, and by the engine whose lease it is; and the migration that keeps the two times and grants that read.

use std::future::Future;
use std::num::NonZeroU16;

use firstorder_flow_infrastructure::{Fleet, HISTORY, PostgresFleet, PostgresPools, migrate};
use flow_domain::LeaseNumber;
use flow_ports::suite::{ORGANISATION, Stores, at, by_token, card};
use flow_ports::{Cell, Effects, Failure, Pools, Store};
use jiff::Timestamp;
use pg::{Failure as Postgres, TestDatabase, Unmigrated};
use wire::Time;
use wire::access::OrganisationId;

use crate::empty::{Empty, bound};

/// A thing that the engine may have kept: what it is, the statement that keeps it by hand, and since when it is due by 10 s past 20 December 2026, 10:00:00 UTC, in seconds since 1970, or none where it is not.
type Case = (&'static str, &'static str, Option<i64>);

/// A card of `acme` in each way that the engine leaves one; the last five waited for a pool.
const CARDS: [Case; 10] = [
    (
        "due at that very time",
        "INSERT INTO runs (org, card, due_at) VALUES ('acme', '00000000-0000-0000-0000-000000000001', '2026-12-20 10:00:10+00')",
        Some(1_797_760_810),
    ),
    (
        "put off until a microsecond after it",
        "INSERT INTO runs (org, card, due_at) VALUES ('acme', '00000000-0000-0000-0000-000000000001', '2026-12-20 10:00:10.000001+00')",
        None,
    ),
    (
        "failing, and to be tried again later",
        "INSERT INTO runs (org, card, due_at, failing_since) VALUES ('acme', '00000000-0000-0000-0000-000000000001', '2026-12-20 10:01:00+00', '2026-12-20 10:00:00+00')",
        None,
    ),
    (
        "left alone, so due at no time",
        "INSERT INTO runs (org, card, due_at) VALUES ('acme', '00000000-0000-0000-0000-000000000001', NULL)",
        None,
    ),
    (
        "kept back at 3 s by the pause of its organisation, so due at no time",
        "INSERT INTO organisation_flow (org, paused_since, paused_by, paused_why, paused_line) VALUES ('acme', '2026-12-20 10:00:00+00', '00000000-0000-0000-0000-0000000000a0', 'Not today.', 7);
        INSERT INTO runs (org, card, due_at, held_back_at) VALUES ('acme', '00000000-0000-0000-0000-000000000001', NULL, '2026-12-20 10:00:03+00')",
        None,
    ),
    (
        "waiting for a pool from 3 s, where there is none",
        "INSERT INTO runs (org, card, due_at, no_pool_at) VALUES ('acme', '00000000-0000-0000-0000-000000000001', NULL, '2026-12-20 10:00:03+00')",
        None,
    ),
    (
        "waiting for a pool from 3 s, and put off, where the first was made at 7 s",
        "INSERT INTO pooled (org, made_at) VALUES ('acme', '2026-12-20 10:00:07+00');
        INSERT INTO runs (org, card, due_at, no_pool_at) VALUES ('acme', '00000000-0000-0000-0000-000000000001', '2026-12-20 10:01:00+00', '2026-12-20 10:00:03+00')",
        Some(1_797_760_807),
    ),
    (
        "found to have no pool at 9 s, as the first, made at 7 s, was not kept yet",
        "INSERT INTO pooled (org, made_at) VALUES ('acme', '2026-12-20 10:00:07+00');
        INSERT INTO runs (org, card, due_at, no_pool_at) VALUES ('acme', '00000000-0000-0000-0000-000000000001', NULL, '2026-12-20 10:00:09+00')",
        Some(1_797_760_809),
    ),
    (
        "waiting for a pool from 3 s, and due from 5 s, where the first was made at 7 s",
        "INSERT INTO pooled (org, made_at) VALUES ('acme', '2026-12-20 10:00:07+00');
        INSERT INTO runs (org, card, due_at, no_pool_at) VALUES ('acme', '00000000-0000-0000-0000-000000000001', '2026-12-20 10:00:05+00', '2026-12-20 10:00:03+00')",
        Some(1_797_760_805),
    ),
    (
        "waiting for a pool from 3 s, and due from 8 s, where the first was made at 7 s",
        "INSERT INTO pooled (org, made_at) VALUES ('acme', '2026-12-20 10:00:07+00');
        INSERT INTO runs (org, card, due_at, no_pool_at) VALUES ('acme', '00000000-0000-0000-0000-000000000001', '2026-12-20 10:00:08+00', '2026-12-20 10:00:03+00')",
        Some(1_797_760_807),
    ),
];

/// An effect of `acme`'s in each way that its row can stand, each a card's but the second. The engine leaves none whose try ends after the effect is due, since a try leaves its effect due again some time after the try's own end: the two that stand so show that the later of the two times counts.
const EFFECTS: [Case; 7] = [
    (
        "due at that very time",
        "INSERT INTO effects (org, card, kind, due_at) VALUES ('acme', '00000000-0000-0000-0000-000000000001', 1, '2026-12-20 10:00:10+00')",
        Some(1_797_760_810),
    ),
    (
        A_CONSENTS,
        "INSERT INTO effects (org, consent, kind, due_at) VALUES ('acme', '00000000-0000-0000-0000-000000000001', 2, '2026-12-20 10:00:10+00')",
        Some(1_797_760_810),
    ),
    (
        "put off until a microsecond after it",
        "INSERT INTO effects (org, card, kind, due_at) VALUES ('acme', '00000000-0000-0000-0000-000000000001', 1, '2026-12-20 10:00:10.000001+00')",
        None,
    ),
    (
        "due at 0 s, with a try that ends a microsecond after 10 s, as the engine leaves none",
        "INSERT INTO effects (org, card, kind, tries, due_at, try_ends_at) VALUES ('acme', '00000000-0000-0000-0000-000000000001', 1, 1, '2026-12-20 10:00:00+00', '2026-12-20 10:00:10.000001+00')",
        None,
    ),
    (
        "due at 0 s, with a try that ended at 5 s, as the engine leaves none",
        "INSERT INTO effects (org, card, kind, tries, due_at, try_ends_at) VALUES ('acme', '00000000-0000-0000-0000-000000000001', 1, 1, '2026-12-20 10:00:00+00', '2026-12-20 10:00:05+00')",
        Some(1_797_760_805),
    ),
    (
        "due again at 15 s, with a try that ended at 5 s and that nothing settled, as the engine leaves one",
        "INSERT INTO effects (org, card, kind, tries, due_at, try_ends_at) VALUES ('acme', '00000000-0000-0000-0000-000000000001', 1, 1, '2026-12-20 10:00:15+00', '2026-12-20 10:00:05+00')",
        None,
    ),
    (
        "of a kind that a newer program gave",
        "INSERT INTO effects (org, card, kind, due_at) VALUES ('acme', '00000000-0000-0000-0000-000000000001', 9, '2026-12-20 10:00:00+00')",
        None,
    ),
];

/// The effect that a consent owes, among [`EFFECTS`], which alone does not wait while the forge rests.
const A_CONSENTS: &str = "owed by a consent, and due at that very time";

/// Claims the lease by the cell's side at 0 s, and returns the lease's number.
async fn claimed(empty: &Empty) -> LeaseNumber {
    empty.cell(at(0, 0)).claim().await.unwrap().unwrap().number
}

/// Returns since when the card and the effect that have been due longest are due, as `fleet` reads them.
async fn oldest(fleet: &PostgresFleet) -> (Option<i64>, Option<i64>) {
    let fleet = fleet.read().await.unwrap();
    (fleet.oldest_due_card, fleet.oldest_due_effect)
}

/// Renews the lease numbered `number` at 10 s, after 1 failed beat, while a transaction of the test's own holds the table of the cards' due times, so that the renewal's read of them waits; runs `meanwhile` once it waits, lets the table go, and returns what the renewal answered and what `meanwhile` did.
async fn as_it_reads<T>(
    empty: &Empty,
    number: LeaseNumber,
    meanwhile: impl Future<Output = T>,
) -> (Result<Option<Time>, Failure>, T) {
    let mut holding = empty.database().begin().await.unwrap();
    sqlx::query("LOCK TABLE runs IN ACCESS EXCLUSIVE MODE")
        .execute(holding.connection())
        .await
        .unwrap();
    let cell = empty.cell(at(10, 0));
    tokio::join!(cell.renew(number, 1), async {
        empty.waiting().await;
        let answered = meanwhile.await;
        holding.finish().await.unwrap();
        answered
    })
}

/// The callers' database role reads since when the card and the effect that have been due longest are due, of every organisation's, in whole seconds, as the last renewal of the engine's lease found them, and none where nothing is due.
///
/// Scenario: on an empty database of the flow's shape, the cell's side claims a lease at 0 s past 20 December 2026, 10:00:00 UTC. By hand, a card of `acme` is due from 3 s, and in `beta` one from 2.999999 s and one from 60 s; a card of `acme` owes an effect due from 7 s, and one of `beta` an effect due from 4 s, of which a try ended at 6 s. As the callers' database role, the two times are read before any renewal; after a renewal at 10 s; and after one at 20 s, before which every row is removed.
///
/// Expected behavior:
/// - before a renewal, neither has a time;
/// - after the first, the card's is that of `beta`'s, 1797760802 s since 1970, with what is finer than a second dropped, and the effect's that of `beta`'s, 1797760806, when its try ended, the later of the two times;
/// - after the second, neither has one.
#[tokio::test]
async fn the_callers_read_since_when_the_oldest_work_of_every_organisation_is_due() {
    let empty = Empty::create().await.unwrap();
    let number = claimed(&empty).await;
    empty
        .kept(
            "INSERT INTO runs (org, card, due_at) VALUES
            ('acme', '00000000-0000-0000-0000-000000000001', '2026-12-20 10:00:03+00'),
            ('beta', '00000000-0000-0000-0000-000000000001', '2026-12-20 10:00:02.999999+00'),
            ('beta', '00000000-0000-0000-0000-000000000002', '2026-12-20 10:01:00+00');
            INSERT INTO effects (org, card, kind, tries, due_at, try_ends_at) VALUES
            ('acme', '00000000-0000-0000-0000-000000000001', 1, 0, '2026-12-20 10:00:07+00', NULL),
            ('beta', '00000000-0000-0000-0000-000000000001', 1, 1, '2026-12-20 10:00:04+00', '2026-12-20 10:00:06+00')",
        )
        .await
        .unwrap();

    let fleet = PostgresFleet::new(empty.callers());
    let before = oldest(&fleet).await;
    empty.cell(at(10, 0)).renew(number, 0).await.unwrap();
    let renewed = oldest(&fleet).await;
    empty
        .kept("DELETE FROM runs; DELETE FROM effects")
        .await
        .unwrap();
    empty.cell(at(20, 0)).renew(number, 0).await.unwrap();
    let after = oldest(&fleet).await;
    empty.remove().await.unwrap();

    assert_eq!(before, (None, None));
    assert_eq!(renewed, (Some(1_797_760_802), Some(1_797_760_806)));
    assert_eq!(after, (None, None));
}

/// What a renewal writes as the oldest card due is a time exactly where the engine itself reads a card as due, whatever the way in which the engine left it.
///
/// Scenario: on an empty database of the flow's shape, the cell's side claims a lease at 0 s. For each way in which the engine leaves a card, one of `acme` is kept so by hand: due at 10 s; put off until a microsecond after; failing, and to be tried again at 60 s; left alone; kept back at 3 s by the pause of its organisation; and five that waited for a pool, the third from 9 s and the others from 3 s: one where there is none; and, where the first was made at 7 s, one put off until 60 s, one due at no time, one due from 5 s and one due from 8 s. At 10 s the lease is renewed; since when the oldest card is due is read as the callers' database role; and the store of `acme` reads its cards due, and the cell's side which organisations hold any. The rows are then removed.
///
/// Expected behavior:
/// - each card that is due has the time from which it is, and no other has one;
/// - one that waited for a pool that there is now is due from the later of the pool's making and when its offer last found none, or from its due time where that came sooner;
/// - the store finds a card, and the cell's side an organisation, exactly where there is a time.
#[tokio::test]
async fn the_oldest_card_has_a_time_exactly_where_the_engine_reads_a_card_as_due() {
    let empty = Empty::create().await.unwrap();
    let number = claimed(&empty).await;
    let (cell, fleet) = (empty.cell(at(10, 0)), PostgresFleet::new(empty.callers()));
    let mut found = Vec::new();
    for (case, keeping, _) in CARDS {
        empty.kept(keeping).await.unwrap();
        cell.renew(number, 0).await.unwrap();
        let (since, _) = oldest(&fleet).await;
        let due = empty.store().due(at(10, 0), NonZeroU16::MIN).await.unwrap();
        let holding = cell.organisations_due(None).await.unwrap();
        found.push((case, since, !due.is_empty(), !holding.is_empty()));
        empty
            .kept("DELETE FROM runs; DELETE FROM organisation_flow; DELETE FROM pooled")
            .await
            .unwrap();
    }
    empty.remove().await.unwrap();

    let expected = CARDS.map(|(case, _, since)| (case, since, since.is_some(), since.is_some()));
    assert_eq!(found, expected);
}

/// A card that waited for its organisation's first pool counts as due from when that pool was made, by the time of the unit that made it, however long it waited; and while its organisation has none, it does not count.
///
/// Scenario: on an empty database of the flow's shape, the cell's side claims a lease at 0 s. Units at 3 s, each fenced for it, keep that the offers of `acme`'s card 1 and of `beta`'s card 1 found no pool. As the callers' database role, `acme` makes the pool `main` at 7 s, and the pool `spare` at 12 s. The lease is renewed at 5 s, at 10 s and at 15 s, and since when the oldest card is due is read after each.
///
/// Expected behavior:
/// - at 5 s it has no time, since neither organisation has a pool;
/// - at 10 s it is 1797760807 s since 1970, when `main` was made, and not when either card's offer found none;
/// - at 15 s it is that time still, since a later pool moves nothing.
#[tokio::test]
async fn a_card_that_waited_for_a_pool_is_due_since_that_pool_was_made() {
    let empty = Empty::create().await.unwrap();
    let fleet = PostgresFleet::new(empty.callers());
    let number = claimed(&empty).await;
    let acme: OrganisationId = ORGANISATION.parse().unwrap();
    for id in [acme.clone(), "beta".parse().unwrap()] {
        let store = empty.store_of(&id);
        let unit = empty.begin_in(id, at(3, 0)).await;
        let unit = store.fence(unit, number).await.unwrap();
        let unit = store.await_pool(unit, card(1), at(3, 0), None).await;
        empty.finish(unit.unwrap()).await;
    }
    let make = async |id, seconds| {
        let micros = Timestamp::from(at(seconds, 0)).as_microsecond();
        let callers = bound(&empty.callers().fixed(micros), &acme);
        let unit = callers.begin().await.unwrap();
        let pools = PostgresPools::new(callers);
        let made = pools.keep_pool(unit, &by_token(id, 1)).await.unwrap();
        empty.finish(made.unwrap()).await;
    };
    let renewed = async |seconds| {
        let renewal = empty.cell(at(seconds, 0)).renew(number, 0).await;
        renewal.unwrap();
        oldest(&fleet).await.0
    };

    let waiting = renewed(5).await;
    make("main", 7).await;
    let first = renewed(10).await;
    make("spare", 12).await;
    let second = renewed(15).await;
    empty.remove().await.unwrap();

    assert_eq!(waiting, None);
    assert_eq!(first, Some(1_797_760_807));
    assert_eq!(second, first);
}

/// What a renewal writes as the oldest effect due is a time exactly where the engine itself reads an effect as due, while the forge rests too, though the engine performs none of a card's then; and never one of a kind that this program does not know, which it leaves to a newer one.
///
/// Scenario: on an empty database of the flow's shape, the cell's side claims a lease at 0 s. For each way in which its row can stand, an effect of `acme`'s is kept so by hand, each a card's but one: due at 10 s; owed by a consent, and due at 10 s; put off until a microsecond after; due at 0 s, with a try that ends a microsecond after 10 s, and with one that ended at 5 s, neither of which the engine leaves so; due again at 15 s, with a try that ended at 5 s and that nothing settled, as the engine leaves one; and of the kind 9, due at 0 s. At 10 s, while the forge rests until a microsecond after, the cell's side reads which organisations owe any, and the lease is renewed; since when the oldest effect is due is read as the callers' database role; and the store of `acme`'s effects reads those due, and the cell's side which organisations owe any where the forge does not rest. The row is then removed.
///
/// Expected behavior:
/// - the effect that is due has the time from which it is, and the one due before its try ended the end of that try, and no other has one;
/// - the store finds an effect, and the cell's side an organisation, exactly where there is a time;
/// - while the forge rests, the cell's side finds the organisation for the consent's alone.
#[tokio::test]
async fn the_oldest_effect_has_a_time_exactly_where_the_engine_reads_an_effect_as_due() {
    let empty = Empty::create().await.unwrap();
    let effects = empty.effects_of(&ORGANISATION.parse().unwrap());
    let number = claimed(&empty).await;
    let (cell, fleet) = (empty.cell(at(10, 0)), PostgresFleet::new(empty.callers()));
    let mut found = Vec::new();
    let mut resting = Vec::new();
    for (case, keeping, _) in EFFECTS {
        empty.kept(keeping).await.unwrap();
        let owing = cell.organisations_due(Some(at(10, 1))).await.unwrap();
        resting.extend(owing.into_iter().map(|id| (case, id)));
        cell.renew(number, 0).await.unwrap();
        let (_, since) = oldest(&fleet).await;
        let due = effects.due_effects(at(10, 0), None, NonZeroU16::MIN).await;
        let holding = cell.organisations_due(None).await.unwrap();
        found.push((case, since, !due.unwrap().is_empty(), !holding.is_empty()));
        empty.kept("DELETE FROM effects").await.unwrap();
    }
    empty.remove().await.unwrap();

    let expected = EFFECTS.map(|(case, _, since)| (case, since, since.is_some(), since.is_some()));
    assert_eq!(found, expected);
    assert_eq!(resting, [(A_CONSENTS, ORGANISATION.parse().unwrap())]);
}

/// A claim and a give-back leave since when the oldest work is due as the last renewal found it, and so does an engine whose lease ran out or is another's; the next engine's own renewal writes it again.
///
/// Scenario: on an empty database of the flow's shape, a card of `acme` is due from 5 s, and the cell's side claims a lease at 0 s and renews it at 10 s; the card is then left alone, by hand, so that it is due at no time. The cell's side gives the lease back at 20 s; claims another at 30 s; renews the first at 31 s; and renews the second at 40 s. As the callers' database role, since when the oldest card is due is read after each of the five.
///
/// Expected behavior:
/// - it is 1797760805 after the first renewal, after the give-back, after the claim and after the renewal of the first lease, which renews none;
/// - after the second lease's renewal it has no time.
#[tokio::test]
async fn only_the_renewal_of_the_lease_that_stands_writes_since_when_the_oldest_work_is_due() {
    let empty = Empty::create().await.unwrap();
    let fleet = PostgresFleet::new(empty.callers());
    let first = claimed(&empty).await;
    empty
        .kept("INSERT INTO runs (org, card, due_at) VALUES ('acme', '00000000-0000-0000-0000-000000000001', '2026-12-20 10:00:05+00')")
        .await
        .unwrap();

    empty.cell(at(10, 0)).renew(first, 0).await.unwrap();
    let mut read = vec![oldest(&fleet).await];
    empty.kept("UPDATE runs SET due_at = NULL").await.unwrap();
    empty.cell(at(20, 0)).give_back(first).await.unwrap();
    read.push(oldest(&fleet).await);
    let second = empty.cell(at(30, 0)).claim().await.unwrap().unwrap().number;
    read.push(oldest(&fleet).await);
    let late = empty.cell(at(31, 0)).renew(first, 0).await;
    read.push(oldest(&fleet).await);
    empty.cell(at(40, 0)).renew(second, 0).await.unwrap();
    read.push(oldest(&fleet).await);
    empty.remove().await.unwrap();

    assert_eq!(late, Ok(None));
    let since = (Some(1_797_760_805), None);
    assert_eq!(read, [since, since, since, since, (None, None)]);
}

/// A renewal is kept before the store reads what is due, so that a read that is slow, but no slower than the lease lasts, takes no lease with it, and keeps no other engine's look at the lease waiting.
///
/// Scenario: on an empty database of the flow's shape, the cell's side claims a lease at 0 s, and renews it at 10 s after 1 failed beat, while a transaction of the test's own holds the table of the cards' due times, so that the renewal's read of them waits. While it waits, the callers' database role reads the fleet's row, and the cell's side claims a lease at 20 s; the table is then let go.
///
/// Expected behavior:
/// - while the read waits, the lease lasts until 55 s past that instant already, 1797760855 s since 1970, and 1 beat failed;
/// - the other claim gives none, and does not wait for the read;
/// - once the read has gone on, the renewal answers that the lease lasts until 55 s.
#[tokio::test]
async fn a_renewal_is_kept_before_what_is_due_is_read() {
    let empty = Empty::create().await.unwrap();
    let number = claimed(&empty).await;
    let fleet = PostgresFleet::new(empty.callers());

    let (renewal, (beside, other)) = as_it_reads(&empty, number, async {
        let beside = fleet.read().await.unwrap();
        (beside, empty.cell(at(20, 0)).claim().await)
    })
    .await;
    empty.remove().await.unwrap();

    assert_eq!(
        (beside.runs_out, beside.failed_beats),
        (Some(1_797_760_855), 1)
    );
    assert_eq!(other, Ok(None));
    assert_eq!(renewal, Ok(Some(at(55, 0))));
}

/// An engine whose lease ran out, and was claimed by another, as it read what is due writes none of it beside the other's lease.
///
/// Scenario: on an empty database of the flow's shape, a card of `acme` is due from 5 s, and the cell's side claims a lease at 0 s and renews it at 10 s, while a transaction of the test's own holds the table of the cards' due times, so that the renewal's read of them waits. While it waits, the cell's side claims another lease at 100 s; the table is then let go, and the callers' database role reads the fleet's row.
///
/// Expected behavior:
/// - the claim gives a lease;
/// - the row then holds that lease, which runs out at 1797760945 s since 1970, no failed beat, and no time of the oldest card, though the first engine read one.
#[tokio::test]
async fn an_engine_whose_lease_went_as_it_read_writes_nothing_beside_the_next() {
    let empty = Empty::create().await.unwrap();
    let number = claimed(&empty).await;
    empty
        .kept("INSERT INTO runs (org, card, due_at) VALUES ('acme', '00000000-0000-0000-0000-000000000001', '2026-12-20 10:00:05+00')")
        .await
        .unwrap();

    let next = empty.cell(at(100, 0));
    let (_, claim) = as_it_reads(&empty, number, next.claim()).await;
    let read = PostgresFleet::new(empty.callers()).read().await;
    empty.remove().await.unwrap();

    assert!(matches!(claim, Ok(Some(_))), "{claim:?}");
    let as_claimed = Fleet {
        runs_out: Some(1_797_760_945),
        failed_beats: 0,
        oldest_due_card: None,
        oldest_due_effect: None,
    };
    assert_eq!(read, Ok(as_claimed));
}

/// A renewal whose read of what is due fails is kept, with the failed beats that it was given, though its call fails, and the engine renews the same lease at its next try.
///
/// Scenario: on an empty database of the flow's shape, the cell's side claims a lease at 0 s; the table of the effects is then renamed by hand, so that no statement finds it. The cell's side renews the lease at 10 s after 1 failed beat, and at 50 s after 2, which is past the end that the claim gave the lease; the table is given its name back, and it renews at 80 s after 3. As the callers' database role, when the lease runs out and the failed beats are read after each.
///
/// Expected behavior:
/// - the first two calls fail, with the code of a table that is not there, `42P01`, and the last answers that the lease lasts until 125 s;
/// - the lease runs out 55 s, 95 s and 125 s past that instant, 1797760855 s since 1970 the first time, and 1, 2 and 3 beats failed.
#[tokio::test]
async fn a_renewal_whose_read_of_what_is_due_fails_is_kept_and_its_call_fails() {
    let empty = Empty::create().await.unwrap();
    let number = claimed(&empty).await;
    let fleet = PostgresFleet::new(empty.callers());
    let mut read = Vec::new();
    let mut renew = async |seconds, failed_beats| {
        let cell = empty.cell(at(seconds, 0));
        let renewal = cell.renew(number, failed_beats).await;
        let now = fleet.read().await.unwrap();
        read.push((now.runs_out.unwrap(), now.failed_beats));
        renewal
    };

    empty
        .kept("ALTER TABLE effects RENAME TO elsewhere")
        .await
        .unwrap();
    let failed = [renew(10, 1).await, renew(50, 2).await];
    empty
        .kept("ALTER TABLE elsewhere RENAME TO effects")
        .await
        .unwrap();
    let whole = renew(80, 3).await;
    empty.remove().await.unwrap();

    let gone = Failure::Corrupt("Postgres failed with `42P01`.".to_owned());
    assert_eq!(failed, [Err(gone.clone()), Err(gone)]);
    assert_eq!(whole, Ok(Some(at(125, 0))));
    assert_eq!(
        read,
        [(1_797_760_855, 1), (1_797_760_895, 2), (1_797_760_925, 3)]
    );
}

/// The migration that keeps since when the oldest work is due is refused, on a database that ran those before it, where its run is not told the callers' database role's name; and it keeps nothing, so that a later run told it keeps the two times beside a lease that a release before it claimed, with none for either, and grants that role the read of them.
///
/// Scenario: an empty database runs the flow's migrations before the sixteenth, told both names, and the lease is claimed by hand, as the release before claims it, to run out at 1797760845 s since 1970; then every migration is run, told only the platform's name; the versions that ran are read before that run and after it; then every migration is run, told both, after which the callers' database role reads the fleet's row.
///
/// Expected behavior:
/// - the second run is refused, with the code of a raised exception, `P0001`, and the sentence that says what to tell it, and the history holds what it held before;
/// - the third runs, and the callers' database role reads that lease's end, and no time of a card or of an effect.
#[tokio::test]
async fn a_run_that_grants_the_callers_the_oldest_due_untold_is_refused_and_keeps_nothing() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty.migrated_below(16).await.unwrap();
    empty
        .kept("UPDATE fleet SET engine = nextval('leases'), until = to_timestamp(1797760845)")
        .await
        .unwrap();
    let before = empty.versions().await.unwrap();
    let platforms = &TestDatabase::ROLES.told()[1..];
    let untold = pg::migrate(empty.database(), HISTORY, sqlx::migrate!(), platforms).await;
    let after = empty.versions().await.unwrap();
    migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();
    let read = PostgresFleet::new(empty.callers()).read().await;
    empty.remove().await.unwrap();

    assert_eq!(untold, Err(Unmigrated::Failed(Postgres::Reported {
        code: Some("P0001".to_owned()),
        words: "The flow's migrations grant the callers' database role the read of since when the oldest work of the cell is due, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow's `migrate` sets from its `DatabaseRoles`.".to_owned(),
    })));
    assert_eq!(after, before);
    let claimed = Fleet {
        runs_out: Some(1_797_760_845),
        failed_beats: 0,
        oldest_due_card: None,
        oldest_due_effect: None,
    };
    assert_eq!(read, Ok(claimed));
}
