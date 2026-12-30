// SPDX-License-Identifier: Apache-2.0
//! What only Postgres shows of organisations kept apart: the platform's database role reaches an organisation's places, due times and effects in that organisation's transactions alone, and reads every organisation's, and writes none, in a transaction bound to none; it reaches an organisation's attempts in that organisation's transactions alone; and the engine's place and the cards' due times that a release before this one kept are the organisation `local`'s, and that release keeps no due time on a database that this one migrated.

use firstorder_flow_infrastructure::HISTORY;
use flow_ports::suite::{Stores, at, card};
use flow_ports::{Cell, Store};
use pg::{Failure as Postgres, TestDatabase, Transaction};
use sqlx::migrate::Migrator;
use wire::access::OrganisationId;
use wire::board::Seq;

use crate::empty::{Empty, bound};

/// Returns the organisation's id `text`.
fn id(text: &str) -> OrganisationId {
    text.parse().unwrap()
}

/// The engine's places, the cards' due times and the effects are reached, by the platform's database role, in their organisation's transactions alone; in a transaction bound to none, it reads every organisation's, and writes none.
///
/// Scenario: as the platform's database role, a transaction bound to `acme` keeps its place at the line 1, its card 1 due and an effect that the card owes, and one bound to `beta` its place at the line 2 and as much. The platform's database role then reads every place, every due time and every effect by hand, in a transaction bound to `acme`, in one bound to `beta` and in one bound to none. Last, in a transaction bound to none and in one bound to `acme`, it moves `beta`'s place, its due times and its effects, and keeps a place of `beta`'s.
///
/// Expected behavior:
/// - bound to `acme`, it reads `acme`'s place, card and effect alone; bound to `beta`, `beta`'s alone; bound to none, both organisations';
/// - in either of the last two, each move reaches no row, and the keeping is refused by the row rule, with the code of a right not held, `42501`.
#[tokio::test]
async fn the_platform_reaches_an_organisations_rows_in_its_transactions_alone_and_reads_all_bound_to_none()
 {
    let empty = Empty::create().await.unwrap();
    for (org, kept) in [
        (
            "acme",
            "INSERT INTO places (org, followed) VALUES ('acme', 1);
            INSERT INTO runs (org, card, due_at) VALUES ('acme', '00000000-0000-0000-0000-000000000001', now());
            INSERT INTO effects (org, id, card, kind, due_at) VALUES ('acme', '00000000-0000-0000-0000-000000000011', '00000000-0000-0000-0000-000000000001', 1, now())",
        ),
        (
            "beta",
            "INSERT INTO places (org, followed) VALUES ('beta', 2);
            INSERT INTO runs (org, card, due_at) VALUES ('beta', '00000000-0000-0000-0000-000000000001', now());
            INSERT INTO effects (org, id, card, kind, due_at) VALUES ('beta', '00000000-0000-0000-0000-000000000012', '00000000-0000-0000-0000-000000000001', 1, now())",
        ),
    ] {
        empty.kept_in(org, kept).await.unwrap();
    }
    let read = "SELECT org, followed::text FROM places
        UNION ALL SELECT org, card::text FROM runs
        UNION ALL SELECT org, id::text FROM effects ORDER BY 1, 2";
    let mut rows = Vec::new();
    for key in [Some("acme"), Some("beta"), None] {
        let mut reading = match key {
            Some(key) => bound(empty.served(), &id(key)).begin().await.unwrap(),
            None => empty.served().begin().await.unwrap(),
        };
        let found: Vec<(String, String)> = sqlx::query_as(read)
            .fetch_all(reading.connection())
            .await
            .unwrap();
        rows.push(found);
    }
    let unbound = written(empty.served().begin().await.unwrap()).await;
    let in_acme = written(bound(empty.served(), &id("acme")).begin().await.unwrap()).await;
    empty.remove().await.unwrap();

    let row = |org: &str, value: &str| (org.to_owned(), value.to_owned());
    let first = "00000000-0000-0000-0000-000000000001";
    let owed = "00000000-0000-0000-0000-00000000001";
    let rows_of = |org, n| {
        let owed = format!("{owed}{n}");
        vec![row(org, first), row(org, &owed), row(org, n)]
    };
    let (acme, beta) = (rows_of("acme", "1"), rows_of("beta", "2"));
    assert_eq!(rows, [acme.clone(), beta.clone(), [acme, beta].concat()]);
    let refused = (vec![0; 3], Some("42501".to_owned()));
    assert_eq!((unbound, in_acme), (refused.clone(), refused));
}

