// SPDX-License-Identifier: Apache-2.0
//! The cards that wait for a pool on Postgres, held to their clause, on a fresh database of the flow's shape; and what only Postgres shows of them: what the migration that keeps them makes of the rows that a release before it kept, and a run of it untold.

use std::num::NonZeroU16;

use firstorder_flow_infrastructure::{HISTORY, migrate};
use flow_ports::suite::{self, ORGANISATION, Stores as _, at, card};
use flow_ports::{Cell as _, Store as _};
use pg::{Failure as Postgres, TestDatabase, Unmigrated};
use sqlx::migrate::Migrator;

use crate::empty::{DatabaseRole, Empty, texts};

/// A card whose offer found no pool is due once its organisation has one, and no other card is, by the row rule, and by the store's own filters where none binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the platform's database role; and again on another, as the migrations' database role, which no row rule binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists, on both.
#[tokio::test]
async fn a_card_that_found_no_pool_is_due_once_its_organisation_has_one() {
    for role in [DatabaseRole::Platform, DatabaseRole::Migrations] {
        let empty = Empty::create_as(role).await.unwrap();
        suite::a_card_that_found_no_pool_is_due_once_its_organisation_has_one(&empty).await;
        empty.remove().await.unwrap();
    }
}

/// The migration that keeps which organisations have a pool is refused, as the one that first granted is, on a database that ran those before it, where its run is not told both of the flow's database roles' names; and it keeps nothing, so that a later run told them keeps each organisation that has a pool, and that each card that is due at no time waits for one, and each card of an organisation that has none, which no statement of a release before takes away.
///
/// Scenario: an empty database runs the flow's migrations before the seventeenth, told both names. By hand, as a release before kept them, `acme` has two pools, and `beta` has none; of each, the card 1 is due at no time and the card 2 in the year 2100. Every migration is then run, told only the callers' name, and told only the platform's; and then told both. Last, by the statement by which the release before keeps what a step leaves, `beta`'s card 2 is due at no time. What is due by 0 s is then read by the store: the organisations by the cell's side, and the cards of `acme` by its own store.
///
/// Expected behavior:
/// - the second run and the third are refused, with the code of a raised exception, `P0001`, and the sentence that says what to tell it, and the history holds no seventeenth;
/// - the fourth runs, and keeps that `acme` alone has a pool, and as when its first was made the one time at which it marks the cards that wait, since no pool says its own; `acme`'s card 1 and `beta`'s two cards alone wait for one, and still do last;
/// - no card has a due time that has come, as the release before reads what is due, and by the store `acme` alone is due, by its card 1 alone.
#[tokio::test]
async fn a_run_that_keeps_which_organisations_have_a_pool_untold_is_refused_and_keeps_nothing() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty.migrated_below(17).await.unwrap();
    empty
        .kept(
            "INSERT INTO pools (org, id, slots) VALUES ('acme', 'main', '{}'), ('acme', 'spare', '{}');
            INSERT INTO runs (org, card, due_at) VALUES
            ('acme', '00000000-0000-0000-0000-000000000001', NULL),
            ('acme', '00000000-0000-0000-0000-000000000002', timestamptz '2100-01-01 00:00:00+00'),
            ('beta', '00000000-0000-0000-0000-000000000001', NULL),
            ('beta', '00000000-0000-0000-0000-000000000002', timestamptz '2100-01-01 00:00:00+00')",
        )
        .await
        .unwrap();
    let told = TestDatabase::ROLES.told();
    let every: fn() -> Migrator = || sqlx::migrate!();
    let callers_alone = pg::migrate(empty.database(), HISTORY, every(), &told[..1]).await;
    let platform_alone = pg::migrate(empty.database(), HISTORY, every(), &told[1..]).await;
    let versions = empty.versions().await.unwrap();
    migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();
    let since = "SELECT org || ' ' || (made_at = (SELECT DISTINCT no_pool_at FROM runs WHERE no_pool_at IS NOT NULL))::text FROM pooled";
    let pooled = texts(&empty, since).await;
    empty
        .kept(
            "INSERT INTO runs (org, card, due_at) VALUES ('beta', '00000000-0000-0000-0000-000000000002', NULL)
            ON CONFLICT (org, card) DO UPDATE SET due_at = EXCLUDED.due_at, failing_since = NULL",
        )
        .await
        .unwrap();
    let waiting = "SELECT org || ' ' || right(card::text, 1) FROM runs WHERE no_pool_at IS NOT NULL ORDER BY 1";
    let waiting = texts(&empty, waiting).await;
    let before = texts(&empty, "SELECT org FROM runs WHERE due_at <= now()").await;
    let organisations = empty.cell(at(0, 0)).organisations_due(None).await;
    let ten = NonZeroU16::new(10).unwrap();
    let cards = empty.store().due(at(0, 0), ten).await;
    empty.remove().await.unwrap();

    let refused = Err(Unmigrated::Failed(Postgres::Reported {
        code: Some("P0001".to_owned()),
        words: "The flow's migrations put a row rule on the table of the organisations that have a pool for the callers' database role and for the platform's, and grant to each, and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow's `migrate` sets from its `DatabaseRoles`.".to_owned(),
    }));
    assert_eq!([callers_alone, platform_alone], [refused.clone(), refused]);
    assert!(!versions.contains(&17), "a refused run kept {versions:?}");
    assert_eq!(pooled, ["acme true"]);
    assert_eq!(waiting, ["acme 1", "beta 1", "beta 2"]);
    assert_eq!(before, Vec::<String>::new());
    assert_eq!(organisations, Ok(vec![ORGANISATION.parse().unwrap()]));
    assert_eq!(cards, Ok(vec![card(1)]));
}
