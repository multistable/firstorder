// SPDX-License-Identifier: Apache-2.0
//! The attempts' side of the store on Postgres, held to each clause of its port's suite, on a fresh database of the flow's shape, as the platform's database role, as which the engine offers an attempt, stops one and keeps that a claim lapsed; and to what only Postgres shows: the row that an offer makes, the rows that the table refuses, those that do not read, how often a lock reads them at most, and what it answers where two locks wait for each other. The signature that stands beside an attempt's work order is in `signed`, the turn hosts' side in `turn_hosts`, and the readers' in `readers`.

mod readers;

mod signed;

mod turn_hosts;

use flow_domain::{Attempt, KeptAttempt};
use flow_ports::suite::{self, Stores, at, card, queued};
use flow_ports::{Attempts, Cell, Failure, Store};
use pg::{Failure as Postgres, TestDatabase, Transaction};
use wire::board::CardId;
use wire::flow::WorkOrder;

use crate::empty::{DatabaseRole, Empty, texts};

/// A turn has one attempt at a time: a next one is kept only once the one before is removed; and a unit dropped keeps and removes none.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the platform's database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_turn_has_one_attempt_at_a_time() {
    let empty = Empty::create().await.unwrap();
    suite::a_turn_has_one_attempt_at_a_time(&empty).await;
    empty.remove().await.unwrap();
}

/// A claimed attempt that is stopped stands, leaving, and says since when; the next attempt of its turn is not kept beside it.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the platform's database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_stopped_attempt_stands_and_says_since_when() {
    let empty = Empty::create().await.unwrap();
    suite::a_stopped_attempt_stands_and_says_since_when(&empty).await;
    empty.remove().await.unwrap();
}

/// A claimed attempt whose claim lapsed stands, leaving, and is stopped at no time; and its row says when the claim lapsed.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the platform's database role; then the rows are read by hand.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists;
/// - the attempt that lapsed says that it did at 2 s and 7 µs, and the other says no time.
#[tokio::test]
async fn an_attempt_whose_claim_lapsed_stands_and_is_stopped_at_no_time() {
    let empty = Empty::create().await.unwrap();
    suite::an_attempt_whose_claim_lapsed_stands_and_is_stopped_at_no_time(&empty).await;
    let lapsed = texts(
        &empty,
        "SELECT concat_ws(' ', turn, to_char(lapsed_at AT TIME ZONE 'UTC', 'HH24:MI:SS.US'))
        FROM attempts ORDER BY turn",
    )
    .await;
    empty.remove().await.unwrap();

    assert_eq!(lapsed, ["1 10:00:02.000007", "2"]);
}

/// A unit that locks a card's attempts that another holds waits until the other ends, then reads what it kept, and holds what it reads; and it does not wait for a unit that holds another card's.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the platform's database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_second_unit_waits_for_the_lock_of_a_cards_attempts() {
    let empty = Empty::create().await.unwrap();
    suite::a_second_unit_waits_for_the_lock_of_a_cards_attempts(&empty).await;
    empty.remove().await.unwrap();
}

/// A call of the attempts' side out of the unit's order, or of what the store does not keep so, is `Misused`, and the order that the port states is not.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the platform's database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_call_of_the_attempts_out_of_order_is_misused() {
    let empty = Empty::create().await.unwrap();
    suite::a_call_of_the_attempts_out_of_order_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// One card's id and one turn's number name an attempt in each of two organisations: what is done of the one changes nothing of the other.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the platform's database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn one_turn_has_an_attempt_in_each_of_two_organisations_apart() {
    let empty = Empty::create().await.unwrap();
    suite::one_turn_has_an_attempt_in_each_of_two_organisations_apart(&empty).await;
    empty.remove().await.unwrap();
}