/// In `writing`, moves `beta`'s place, its cards' due times and its effects, then keeps a place of `beta`'s at the line 3, and returns how many rows each move reached and the code with which the keeping was refused, where it was.
async fn written(mut writing: Transaction) -> (Vec<u64>, Option<String>) {
    let mut moved = Vec::new();
    for statement in [
        "UPDATE places SET followed = 9 WHERE org = 'beta'",
        "UPDATE runs SET due_at = NULL WHERE org = 'beta'",
        "UPDATE effects SET tries = 9 WHERE org = 'beta'",
    ] {
        let done = sqlx::query(statement)
            .execute(writing.connection())
            .await
            .unwrap();
        moved.push(done.rows_affected());
    }
    let kept = sqlx::query("INSERT INTO places (org, followed) VALUES ('beta', 3)")
        .execute(writing.connection())
        .await
        .err()
        .map(|error| TestDatabase::code(&Postgres::of(&error)));
    (moved, kept)
}

/// The attempts are reached, by the platform's database role, in their organisation's transactions alone, bound to none among them: no statement of its reads, stops or removes another organisation's, and none makes one.
///
/// Scenario: as the migrations' database role, a claimed attempt of `acme`'s card 1 is made by hand. The platform's database role then reads every attempt by hand, stops every one, makes one of `acme`'s card 2, each statement naming no organisation but the last, in a transaction bound to `beta`, and in one bound to none; and removes every one in another of each. Last, it reads them bound to `acme`.
///
/// Expected behavior:
/// - bound to `beta` or to none, the read, the stop and the removal reach no row, and the making is refused by the row rule, with the code of a right not held, `42501`;
/// - bound to `acme`, it reads the one attempt.
#[tokio::test]
async fn the_platform_reaches_an_organisations_attempts_in_its_transactions_alone() {
    let empty = Empty::create().await.unwrap();
    empty
        .kept(
            "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, runner, heard_at)
            VALUES ('acme', '00000000-0000-0000-0000-000000000001', 1, 1, 'build', 'main', '{}', now(), 'one', now())",
        )
        .await
        .unwrap();
    let mut reached = Vec::new();
    for key in [Some("beta"), None] {
        for statements in [
            [
                "SELECT FROM attempts",
                "UPDATE attempts SET stopped_at = now()",
                "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at)
                VALUES ('acme', '00000000-0000-0000-0000-000000000002', 1, 1, 'build', 'main', '{}', now())",
            ]
            .as_slice(),
            &["DELETE FROM attempts"],
        ] {
            let mut unit = match key {
                Some(key) => bound(empty.served(), &id(key)).begin().await.unwrap(),
                None => empty.served().begin().await.unwrap(),
            };
            for statement in statements {
                let done = sqlx::query(*statement).execute(unit.connection()).await;
                let done = done.map(|done| done.rows_affected());
                reached.push(done.map_err(|error| TestDatabase::code(&Postgres::of(&error))));
            }
        }
    }
    let mut reading = bound(empty.served(), &id("acme")).begin().await.unwrap();
    let ours: i64 = sqlx::query_scalar("SELECT count(*) FROM attempts")
        .fetch_one(reading.connection())
        .await
        .unwrap();
    drop(reading);
    empty.remove().await.unwrap();

    let in_each = [Ok(0), Ok(0), Err("42501".to_owned()), Ok(0)];
    assert_eq!(reached, [in_each.clone(), in_each].concat());
    assert_eq!(ours, 1);
}

