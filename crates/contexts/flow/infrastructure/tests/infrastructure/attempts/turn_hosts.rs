// SPDX-License-Identifier: Apache-2.0
//! The turn hosts' side of the store on Postgres, held to each clause of its port's suite, on a fresh database of the flow's shape, as the callers' database role, as which a turn host's request is judged; and to what only Postgres shows: the columns that a report keeps, and the rows that do not read.

use std::num::NonZeroU32;

use flow_ports::suite::{self, ORGANISATION, Stores, at, card};
use flow_ports::{Failure, TurnHosts};
use wire::flow::{AttemptNumber, AttemptRef, Doing, ReportCall, Spend, TurnNumber, UsdMicros};

use crate::empty::{DatabaseRole, Empty, texts};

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

/// A report is kept on its attempt beside those before it, and a unit that is dropped keeps none.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the turn hosts' side run as the callers' database role, and what it reads kept as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_report_is_kept_on_its_attempt_beside_those_before_it() {
    let empty = Empty::create().await.unwrap();
    suite::a_report_is_kept_on_its_attempt_beside_those_before_it(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit that locks an attempt alone waits for each that holds it, and is waited for, and each reads what the one before kept.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the turn hosts' side run as the callers' database role, and what it reads kept as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_unit_that_locks_an_attempt_alone_waits_for_each_that_holds_it() {
    let empty = Empty::create().await.unwrap();
    suite::a_unit_that_locks_an_attempt_alone_waits_for_each_that_holds_it(&empty).await;
    empty.remove().await.unwrap();
}

/// A report is kept in its own organisation alone, where another has an attempt of the same card's id, turn and number; and a unit that is not bound to the store's organisation is misused.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the turn hosts' side run as the callers' database role, and what it reads kept as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_report_is_kept_in_its_own_organisation_alone() {
    let empty = Empty::create().await.unwrap();
    suite::a_report_is_kept_in_its_own_organisation_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// A report is kept in its own organisation alone by the store's own statements, as the migrations' database role runs them, which no row rule binds, so that the store's own filters and refusals are what keeps the organisations apart.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with every side of the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_report_is_kept_in_its_own_organisation_alone_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_report_is_kept_in_its_own_organisation_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// The lock of an attempt alone, or a report, out of the unit's order is `Misused`, and the order that the port states is not.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the turn hosts' side run as the callers' database role, and what it reads kept as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_report_out_of_the_units_order_is_misused() {
    let empty = Empty::create().await.unwrap();
    suite::a_report_out_of_the_units_order_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// An attempt that a report marks as stopped is leaving since the first mark, whether that is a report's or the engine's.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the turn hosts' side run as the callers' database role, and what it reads kept as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_attempt_marked_as_stopped_stays_stopped_since_the_first_mark() {
    let empty = Empty::create().await.unwrap();
    suite::an_attempt_marked_as_stopped_stays_stopped_since_the_first_mark(&empty).await;
    empty.remove().await.unwrap();
}

/// A mark that an attempt is stopped is kept in its own organisation, in the unit's order alone, by the row rule, and by the store's own filters and refusals where none binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the turn hosts' side run as the callers' database role, and what it reads kept as the platform's; and again on another, with every side of the store run as the migrations' database role, which no row rule binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists, on both.
#[tokio::test]
async fn a_mark_out_of_its_organisation_or_of_the_units_order_is_misused() {
    for role in [DatabaseRole::Platform, DatabaseRole::Migrations] {
        let empty = Empty::create_as(role).await.unwrap();
        suite::a_mark_out_of_its_organisation_or_of_the_units_order_is_misused(&empty).await;
        empty.remove().await.unwrap();
    }
}

