// SPDX-License-Identifier: Apache-2.0
//! The attempts that a pool claims on Postgres, held to each clause of the port's suite, on a fresh database of the flow's shape, as the callers' database role, under which a pool's calls run; and to what only Postgres shows: what a claim writes of a row and of a runner's, a row that does not read, two locks that wait for each other, and an offer that another unit has locked.

use firstorder_flow_infrastructure::PostgresPools;
use flow_domain::{Attempt, Listing, Slots};
use flow_ports::suite::{self, Stores, at, by_token, card, runner};
use flow_ports::{Failure, Pools};
use pg::{Failure as Postgres, TestDatabase, Transaction};
use wire::Sample;
use wire::flow::{AttemptNumber, AttemptRef, TurnNumber, WorkOrder};

use crate::empty::{DatabaseRole, Empty, ours, texts};

/// The offers (of an attempt) that wait for a pool are found by their kind, in the order that the unit gives, and each that is claimed is held from then on.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_pool_claims_the_offers_of_each_kind_in_the_order_that_it_is_given() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_pool_claims_the_offers_of_each_kind_in_the_order_that_it_is_given(&empty).await;
    empty.remove().await.unwrap();
}

/// What a turn host reported of an attempt is read with its claim, and an attempt that reported nothing is claimed yet.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn what_an_attempt_reported_is_read_with_its_claim() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::what_an_attempt_reported_is_read_with_its_claim(&empty).await;
    empty.remove().await.unwrap();
}

/// A pool could claim while an offer (of an attempt) waits for it that it has a free slot for, and its organisation is not paused.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_pool_could_claim_an_offer_that_it_has_a_free_slot_for() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_pool_could_claim_an_offer_that_it_has_a_free_slot_for(&empty).await;
    empty.remove().await.unwrap();
}

/// Whether a pool could claim is read of its own organisation alone, by the store's own statement, as the migrations' database role runs it, which no row rule binds, so that the store's own filters are what keeps the organisations apart.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_pool_could_claim_an_offer_that_it_has_a_free_slot_for_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_pool_could_claim_an_offer_that_it_has_a_free_slot_for(&empty).await;
    empty.remove().await.unwrap();
}

/// A pool could not claim an offer (of an attempt) of a kind of session that this program does not know, though the pool has a free slot for it, since no claim of this program finds that offer; and it could claim one of a kind that this program knows beside it.
///
/// Scenario: as the migrations' database role, the pool `main` is made by hand as a newer program would have kept it, with one slot of the kind `a-newer-kind` and one of a build, and the attempt of the card 1, of that newer kind, is offered to it. The pool, as the callers' database role, is asked whether it could claim. Then the attempt of the card 2, of a build, is offered to it too, and it is asked again.
///
/// Expected behavior:
/// - the pool could not claim while the newer kind's offer alone waits;
/// - it could once the build's waits too.
#[tokio::test]
async fn a_pool_could_not_claim_an_offer_of_a_kind_that_this_program_does_not_know() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    let (pools, main) = (empty.pools(), "main".parse().unwrap());
    let mut could = Vec::new();
    for offer in [
        r#"INSERT INTO pools (org, id, slots) VALUES ('acme', 'main', '{"a-newer-kind": 1, "build": 1}');
        INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, signed_by, signature)
        VALUES ('acme', '00000000-0000-0000-0000-000000000001', 1, 1, 'a-newer-kind', 'main', '{}', now(), 'a-key', 'a-signature')"#,
        "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, signed_by, signature)
        VALUES ('acme', '00000000-0000-0000-0000-000000000002', 1, 1, 'build', 'main', '{}', now(), 'a-key', 'a-signature')",
    ] {
        empty.kept(offer).await.unwrap();
        could.push(pools.could_claim(&main).await);
    }
    empty.remove().await.unwrap();

    assert_eq!(could, [Ok(false), Ok(true)]);
}