/// The callers' database role reaches an organisation's attempts in that organisation's transactions alone, whatever its statement says.
///
/// Scenario: as the migrations' database role, a claimed attempt of `acme`'s card 1 is made by hand. The callers' database role then reads every attempt by hand, and lists every one, each statement naming no organisation, in a transaction bound to `beta`, in one bound to none and in one bound to `acme`.
///
/// Expected behavior:
/// - bound to `beta` or to none, neither reaches a row;
/// - bound to `acme`, each reaches the one attempt.
#[tokio::test]
async fn the_callers_reach_an_organisations_attempts_in_its_transactions_alone() {
    let empty = Empty::create().await.unwrap();
    empty
        .kept(
            "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, runner, heard_at)
            VALUES ('acme', '00000000-0000-0000-0000-000000000001', 1, 1, 'build', 'main', '{}', now(), 'one', now())",
        )
        .await
        .unwrap();
    let callers = empty.callers();
    let mut reached = Vec::new();
    for key in [Some("beta"), None, Some("acme")] {
        let mut unit = match key {
            Some(key) => bound(&callers, &id(key)).begin().await.unwrap(),
            None => callers.begin().await.unwrap(),
        };
        for statement in ["SELECT FROM attempts", "UPDATE attempts SET listed = true"] {
            let done = sqlx::query(statement).execute(unit.connection()).await;
            reached.push(done.unwrap().rows_affected());
        }
    }
    empty.remove().await.unwrap();

    assert_eq!(reached, [0, 0, 0, 0, 1, 1]);
}

/// The engine's place and a card's due time that a release before this one kept are the organisation `local`'s, and no other's; and the statement by which that release keeps a due time is refused on a database that this one migrated.
///
/// Scenario: an empty database runs the flow's migrations of the release before this one alone, and is given by hand, as that release keeps them, the engine's place at the line 7 and the card 1 due at 5 s. It then runs every migration of the flow's. The cell's side claims the lease at 0 s; units of `local` and of `beta`, fenced for it, read their places and when their card 1 is due. Last, a transaction of the test's runs the statement by which the release before this one keeps the card 2 due.
///
/// Expected behavior:
/// - in `local`, the place is the line 7, and the card 1 is due at 5 s;
/// - in `beta`, the place is none, and the card 1 is due at no time;
/// - the release before's statement fails with the code of a conflict that no unique key matches, `42P10`.
#[tokio::test]
async fn the_rows_that_a_release_before_kept_are_the_local_organisations() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    let before: Vec<_> = sqlx::migrate!()
        .iter()
        .filter(|migration| migration.version < 2)
        .cloned()
        .collect();
    pg::migrate(
        empty.database(),
        HISTORY,
        Migrator::with_migrations(before),
        &[],
    )
    .await
    .unwrap();
    empty
        .kept(
            "UPDATE fleet SET followed = 7;
            INSERT INTO runs (card, due_at) VALUES ('00000000-0000-0000-0000-000000000001',
                timestamptz '2026-12-20 10:00:05+00')",
        )
        .await
        .unwrap();
    firstorder_flow_infrastructure::migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();

    let number = empty.cell(at(0, 0)).claim().await.unwrap().unwrap().number;
    let mut read = Vec::new();
    for org in [id("local"), id("beta")] {
        let store = empty.store_of(&org);
        let unit = empty.begin_in(org, at(1, 0)).await;
        let unit = store.fence(unit, number).await.unwrap();
        let (unit, place) = store.place(unit).await.unwrap();
        let (_, due) = store.due_at(unit, card(1)).await.unwrap();
        read.push((place, due));
    }
    let mut writing = empty.database().begin().await.unwrap();
    let refused = sqlx::query(
        "INSERT INTO runs (card, due_at) VALUES ('00000000-0000-0000-0000-000000000002', now())
        ON CONFLICT (card) DO UPDATE SET due_at = EXCLUDED.due_at",
    )
    .execute(writing.connection())
    .await
    .err()
    .map(|error| TestDatabase::code(&Postgres::of(&error)));
    drop(writing);
    empty.remove().await.unwrap();

    assert_eq!(read, [(Seq::new(7), Some(at(5, 0))), (None, None)]);
    assert_eq!(refused.as_deref(), Some("42P10"));
}
