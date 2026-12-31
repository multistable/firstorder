// SPDX-License-Identifier: Apache-2.0
//! The signature that an engine keeps beside a work order, on Postgres, held to each clause of the port's suite; and the migration that keeps it: what is read after it of the offers (of an attempt) that a release before left, what it grants, and the half of a signature that the table refuses.

use firstorder_flow_infrastructure::{HISTORY, fits, migrate};
use flow_ports::Attempts as _;
use flow_ports::suite::{self, Stores as _};
use pg::{Failure as Postgres, Fit, TestDatabase, Unmigrated};

use crate::empty::{DatabaseRole, Empty, ours, texts};

/// An offer (of an attempt) is found by no claim until the engine keeps a signature of its work order's own text, and is then handed with it.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role, since the clause calls the attempts' side and the pools' side, which run as two.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_offer_is_found_once_its_engine_signed_it() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::an_offer_is_found_once_its_engine_signed_it(&empty).await;
    empty.remove().await.unwrap();
}

/// A work order that is written anew has no signature until it is signed itself, and was offered when the one before it was.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role, since the clause calls the attempts' side and the pools' side, which run as two.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_order_written_anew_has_no_signature() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::an_order_written_anew_has_no_signature(&empty).await;
    empty.remove().await.unwrap();
}

/// The cards of an organisation whose offers (of an attempt) no pool claimed and no engine signed are read once each, by their ids, and no other's.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the platform's database role, as which the engine looks for them.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_cards_of_the_offers_that_no_engine_signed_are_read_once_by_their_ids() {
    let empty = Empty::create().await.unwrap();
    suite::the_cards_of_the_offers_that_no_engine_signed_are_read_once_by_their_ids(&empty).await;
    empty.remove().await.unwrap();
}

/// The offers (of an attempt) that a release before this one left, which signs none, are read as unsigned once this one's migrations ran, for the engine that claims the lease to sign, and the run itself changes when no card is due: the engines of that release still work beside it, and leave such offers after it too. That release ran the migrations after the fourteenth, which it did not have, and the fourteenth runs after them.
///
/// Scenario: an empty database runs each of the flow's migrations but the fourteenth, and is given by hand the attempts of four cards: offers of the card 1, which has no due time, of the card 2, due in the year 2200 and failing since the year 2000, and of the card 3, due in the year 2000; and one of the card 4 that a pool claimed, due in the year 2200. It then runs every migration, and whether the history fits them is read before that run and after it; the cards of the unsigned offers are read, as the platform's database role, and then the due times.
///
/// Expected behavior:
/// - the fourteenth alone has not run before, and after the run each has;
/// - the cards 1, 2 and 3 have an unsigned offer, and the card 4 has none;
/// - each card is due when it was, and failing since when it was: the card 1 at no time.
#[tokio::test]
async fn the_offers_that_a_release_before_left_are_read_as_unsigned() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty.migrated_without(14).await.unwrap();
    let before = fits(empty.database()).await.unwrap();
    empty
        .kept(
            "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, runner, heard_at)
            SELECT 'acme', ('00000000-0000-0000-0000-00000000000' || card)::uuid, 1, 1, 'build', 'main', '{}', now(), runner, heard::timestamptz
            FROM (VALUES
                (1, NULL, NULL),
                (2, NULL, NULL),
                (3, NULL, NULL),
                (4, 'one', '2026-12-20 10:00:00+00')
            ) AS made (card, runner, heard);
            INSERT INTO runs (org, card, due_at, failing_since) VALUES
                ('acme', '00000000-0000-0000-0000-000000000002', '2200-01-01 00:00:00+00', '2000-01-01 00:00:00+00'),
                ('acme', '00000000-0000-0000-0000-000000000003', '2000-01-01 00:00:00+00', NULL),
                ('acme', '00000000-0000-0000-0000-000000000004', '2200-01-01 00:00:00+00', NULL)",
        )
        .await
        .unwrap();
    migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();
    let after = fits(empty.database()).await.unwrap();
    let unit = ours(empty.served()).begin().await.unwrap();
    let (unit, unsigned) = empty.attempts().unsigned(unit).await.unwrap();
    empty.finish(unit).await;
    let due = texts(
        &empty,
        "SELECT concat_ws(' ', right(card::text, 1), to_char(due_at AT TIME ZONE 'UTC', 'YYYY'),
            'failing', coalesce(to_char(failing_since AT TIME ZONE 'UTC', 'YYYY'), 'never'))
        FROM runs ORDER BY 1",
    )
    .await;
    empty.remove().await.unwrap();

    let owed = Fit::Behind { versions: vec![14] };
    assert_eq!((before, after), (owed, Fit::Fits));
    let unsigned: Vec<_> = unsigned.iter().map(ToString::to_string).collect();
    let cards = [1, 2, 3].map(|n| format!("00000000-0000-0000-0000-{n:012}"));
    assert_eq!(unsigned, cards);
    assert_eq!(
        due,
        [
            "2 2200 failing 2000",
            "3 2000 failing never",
            "4 2200 failing never",
        ]
    );
}

/// The migration that grants the platform's database role the write of a signature is refused, on a database that ran those before it, where its run is not told that role's name; and it keeps nothing, so that a later run told it grants that write, and refuses the half of a signature.
///
/// Scenario: an empty database runs the flow's migrations before the fourteenth, told both names; then every migration, told only the callers'; then the versions that ran are read; then every migration is run, told both, after which an offer is made by hand, and the platform's database role writes by hand, bound to `acme`, a key with no signature beside its work order, then a signature with no key, and then both.
///
/// Expected behavior:
/// - the second run is refused, with the code of a raised exception, `P0001`, and the sentence that says what to tell it, and the history does not hold the fourteenth;
/// - the third runs; each half is refused with the code of a check that a row breaks, `23514`, and both together are written.
#[tokio::test]
async fn a_run_that_grants_the_platform_the_signature_untold_is_refused_and_keeps_nothing() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty.migrated_below(14).await.unwrap();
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
        "UPDATE attempts SET signed_by = 'a-key'",
        "UPDATE attempts SET signature = 'a-signature'",
        "UPDATE attempts SET signed_by = 'a-key', signature = 'a-signature'",
    ] {
        let mut unit = ours(empty.served()).begin().await.unwrap();
        let done = sqlx::query(statement).execute(unit.connection()).await;
        let done = done.map(|done| done.rows_affected());
        written.push(done.map_err(|error| TestDatabase::code(&Postgres::of(&error))));
    }
    empty.remove().await.unwrap();

    assert_eq!(untold, Err(Unmigrated::Failed(Postgres::Reported {
        code: Some("P0001".to_owned()),
        words: "The flow's migrations grant the platform's database role the write of a work order's signature, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow's `migrate` sets from its `DatabaseRoles`.".to_owned(),
    })));
    assert!(!versions.contains(&14), "{versions:?}");
    let broken = || Err("23514".to_owned());
    assert_eq!(written, [broken(), broken(), Ok(1)]);
}