/// One card's id and one turn's number name an attempt in each of two organisations, by the store's own statements, as the migrations' database role runs them, which no row rule binds, so that the store's own filters are what keeps the organisations apart.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn one_turn_has_an_attempt_in_each_of_two_organisations_apart_as_the_migrations_database_role()
 {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::one_turn_has_an_attempt_in_each_of_two_organisations_apart(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit bound to another organisation than the store's, or to none, is misused by each call of the attempts' side, and keeps nothing.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the platform's database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_unit_that_is_not_the_attempts_organisations_is_misused() {
    let empty = Empty::create().await.unwrap();
    suite::a_unit_that_is_not_the_attempts_organisations_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit bound to another organisation than the store's, or to none, is misused by each call of the attempts' side, as the migrations' database role runs them, which no row rule binds, so that the store's own refusals are what keeps the organisations apart.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_unit_that_is_not_the_attempts_organisations_is_misused_as_the_migrations_database_role()
{
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_unit_that_is_not_the_attempts_organisations_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// An offer's row says what its work order says, when it was offered and what it is ordered by, and holds the order as it was written; and an offer removed leaves no row.
///
/// Scenario: the attempt 2 of the card 7's turn 3, which asked at 4 s and 8 µs, is kept as offered at 5 s and 9 µs, its card of priority 2, by the published language's second sample of a work order, whose kind is an investigation, for the pool `spare`. The rows are read by hand; the offer is removed; the rows are counted.
///
/// Expected behavior:
/// - the row holds the organisation, the card, the turn, the attempt, the kind, the pool and the time, the priority and when the turn asked;
/// - it names no runner (of a pool), no time but those two, no key and no signature, and is not listed;
/// - its work order is the text of the order, byte for byte;
/// - no row is left after the offer is removed.
#[tokio::test]
async fn an_offers_row_is_its_work_order_and_its_time_and_goes_whole() {
    let empty = Empty::create().await.unwrap();
    let mut order = <WorkOrder as wire::Sample>::samples().swap_remove(1);
    order.card = card(7);
    order.pool = "spare".parse().unwrap();
    let number = empty.cell(at(0, 0)).claim().await.unwrap().unwrap().number;
    let attempts = empty.attempts();
    let begun = async |time| {
        let unit = empty.begin(time).await;
        let (unit, _) = attempts.lock_attempts(unit, order.card).await.unwrap();
        empty.store().fence(unit, number).await.unwrap()
    };

    let unit = begun(at(5, 9)).await;
    let unit = attempts.keep_offer(unit, &order, at(5, 9), queued(2, at(4, 8)));
    empty.finish(unit.await.unwrap().unwrap()).await;
    let row = texts(
        &empty,
        "SELECT concat_ws(' ', org, card, turn, attempt, kind, pool,
            to_char(offered_at AT TIME ZONE 'UTC', 'HH24:MI:SS.US'),
            priority, to_char(asked_at AT TIME ZONE 'UTC', 'HH24:MI:SS.US'),
            num_nonnulls(runner, heard_at, stopped_at, lapsed_at, signed_by, signature), listed)
        FROM attempts",
    )
    .await;
    let text = texts(&empty, "SELECT work_order::text FROM attempts").await;
    let unit = begun(at(6, 0)).await;
    let unit = attempts.remove_offer(unit, order.card, order.turn).await;
    empty.finish(unit.unwrap()).await;
    let left = texts(&empty, "SELECT org FROM attempts").await;
    empty.remove().await.unwrap();

    assert_eq!(
        row,
        [
            "acme 00000000-0000-0000-0000-000000000007 3 2 investigate spare 10:00:05.000009 2 10:00:04.000008 0 f"
        ]
    );
    assert_eq!(text, [serde_json::to_string(&order).unwrap()]);
    assert_eq!(left, Vec::<String>::new());
}

/// The table refuses a second attempt of a turn that has one, a claim that lacks its runner (of a pool) or its time, what only a claimed attempt has of one that no pool claimed, and a part of a report, whoever writes them.
///
/// Scenario: as the migrations' database role, the attempt 1 of the card 1's turn 1 is made by hand; then the attempt 2 of that turn; then, of the turn 2, one with a runner (of a pool) alone, one with the time that it was heard alone, and one with neither that is listed, one that is stopped, one that lapsed and one that reported; and, of the turn 2, claimed ones that have a spend with no time of a first report, that time with no spend, what the turn does with no time of it, that time alone, both of those with no report, and the time of a last report with no first.
///
/// Expected behavior:
/// - the second of the turn is refused as a row of a unique key already kept, the table's own, `attempts_pkey`;
/// - each of the twelve others with the code of a check that a row breaks, `23514`.
#[tokio::test]
async fn a_second_attempt_of_a_turn_and_a_part_of_a_claim_are_refused() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    empty
        .kept(
            "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at)
            VALUES ('acme', '00000000-0000-0000-0000-000000000001', 1, 1, 'build', 'main', '{}', now())",
        )
        .await
        .unwrap();
    let mut refused = Vec::new();
    for statement in [
        "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at)
        VALUES ('acme', '00000000-0000-0000-0000-000000000001', 1, 2, 'build', 'main', '{}', now())",
        "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, runner)
        VALUES ('acme', '00000000-0000-0000-0000-000000000001', 2, 1, 'build', 'main', '{}', now(), 'one')",
        "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, heard_at)
        VALUES ('acme', '00000000-0000-0000-0000-000000000001', 2, 1, 'build', 'main', '{}', now(), now())",
        "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, listed)
        VALUES ('acme', '00000000-0000-0000-0000-000000000001', 2, 1, 'build', 'main', '{}', now(), true)",
        "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, stopped_at)
        VALUES ('acme', '00000000-0000-0000-0000-000000000001', 2, 1, 'build', 'main', '{}', now(), now())",
        "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, lapsed_at)
        VALUES ('acme', '00000000-0000-0000-0000-000000000001', 2, 1, 'build', 'main', '{}', now(), now())",
        "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, spend, started_at)
        VALUES ('acme', '00000000-0000-0000-0000-000000000001', 2, 1, 'build', 'main', '{}', now(), 0, now())",
        "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, runner, heard_at, spend)
        VALUES ('acme', '00000000-0000-0000-0000-000000000001', 2, 1, 'build', 'main', '{}', now(), 'one', now(), 0)",
        "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, runner, heard_at, started_at)
        VALUES ('acme', '00000000-0000-0000-0000-000000000001', 2, 1, 'build', 'main', '{}', now(), 'one', now(), now())",
        "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, runner, heard_at, spend, started_at, doing)
        VALUES ('acme', '00000000-0000-0000-0000-000000000001', 2, 1, 'build', 'main', '{}', now(), 'one', now(), 0, now(), 'It reads.')",
        "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, runner, heard_at, spend, started_at, doing_at)
        VALUES ('acme', '00000000-0000-0000-0000-000000000001', 2, 1, 'build', 'main', '{}', now(), 'one', now(), 0, now(), now())",
        "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, runner, heard_at, doing, doing_at)
        VALUES ('acme', '00000000-0000-0000-0000-000000000001', 2, 1, 'build', 'main', '{}', now(), 'one', now(), 'It reads.', now())",
        "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, runner, heard_at, reported_at)
        VALUES ('acme', '00000000-0000-0000-0000-000000000001', 2, 1, 'build', 'main', '{}', now(), 'one', now(), now())",
    ] {
        let mut writing = empty.begin(at(0, 0)).await;
        let written = sqlx::query(statement).execute(writing.connection()).await;
        let error = written.err();
        refused.push(error.map(|error| TestDatabase::code(&Postgres::of(&error))));
    }
    empty.remove().await.unwrap();

    let twice = r#"Unique { constraint: Some("attempts_pkey") }"#;
    let mut codes = vec![twice];
    codes.resize(13, "23514");
    assert_eq!(
        refused,
        codes
            .iter()
            .map(|code| Some((*code).to_owned()))
            .collect::<Vec<_>>()
    );
}

/// An attempt's row reads where the attempt is, a claim that lapsed as leaving with no stop; and one that holds a number that numbers no turn or no attempt, or a time past what a time holds, is `Corrupt`.
///
/// Scenario: as the migrations' database role, rows are made by hand of one claimed attempt a card: the card 1's lapsed; the card 2's is of the turn 0, the card 3's of a turn past the greatest, 4294967296; the card 4's has the number 0; and the card 5's is stopped in the year 20000. Each card's attempts are locked and read.
///
/// Expected behavior:
/// - the card 1's is leaving, and stopped at no time;
/// - each other is `Corrupt`, the first three saying the card and the number, and the last the time.
#[tokio::test]
async fn an_attempts_row_that_does_not_read_is_corrupt() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    empty
        .kept(
            "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, runner, heard_at, stopped_at, lapsed_at)
            SELECT 'acme', ('00000000-0000-0000-0000-00000000000' || card)::uuid, turn, attempt, 'build', 'main', '{}', now(), 'one', now(), stopped::timestamptz, lapsed::timestamptz
            FROM (VALUES
                (1, 1, 1, NULL, '2026-12-20 10:00:00+00'),
                (2, 0, 1, NULL, NULL),
                (3, 4294967296, 1, NULL, NULL),
                (4, 1, 0, NULL, NULL),
                (5, 1, 1, '20000-01-01 00:00:00+00', NULL)
            ) AS made (card, turn, attempt, stopped, lapsed)",
        )
        .await
        .unwrap();
    let mut read = Vec::new();
    for n in 1..=5 {
        let unit = empty.begin(at(0, 0)).await;
        let locked = empty.attempts().lock_attempts(unit, card(n)).await;
        read.push(locked.map(|(_, kept)| (kept[0].is, kept[0].stopped)));
    }
    empty.remove().await.unwrap();

    let corrupt = |sentence: &str| Err(Failure::Corrupt(sentence.to_owned()));
    assert_eq!(
        read,
        [
            Ok((Attempt::Leaving, None)),
            corrupt(
                "An attempt of the card `00000000-0000-0000-0000-000000000002` keeps the number 0, which numbers no turn and no attempt."
            ),
            corrupt(
                "An attempt of the card `00000000-0000-0000-0000-000000000003` keeps the number 4294967296, which numbers no turn and no attempt."
            ),
            corrupt(
                "An attempt of the card `00000000-0000-0000-0000-000000000004` keeps the number 0, which numbers no turn and no attempt."
            ),
            corrupt(
                "A time that the store keeps, 568971820800000000 µs since 1970, is past what a time holds."
            ),
        ]
    );
}

