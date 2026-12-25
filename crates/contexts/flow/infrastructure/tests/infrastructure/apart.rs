// SPDX-License-Identifier: Apache-2.0
//! What only Postgres shows of organisations kept apart: the engine's place and the cards' due times that a release before this one kept are the organisation `local`'s, and that release keeps no due time on a database that this one migrated.

use std::borrow::Cow;

use firstorder_flow_infrastructure::HISTORY;
use flow_ports::Store;
use flow_ports::suite::{Stores, at, card};
use pg::TestDatabase;
use sqlx::migrate::Migrator;
use wire::access::OrganisationId;
use wire::board::Seq;

use crate::empty::Empty;

/// Returns the organisation's id `text`.
fn id(text: &str) -> OrganisationId {
    text.parse().unwrap()
}

/// The engine's place and a card's due time that a release before this one kept are the organisation `local`'s, and no other's; and the statement by which that release keeps a due time is refused on a database that this one migrated.
///
/// Scenario: an empty database runs the flow's migrations of the release before this one alone, and is given by hand, as that release keeps them, the engine's place at the line 7 and the card 1 due at 5 s. It then runs every migration of the flow's. A unit of `local` claims the lease at 0 s; units of `local` and of `beta`, fenced for it, read their places and when their card 1 is due. Last, a transaction of the test's runs the statement by which the release before this one keeps the card 2 due.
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
    firstorder_flow_infrastructure::migrate(empty.database())
        .await
        .unwrap();

    let local = id("local");
    let store = empty.store_of(&local);
    let (unit, lease) = store
        .claim(empty.begin_in(local.clone(), at(0, 0)).await)
        .await
        .unwrap();
    unit.finish().await.unwrap();
    let number = lease.unwrap().number;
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
    .and_then(sqlx::Error::into_database_error)
    .and_then(|error| error.code().map(Cow::into_owned));
    drop(writing);
    empty.remove().await.unwrap();

    assert_eq!(read, [(Seq::new(7), Some(at(5, 0))), (None, None)]);
    assert_eq!(refused.as_deref(), Some("42P10"));
}