/// Every kind of session that the program names has its slots in a pool, and an offer (of an attempt) of it is found for a free slot of that kind alone, so that a kind that one of the store's statements does not name fails here.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn every_kind_of_session_has_its_slots_and_its_offers() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::every_kind_of_session_has_its_slots_and_its_offers(&empty).await;
    empty.remove().await.unwrap();
}

/// One pool's id, one card's id and one turn's number name an attempt in each of two organisations: what a pool claims and lists of the one changes nothing of the other.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn one_turns_attempt_is_claimed_in_each_of_two_organisations_apart() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::one_turns_attempt_is_claimed_in_each_of_two_organisations_apart(&empty).await;
    empty.remove().await.unwrap();
}

/// What a pool claims and lists in one organisation changes nothing of another's, by the store's own statements, as the migrations' database role runs them, which no row rule binds, so that the store's own filters are what keeps the organisations apart.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn one_turns_attempt_is_claimed_in_each_of_two_organisations_apart_as_the_migrations_database_role()
 {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::one_turns_attempt_is_claimed_in_each_of_two_organisations_apart(&empty).await;
    empty.remove().await.unwrap();
}

/// A call that reads or claims a pool's attempts out of the unit's order, or of what the store does not keep so, is `Misused`, and the order that the port states is not.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_call_of_the_claims_out_of_order_is_misused() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_call_of_the_claims_out_of_order_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// Units that share the organisation's row, where it stands, wait for none of each other, and one that takes it alone waits for them, and they for it.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the callers' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn units_that_share_the_organisations_row_wait_for_a_pause_alone() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::units_that_share_the_organisations_row_wait_for_a_pause_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// Returns the attempt 1 of the turn 1 of the card numbered `n`.
pub(crate) fn first(n: u8) -> AttemptRef {
    AttemptRef {
        card: card(n),
        turn: TurnNumber::FIRST,
        attempt: AttemptNumber::FIRST,
    }
}

/// Begins a unit of the pools' side of `empty` that locks the pool `main`, what it claimed, and the offers (of an attempt) that wait for it, up to 9 builds, but those that another unit has locked.
async fn locking_offers(empty: &Empty) -> Transaction {
    let (pools, main) = (empty.pools(), "main".parse().unwrap());
    let unit = empty.begin(at(0, 0)).await;
    let (unit, _) = pools.lock_pool(unit, &main).await.unwrap();
    let (unit, _) = pools.lock_claims(unit, &main).await.unwrap();
    let slots = by_token("main", 9).slots;
    suite::found(&pools, unit, &main, slots).await.0
}