/// A lock of a card's attempts whose every read names other attempts than the one before is busy after its third read, and one whose third read names the same as its second answers it.
///
/// Scenario: the attempts 1 of a card's turns 1 and 2 are made by hand. The store's unit is asked to lock them, while transactions of the test's own hold a turn's attempt each, one after another, the turns 1, 2, 1 and 2: once the unit waits for one, the next takes its turn's attempt, and the one waited for removes its own, makes the next attempt of its turn and is kept. A wait is read from the server's table of locks, so that one whose lock was just let go is never taken for the next. The same is done of another card, with a fifth that holds the turn 1's.
///
/// Expected behavior:
/// - with four, the first read finds the attempts 2, and the second and the third the attempts 3, which the unit answers;
/// - with five, the third finds the attempt 4 of the turn 1, and the unit is `Busy`.
#[tokio::test]
async fn a_lock_whose_attempts_change_at_each_read_is_busy_after_the_third() {
    let empty = Empty::create().await.unwrap();
    let mut answered = Vec::new();
    for (n, turns) in [(1, [1, 2, 1, 2].as_slice()), (2, &[1, 2, 1, 2, 1])] {
        let mut making = empty.database().begin().await.unwrap();
        for turn in [1, 2] {
            made(&mut making, card(n), turn, 1).await;
        }
        making.finish().await.unwrap();
        let attempts = empty.attempts();
        let unit = empty.begin(at(0, 0)).await;
        let mut held = holding(&empty, card(n), 1).await;
        let (locked, ()) = empty
            .both(attempts.lock_attempts(unit, card(n)), async {
                for (place, turn) in turns.iter().enumerate() {
                    waiting_are(&empty, 1).await;
                    let next = match turns.get(place + 1) {
                        Some(next) => Some(holding(&empty, card(n), *next).await),
                        None => None,
                    };
                    let (mut unit, attempt) = held;
                    made(&mut unit, card(n), *turn, attempt + 1).await;
                    unit.finish().await.unwrap();
                    let Some(next) = next else { return };
                    held = next;
                }
            })
            .await;
        answered.push(locked.map(|(_, kept)| numbers(&kept)));
    }
    empty.remove().await.unwrap();

    assert_eq!(answered, [Ok(vec![(1, 3), (2, 3)]), Err(Failure::Busy)]);
}