/// An attempt's row says what its turn does now, and when a report last said so, what the attempt has spent, and when it reported first: a report that does not say what the turn does leaves that as it stands, with its time.
///
/// Scenario: as the migrations' database role, one claimed attempt of the card 1 is made by hand. It reports three times, each in a unit of the callers' database role: at 2 s that it spent nothing, with nothing of what it does; at 3 s and 7 µs that it reads the order and spent 5; and at 4 s that it spent 9, with nothing of what it does. The row is read by hand after each.
///
/// Expected behavior:
/// - after the first, the attempt reported first at 2 s and spent 0, and its row says nothing of what the turn does;
/// - after the second, it does so since 3 s and 7 µs, and spent 5, and the first report stands at 2 s;
/// - after the third, it spent 9, and all else stands but when it was heard of, which is each report's own time.
#[tokio::test]
async fn an_attempts_row_says_what_its_reports_said() {
    let empty = Empty::create().await.unwrap();
    empty
        .kept(
            "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, runner, heard_at)
            VALUES ('acme', '00000000-0000-0000-0000-000000000001', 1, 1, 'build', 'main', '{}', now(), 'one', now())",
        )
        .await
        .unwrap();
    let acme = ORGANISATION.parse().unwrap();
    let hosts = empty.hosts_of(&acme);
    let attempt = AttemptRef {
        card: card(1),
        turn: TurnNumber::FIRST,
        attempt: AttemptNumber::FIRST,
    };

    let mut rows = Vec::new();
    for (doing, spent, made) in [
        (None, 0, at(2, 0)),
        (Some("Reading the order."), 5, at(3, 7)),
        (None, 9, at(4, 0)),
    ] {
        let report = ReportCall {
            doing: doing.map(|doing: &str| Doing::try_from(doing.to_owned()).unwrap()),
            spend: Spend {
                usd_micros: UsdMicros::new(spent).unwrap(),
            },
        };
        let unit = empty.begin_for_a_host(&acme).await;
        let (unit, _) = hosts.lock_attempt(unit, attempt).await.unwrap();
        let unit = hosts.keep_report(unit, attempt, &report, made).await;
        empty.finish(unit.unwrap()).await;
        let mut row = texts(
            &empty,
            "SELECT concat_ws(' | ', to_char(started_at AT TIME ZONE 'UTC', 'SS.US'), spend,
                to_char(heard_at AT TIME ZONE 'UTC', 'SS.US'),
                to_char(doing_at AT TIME ZONE 'UTC', 'SS.US'), doing)
            FROM attempts",
        )
        .await;
        rows.append(&mut row);
    }
    empty.remove().await.unwrap();

    assert_eq!(
        rows,
        [
            "02.000000 | 0 | 02.000000",
            "02.000000 | 5 | 03.000007 | 03.000007 | Reading the order.",
            "02.000000 | 9 | 04.000000 | 03.000007 | Reading the order.",
        ]
    );
}

/// An attempt whose row holds a spend that is no amount is `Corrupt`, as it is shared and as it is locked alone.
///
/// Scenario: as the migrations' database role, two claimed attempts of the card 1 are made by hand: that of the turn 1 spent −1, and that of the turn 2 9007199254740992, one past the greatest amount. A unit of its own shares each, and another locks each alone.
///
/// Expected behavior:
/// - each of the four is `Corrupt`, saying the card and the spend.
#[tokio::test]
async fn an_attempt_whose_spend_is_no_amount_is_corrupt() {
    let empty = Empty::create().await.unwrap();
    empty
        .kept(
            "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, runner, heard_at, spend, started_at)
            SELECT 'acme', '00000000-0000-0000-0000-000000000001', turn, 1, 'build', 'main', '{}', now(), 'one', now(), spend, now()
            FROM (VALUES (1, -1), (2, 9007199254740992)) AS made (turn, spend)",
        )
        .await
        .unwrap();
    let acme = ORGANISATION.parse().unwrap();
    let hosts = empty.hosts_of(&acme);

    let mut met = Vec::new();
    for turn in [1, 2] {
        let attempt = AttemptRef {
            card: card(1),
            turn: TurnNumber::new(NonZeroU32::new(turn).unwrap()),
            attempt: AttemptNumber::FIRST,
        };
        let unit = empty.begin_for_a_host(&acme).await;
        let shared = hosts.share_attempt(unit, attempt).await.err();
        let unit = empty.begin_for_a_host(&acme).await;
        let locked = hosts.lock_attempt(unit, attempt).await.err();
        met.push([shared, locked]);
    }
    empty.remove().await.unwrap();

    let corrupt = |spend: &str| {
        let sentence = format!(
            "An attempt of the card `00000000-0000-0000-0000-000000000001` keeps a spend of {spend}, which is no amount."
        );
        let failure = Some(Failure::Corrupt(sentence));
        [failure.clone(), failure]
    };
    assert_eq!(met, [corrupt("-1"), corrupt("9007199254740992")]);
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