/// A claim's row keeps the runner (of a pool) that claimed it, whichever is handed it again, and when it was last heard of, each time that it is handed or listed, and what is claimed or listed of one turn changes no row of another turn of the card; and a runner that is heard keeps its row, with what it says of itself then and when it was heard, and is made active by none of it.
///
/// Scenario: the pool `main` is kept with the runner `one` as its active one at 1 s, and the attempts of the turns 1 and 2 of the card 1 are offered to it. The turn 2's is claimed through `two` at 1 s and 5 µs. The turn 1's is then claimed through `one` at 2 s, handed again through `two` at 3 s, and listed at 4 s and 5 µs; in the last unit the pool is kept with no active runner, and `one` is heard, of the build `b`. The two attempts' rows are read by hand after each unit that claims or lists, and the runner's and the pool's after the last.
///
/// Expected behavior:
/// - the turn 1's row names no runner until it is claimed, then `one` each time, with the time of each unit, and is listed after the last alone;
/// - the turn 2's row names `two`, with the time of its claim, and is not listed, after each unit;
/// - the runner's row says `b` and the last time, and the pool has no active runner.
#[tokio::test]
async fn a_claims_row_says_who_claimed_it_and_when_it_was_last_heard_of() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    let (pools, pool) = (empty.pools(), by_token("main", 1));
    let unit = empty.begin(at(0, 0)).await;
    let unit = pools.keep_pool(unit, &pool).await.unwrap().unwrap();
    let one = runner("one", "a");
    let unit = pools.keep_active(unit, &pool.id, &one, at(1, 0)).await;
    empty.finish(unit.unwrap()).await;
    let mut order = WorkOrder::samples().swap_remove(0);
    (order.org, order.pool) = ("acme".parse().unwrap(), pool.id.clone());
    let one_turn = first(1);
    let next_turn = AttemptRef {
        turn: one_turn.turn.next(),
        ..one_turn
    };
    for offered in [one_turn, next_turn] {
        (order.card, order.turn, order.attempt) = (offered.card, offered.turn, offered.attempt);
        empty.make_offer(&order, at(1, 0)).await;
    }
    let claims = "SELECT concat_ws(' ', turn, runner, to_char(heard_at AT TIME ZONE 'UTC', 'HH24:MI:SS.US'), listed)
        FROM attempts ORDER BY turn";

    let mut read = Vec::new();
    for (attempt, id, time) in [
        (next_turn, "two", at(1, 5)),
        (one_turn, "one", at(2, 0)),
        (one_turn, "two", at(3, 0)),
    ] {
        let (unit, by) = (locking_offers(&empty).await, runner(id, "a").id);
        let claim = pools.keep_claim(unit, &pool.id, attempt, &by, time);
        empty.finish(claim.await.unwrap().0).await;
        read.extend(texts(&empty, claims).await);
    }
    let unit = locking_offers(&empty).await;
    let listed = pools
        .keep_listed(unit, &pool.id, &[one_turn], at(4, 5))
        .await;
    let unit = pools.keep_none_active(listed.unwrap(), &pool.id).await;
    let again = runner("one", "b");
    let heard = pools.keep_heard(unit.unwrap(), &pool.id, &again, at(4, 5));
    empty.finish(heard.await.unwrap()).await;
    read.extend(texts(&empty, claims).await);
    let runners = texts(
        &empty,
        "SELECT concat_ws(' ', runner, version, build, to_char(heard_at AT TIME ZONE 'UTC', 'HH24:MI:SS.US'), active IS NULL)
        FROM runners JOIN pools ON pools.id = runners.pool",
    )
    .await;
    empty.remove().await.unwrap();

    assert_eq!(
        read,
        [
            "1 f",
            "2 two 10:00:01.000005 f",
            "1 one 10:00:02.000000 f",
            "2 two 10:00:01.000005 f",
            "1 one 10:00:03.000000 f",
            "2 two 10:00:01.000005 f",
            "1 one 10:00:04.000005 t",
            "2 two 10:00:01.000005 f",
        ]
    );
    assert_eq!(runners, ["one 1.2.3 b 10:00:04.000005 t"]);
}