/// Two units that lock one card's attempts, the one again while the other holds what it lacks, wait for each other: one of the two is busy, and the other goes on.
///
/// Scenario: the attempts 1 of a card's turns 1 and 2 are made by hand, and a transaction of the test's own holds each. The first unit is asked to lock them, and waits for the turn 1's; that one is replaced by the attempt 2, and kept, so the first unit waits for the turn 2's. The second unit is asked to lock them: it takes the turn 1's attempt 2 and waits for the turn 2's behind the first. The turn 2's is let go, so the first unit takes it, finds the turn 1's attempt 2 and goes back for it, which the second holds. Postgres looks for a deadlock once a wait has lasted 500 ms, and either unit waits for a lock for longer than a test runs, so that no wait that ran out is taken for the tie.
///
/// Expected behavior:
/// - one of the two units answers the turn 1's attempt 2 and the turn 2's attempt 1;
/// - the other is `Busy`, whichever of the two Postgres ends.
#[tokio::test]
async fn of_two_locks_of_a_cards_attempts_that_wait_for_each_other_one_is_busy() {
    let empty = Empty::tying().await.unwrap();
    let mut making = empty.database().begin().await.unwrap();
    for turn in [1, 2] {
        made(&mut making, card(1), turn, 1).await;
    }
    making.finish().await.unwrap();
    let attempts = empty.attempts();
    let (first, second) = (empty.begin(at(0, 0)).await, empty.begin(at(0, 0)).await);
    let (mut one, _) = holding(&empty, card(1), 1).await;
    let (two, _) = holding(&empty, card(1), 2).await;

    let meeting = Box::pin(async {
        waiting_are(&empty, 1).await;
        made(&mut one, card(1), 1, 2).await;
        one.finish().await.unwrap();
        waiting_are(&empty, 1).await;
        let locking = attempts.lock_attempts(second, card(1));
        let letting_go = async {
            waiting_are(&empty, 2).await;
            two.finish().await.unwrap();
        };
        empty.both(locking, letting_go).await.0
    });
    let (first, second) = empty
        .both(attempts.lock_attempts(first, card(1)), meeting)
        .await;
    let mut answered = [first, second].map(|locked| locked.map(|(_, kept)| numbers(&kept)));
    empty.remove().await.unwrap();

    answered.sort_by_key(Result::is_err);
    assert_eq!(answered, [Ok(vec![(1, 2), (2, 1)]), Err(Failure::Busy)]);
}