/// A claimed attempt's row reads where the attempt is, its claim lapsed, stopped or neither, of a kind that this program does not know too; and one that holds a number that numbers no turn, or a work order that is no object, is `Corrupt`.
///
/// Scenario: as the migrations' database role, the pools `main` and `broken` are made by hand, and rows of one claimed attempt a card: for `main`, the card 1's, which is listed; the card 2's, whose claim lapsed; the card 3's, of the kind `a-newer-kind`, which lapsed and was then stopped at 5 s; and for `broken`, the card 4's, of the turn 0. Each work order is an empty list. The claims of each pool are locked and read, and the card 1's attempt is handed again.
///
/// Expected behavior:
/// - of `main`, the card 1's is claimed, and the two others are leaving, the last alone since a time;
/// - those of `broken`, and the attempt that is handed again, are `Corrupt`, saying the number, and that the order is no object.
#[tokio::test]
async fn a_claims_row_that_does_not_read_is_corrupt() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    empty
        .kept(
            "INSERT INTO pools (org, id, slots) VALUES ('acme', 'main', '{}'), ('acme', 'broken', '{}');
            INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, runner, heard_at, listed, stopped_at, lapsed_at)
            SELECT 'acme', ('00000000-0000-0000-0000-00000000000' || card)::uuid, turn, 1, kind, pool, '[]', now(), 'one', now(), listed, stopped::timestamptz, lapsed::timestamptz
            FROM (VALUES
                (1, 1, 'build', 'main', true, NULL, NULL),
                (2, 1, 'build', 'main', false, NULL, '2026-12-20 10:00:00+00'),
                (3, 1, 'a-newer-kind', 'main', false, '2026-12-20 10:00:05+00', '2026-12-20 10:00:00+00'),
                (4, 0, 'build', 'broken', false, NULL, NULL)
            ) AS made (card, turn, kind, pool, listed, stopped, lapsed)",
        )
        .await
        .unwrap();
    let (pools, [main, broken]) = (
        empty.pools(),
        ["main", "broken"].map(|id| id.parse().unwrap()),
    );
    let unit = empty.begin(at(0, 0)).await;
    let (unit, _) = pools.lock_pool(unit, &broken).await.unwrap();
    let number = pools.lock_claims(unit, &broken).await.err();
    let unit = empty.begin(at(0, 0)).await;
    let (unit, _) = pools.lock_pool(unit, &main).await.unwrap();
    let (unit, claimed) = pools.lock_claims(unit, &main).await.unwrap();
    let one = runner("one", "a").id;
    let order = pools
        .keep_claim(unit, &main, first(1), &one, at(1, 0))
        .await;
    empty.remove().await.unwrap();

    let read: Vec<_> = claimed
        .into_iter()
        .map(|one| (one.kept.is, one.kept.stopped, one.listing))
        .collect();
    assert_eq!(
        read,
        [
            (Attempt::Claimed, None, Listing::Listed),
            (Attempt::Leaving, None, Listing::Unlisted),
            (Attempt::Leaving, Some(at(5, 0)), Listing::Unlisted),
        ]
    );
    let corrupt = |sentence: &str| Some(Failure::Corrupt(sentence.to_owned()));
    assert_eq!(
        number,
        corrupt(
            "An attempt of the card `00000000-0000-0000-0000-000000000004` keeps the number 0, which numbers no turn and no attempt."
        )
    );
    assert_eq!(
        order.err(),
        corrupt(
            "An attempt of the card `00000000-0000-0000-0000-000000000001` keeps a work order that is no object."
        )
    );
}

/// A lock of a pool's claims that waits for a unit that waits for it, as one that locked its attempts out of their order does, answers one of the two that it is busy, and the other goes on. An offer (of an attempt) that another unit has locked is passed over, and waited for by none.
///
/// Scenario: the pool `main` claimed the attempts of the cards 1 and 2, and the attempts of the cards 3 and 4 are offered to it, all made by hand. A transaction of the test's own locks the attempt of the card 2; a unit is asked to lock the pool's claims, and once it waits, the transaction locks the attempt of the card 1. Both end. Then another transaction locks the attempt of the card 3, and is held open while a unit is asked for 1 offer of a build, the claims once locked.
///
/// Expected behavior:
/// - Postgres ends one of the first two, the unit as `Busy` or the transaction with the code of a deadlock, `40P01`, and the other is given its lock;
/// - the last unit finds the card 4's offer alone.
#[tokio::test]
async fn a_lock_of_claims_that_waits_for_one_that_waits_for_it_is_busy() {
    let empty = Empty::tying().await.unwrap();
    empty
        .kept(
            "INSERT INTO pools (org, id, slots) VALUES ('acme', 'main', '{}');
            INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, signed_by, signature, runner, heard_at)
            SELECT 'acme', ('00000000-0000-0000-0000-00000000000' || card)::uuid, 1, 1, 'build', 'main', '{}', now(), 'a-key', 'a-signature', runner, heard::timestamptz
            FROM (VALUES
                (1, 'one', '2026-12-20 10:00:00+00'),
                (2, 'one', '2026-12-20 10:00:00+00'),
                (3, NULL, NULL),
                (4, NULL, NULL)
            ) AS made (card, runner, heard)",
        )
        .await
        .unwrap();
    let callers = ours(&empty.callers());
    let (pools, main) = (PostgresPools::new(callers.clone()), "main".parse().unwrap());
    let unit = callers.begin().await.unwrap();
    let (unit, _) = pools.lock_pool(unit, &main).await.unwrap();
    let mut other = empty.superuser().begin().await.unwrap();
    locking(&mut other, 2).await.unwrap();

    let (claims, attempt) = empty
        .both(pools.lock_claims(unit, &main), async {
            empty.waiting().await;
            let locked = locking(&mut other, 1).await;
            drop(other);
            locked
        })
        .await;
    let ended = (
        claims.map(drop),
        attempt.map_err(|failure| TestDatabase::code(&failure)),
    );
    let mut other = empty.superuser().begin().await.unwrap();
    locking(&mut other, 3).await.unwrap();
    let unit = callers.begin().await.unwrap();
    let (unit, _) = pools.lock_pool(unit, &main).await.unwrap();
    let (unit, _) = pools.lock_claims(unit, &main).await.unwrap();
    let slots = Slots {
        build: 1,
        investigate: 0,
    };
    let (_, offers) = suite::found(&pools, unit, &main, slots).await;
    other.finish().await.unwrap();
    empty.remove().await.unwrap();

    let either = [
        (Err(Failure::Busy), Ok(())),
        (Ok(()), Err("40P01".to_owned())),
    ];
    assert!(either.contains(&ended), "{ended:?}");
    assert_eq!(offers, [first(4)]);
}

/// A claim of an offer (of an attempt) that another unit has locked is `Misused` at once, as one of an attempt that is not kept: it waits for no other unit.
///
/// Scenario: the pool `main` is made by hand, and the attempt of the card 1 is offered to it. A transaction of the test's own locks the attempt, and is held open while a unit that locked what the pool claimed, and the offers that it found free, claims it. Once that transaction ended, another unit that does the same claims it.
///
/// Expected behavior:
/// - the first claim is `Misused`, and never `Busy`, which a wait for the lock ends as;
/// - the second is done.
#[tokio::test]
async fn a_claim_of_an_offer_that_another_unit_has_locked_is_misused_at_once() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    empty
        .kept(
            "INSERT INTO pools (org, id, slots) VALUES ('acme', 'main', '{}');
            INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, signed_by, signature)
            VALUES ('acme', '00000000-0000-0000-0000-000000000001', 1, 1, 'build', 'main', '{}', now(), 'a-key', 'a-signature')",
        )
        .await
        .unwrap();
    let (pools, main) = (empty.pools(), "main".parse().unwrap());
    let one = runner("one", "a").id;
    let mut other = empty.superuser().begin().await.unwrap();
    locking(&mut other, 1).await.unwrap();

    let unit = locking_offers(&empty).await;
    let locked = pools.keep_claim(unit, &main, first(1), &one, at(1, 0));
    let locked = locked.await.map(drop);
    other.finish().await.unwrap();
    let unit = locking_offers(&empty).await;
    let free = pools.keep_claim(unit, &main, first(1), &one, at(1, 0));
    let free = free.await.map(drop);
    empty.remove().await.unwrap();

    assert!(matches!(locked, Err(Failure::Misused(_))), "{locked:?}");
    assert_eq!(free, Ok(()));
}

/// Locks in `unit` the attempt of the card numbered `n`.
async fn locking(unit: &mut Transaction, n: u8) -> Result<(), Postgres> {
    sqlx::query("SELECT FROM attempts WHERE org = 'acme' AND card = $1 FOR UPDATE")
        .bind(card(n).as_uuid())
        .execute(unit.connection())
        .await
        .map(drop)
        .map_err(|error| Postgres::of(&error))
}