/// Returns once `count` sessions of the database wait for a lock that another holds, as the server's own table of locks says: so a session whose lock was let go is counted no more, though it has not run since. It asks 400 times at most, with a pause of 5 ms between two.
async fn waiting_are(empty: &Empty, count: i64) {
    for _ in 0..400 {
        let mut asking = empty.database().begin().await.unwrap();
        let are: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_stat_activity
            WHERE datname = current_database() AND cardinality(pg_blocking_pids(pid)) > 0",
        )
        .fetch_one(asking.connection())
        .await
        .unwrap();
        if are == count {
            return;
        }
        sqlx::query("SELECT pg_sleep(0.005)")
            .execute(asking.connection())
            .await
            .unwrap();
    }
    panic!("No {count} sessions of the database came to wait for a lock.");
}

/// Returns the numbers of the turn and of the attempt of each of `kept`, in order.
fn numbers(kept: &[KeptAttempt]) -> Vec<(u32, u32)> {
    let named = kept.iter().map(|kept| kept.attempt);
    named
        .map(|one| (one.turn.get().get(), one.attempt.get().get()))
        .collect()
}

/// Begins a transaction of the test's own, as the migrations' database role, that holds the attempt of the turn `turn` of `card` locked, and returns it with the attempt's number.
async fn holding(empty: &Empty, card: CardId, turn: i64) -> (Transaction, i64) {
    let mut unit = empty.database().begin().await.unwrap();
    let attempt = sqlx::query_scalar(
        "SELECT attempt FROM attempts WHERE org = 'acme' AND card = $1 AND turn = $2 FOR UPDATE",
    )
    .bind(card.as_uuid())
    .bind(turn)
    .fetch_one(unit.connection())
    .await
    .unwrap();
    (unit, attempt)
}

/// Makes by hand, in `unit`, the attempt `attempt` of the turn `turn` of `card` as offered, in the place of the turn's attempt, where it has one.
async fn made(unit: &mut Transaction, card: CardId, turn: i64, attempt: i64) {
    for statement in [
        "DELETE FROM attempts WHERE org = 'acme' AND card = $1 AND turn = $2 AND attempt < $3",
        "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at)
        VALUES ('acme', $1, $2, $3, 'build', 'main', '{}', now())",
    ] {
        sqlx::query(statement)
            .bind(card.as_uuid())
            .bind(turn)
            .bind(attempt)
            .execute(unit.connection())
            .await
            .unwrap();
    }
}
