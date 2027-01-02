// SPDX-License-Identifier: Apache-2.0
//! The readers' side of the store on Postgres, held to each clause of its port's suite, on a fresh database of the flow's shape, as the callers' database role, as which whoever asks why a card waits, or how the organisation stands, is answered; and to what only Postgres shows: the runner (of a pool) that is active and when it was heard of, a row that does not read, and the migration that grants the read of since when a card fails, in whichever order it runs beside those before it.

use firstorder_flow_infrastructure::{HISTORY, migrate};
use flow_domain::{PoolHeard, Slots};
use flow_ports::suite::{self, ORGANISATION, Stores, at, card};
use flow_ports::{Failure, Readers};
use pg::{Failure as Postgres, TestDatabase, Unmigrated};
use sqlx::migrate::Migrator;

use crate::empty::{DatabaseRole, Empty, ours};

/// What no line says of a card is read as the store keeps it.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the readers' side run as the callers' database role, and what it reads kept as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn what_no_line_says_of_a_card_is_read_as_the_store_keeps_it() {
    let empty = Empty::create().await.unwrap();
    suite::what_no_line_says_of_a_card_is_read_as_the_store_keeps_it(&empty).await;
    empty.remove().await.unwrap();
}

/// What no line says of a card is read in its own organisation alone, and in a unit of that organisation's.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the readers' side run as the callers' database role, and what it reads kept as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn what_no_line_says_of_a_card_is_read_in_its_own_organisation_alone() {
    let empty = Empty::create().await.unwrap();
    suite::what_no_line_says_of_a_card_is_read_in_its_own_organisation_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// What no line says of a card is read in its own organisation alone by the store's own statements, as the migrations' database role runs them, which no row rule binds, so that the store's own filters are what keeps the organisations apart.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with every side of the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn what_no_line_says_of_a_card_is_read_in_its_own_organisation_alone_as_the_migrations_role()
{
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::what_no_line_says_of_a_card_is_read_in_its_own_organisation_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// What an organisation's pause has yet to stop is what a pool claimed of its own attempts.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the readers' side run as the callers' database role, and what it reads kept as the platform's.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn what_has_yet_to_stop_is_what_a_pool_claimed() {
    let empty = Empty::create().await.unwrap();
    suite::what_has_yet_to_stop_is_what_a_pool_claimed(&empty).await;
    empty.remove().await.unwrap();
}

/// What an organisation's pause has yet to stop is counted in its own organisation alone by the store's own statement, as the migrations' database role runs it, which no row rule binds, so that the store's own filters are what keeps the organisations apart.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with every side of the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn what_has_yet_to_stop_is_what_a_pool_claimed_as_the_migrations_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::what_has_yet_to_stop_is_what_a_pool_claimed(&empty).await;
    empty.remove().await.unwrap();
}

/// A card's pool says when its active runner was last heard of, and of no other of its runners and of no other pool's; and one whose active runner is none says no time.
///
/// Scenario: as the migrations' database role, three pools are made by hand: `one`, whose runners `first` and `second` were heard of at 1 s and at 2 s and whose active one is `first`; `two`, whose runner `first`, its active one, was heard of at 3 s; and `three`, whose runner `first` was heard of at 4 s and which has none active. An attempt of the card 1 is offered to `one`, of the card 2 to `two`, and of the card 3 to `three`; the card 4 has none. What is unlogged of each is read.
///
/// Expected behavior:
/// - the card 1's pool was heard of at 1 s, and the card 2's at 3 s, each with its own slots of the two kinds;
/// - the card 3's was never heard of;
/// - the card 4's is `one`, the first made.
#[tokio::test]
async fn a_cards_pool_says_when_its_active_runner_was_last_heard_of() {
    let empty = Empty::create().await.unwrap();
    empty
        .kept(
            "INSERT INTO pools (org, id, slots, active) VALUES
                ('acme', 'one', '{\"build\": 1, \"investigate\": 4}', 'first'),
                ('acme', 'two', '{\"build\": 2}', 'first'),
                ('acme', 'three', '{\"build\": 3}', NULL);
            INSERT INTO runners (org, pool, runner, version, build, heard_at) VALUES
                ('acme', 'one', 'first', '1.2.3', 'b', '2026-12-20 10:00:01+00'),
                ('acme', 'one', 'second', '1.2.3', 'b', '2026-12-20 10:00:02+00'),
                ('acme', 'two', 'first', '1.2.3', 'b', '2026-12-20 10:00:03+00'),
                ('acme', 'three', 'first', '1.2.3', 'b', '2026-12-20 10:00:04+00');
            INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at) VALUES
                ('acme', '00000000-0000-0000-0000-000000000001', 1, 1, 'build', 'one', '{}', now()),
                ('acme', '00000000-0000-0000-0000-000000000002', 1, 1, 'build', 'two', '{}', now()),
                ('acme', '00000000-0000-0000-0000-000000000003', 1, 1, 'build', 'three', '{}', now())",
        )
        .await
        .unwrap();
    let acme = ORGANISATION.parse().unwrap();
    let readers = empty.readers_of(&acme);

    let mut pools = Vec::new();
    for number in 1..=4 {
        let unit = empty.begin_for_a_host(&acme).await;
        let (_, unlogged) = readers.unlogged(unit, card(number)).await.unwrap();
        pools.push(unlogged.pool);
    }
    empty.remove().await.unwrap();

    let pool = |build, investigate, heard| {
        let slots = Slots { build, investigate };
        Some(PoolHeard { slots, heard })
    };
    let first = pool(1, 4, Some(at(1, 0)));
    assert_eq!(
        pools,
        [first, pool(2, 0, Some(at(3, 0))), pool(3, 0, None), first]
    );
}

/// What an attempt's row says that its turn does is told only beside the time of a report that counts as heard; and, beside one, a text that no report says is `Corrupt`, by a sentence that holds none of it.
///
/// Scenario: as the migrations' database role, two claimed attempts are made by hand, each of which reported first at 1 s: the card 1's says since then that its turn reads the order, with no time of a last report that counts, as the release before this one leaves it; and the card 2's says a text of 201 characters, with one. What is unlogged of each card is read.
///
/// Expected behavior:
/// - nothing is told as reported of the first;
/// - the second is `Corrupt`, naming the card.
#[tokio::test]
async fn words_that_no_report_kept_are_not_told_and_those_that_do_not_read_are_corrupt() {
    let empty = Empty::create().await.unwrap();
    empty
        .kept(
            "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, runner, heard_at, spend, started_at, doing_at, reported_at, doing)
            SELECT 'acme', ('00000000-0000-0000-0000-00000000000' || card)::uuid, 1, 1, 'build', 'main', '{}', now(), 'one', now(), 0, one, one, reported::timestamptz, doing
            FROM (VALUES
                (1, NULL, 'Reading the order.'),
                (2, '2026-12-20 10:00:01+00', repeat('x', 201))
            ) AS made (card, reported, doing),
            (SELECT timestamptz '2026-12-20 10:00:01+00' AS one) AS at",
        )
        .await
        .unwrap();
    let acme = ORGANISATION.parse().unwrap();
    let readers = empty.readers_of(&acme);

    let mut told = Vec::new();
    for number in [1, 2] {
        let unit = empty.begin_for_a_host(&acme).await;
        let read = readers.unlogged(unit, card(number)).await;
        told.push(read.map(|(_, unlogged)| unlogged.reported));
    }
    empty.remove().await.unwrap();

    let unread = "An attempt of the card `00000000-0000-0000-0000-000000000002` keeps of what its turn does a text that no report says.";
    assert_eq!(told, [Ok(None), Err(Failure::Corrupt(unread.to_owned()))]);
}

/// A pool whose slots are no count is `Corrupt`, and so is a fleet whose row is missing: neither reads as a card that nothing is known of.
///
/// Scenario: as the migrations' database role, a pool of −1 slots of a build is made by hand, and what is unlogged of the card 1 is read; then the fleet's row is deleted, and it is read again.
///
/// Expected behavior:
/// - the first is `Corrupt`, saying the count and naming no pool;
/// - the second is `Corrupt`, saying that the fleet's row is missing.
#[tokio::test]
async fn slots_that_are_no_count_or_a_fleet_with_no_row_are_corrupt() {
    let empty = Empty::create().await.unwrap();
    empty
        .kept("INSERT INTO pools (org, id, slots) VALUES ('acme', 'one', '{\"build\": -1}')")
        .await
        .unwrap();
    let acme = ORGANISATION.parse().unwrap();
    let readers = empty.readers_of(&acme);

    let unit = empty.begin_for_a_host(&acme).await;
    let uncounted = readers.unlogged(unit, card(1)).await.err();
    empty.kept("DELETE FROM fleet").await.unwrap();
    let unit = empty.begin_for_a_host(&acme).await;
    let unkept = readers.unlogged(unit, card(1)).await.err();
    empty.remove().await.unwrap();

    let corrupt = |sentence: &str| Some(Failure::Corrupt(sentence.to_owned()));
    assert_eq!(
        [uncounted, unkept],
        [
            corrupt("A pool keeps -1 slots of a kind, which is no count of slots."),
            corrupt("The fleet's row is missing."),
        ]
    );
}

/// The migration that grants the callers' database role the read of since when a card fails is refused, on a database that ran those before it, where its run is not told that role's name; and it keeps nothing, so that a later run told it grants that read, of the role's own organisation alone, and never that of when a card is due.
///
/// Scenario: an empty database runs the flow's migrations before the nineteenth, told both names; then every migration, told only the platform's; then the versions that ran are read; then every migration is run, told both, and a card of `acme` and one of `beta` are kept by hand as failing, after which the callers' database role reads by hand, bound to `acme`, which cards fail, and when they are due.
///
/// Expected behavior:
/// - the second run is refused, with the code of a raised exception, `P0001`, and the sentence that says what to tell it, and the history holds none past the seventeenth;
/// - the third runs; the callers' database role reads `acme`'s card alone, and the second read is refused, with the code of a right not held, `42501`.
#[tokio::test]
async fn a_run_that_grants_the_callers_since_when_a_card_fails_untold_is_refused_and_keeps_nothing()
{
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty.migrated_below(19).await.unwrap();
    let platforms = &TestDatabase::ROLES.told()[1..];
    let untold = pg::migrate(empty.database(), HISTORY, sqlx::migrate!(), platforms).await;
    let versions = empty.versions().await.unwrap();
    migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();
    empty
        .kept(
            "INSERT INTO runs (org, card, due_at, failing_since) VALUES
                ('acme', '00000000-0000-0000-0000-000000000001', now(), now()),
                ('beta', '00000000-0000-0000-0000-000000000002', now(), now())",
        )
        .await
        .unwrap();
    let mut unit = ours(&empty.callers()).begin().await.unwrap();
    let failing: Vec<(String, String)> =
        sqlx::query_as("SELECT org, card::text FROM runs WHERE failing_since IS NOT NULL")
            .fetch_all(unit.connection())
            .await
            .unwrap();
    let due = sqlx::query("SELECT due_at FROM runs")
        .execute(unit.connection())
        .await
        .map(|read| read.rows_affected())
        .map_err(|error| TestDatabase::code(&Postgres::of(&error)));
    drop(unit);
    empty.remove().await.unwrap();

    assert_eq!(untold, Err(Unmigrated::Failed(Postgres::Reported {
        code: Some("P0001".to_owned()),
        words: "The flow's migrations grant the callers' database role the read of since when the program fails at a card, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow's `migrate` sets from its `DatabaseRoles`.".to_owned(),
    })));
    assert_eq!(
        versions,
        [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17]
    );
    let first = "00000000-0000-0000-0000-000000000001".to_owned();
    assert_eq!(failing, [("acme".to_owned(), first)]);
    assert_eq!(due, Err("42501".to_owned()));
}

/// The migration that grants the callers' database role the read of since when a card fails runs before one that is numbered before it, and that one runs after it: a release that has the later number alone is followed by one that has both.
///
/// Scenario: an empty database runs the flow's migrations but the seventeenth, told both names, and the versions that ran are read; then every migration is run.
///
/// Expected behavior:
/// - the first run ends well, and the history holds the nineteenth and not the seventeenth;
/// - the second ends well, and the history holds both.
#[tokio::test]
async fn the_migration_of_since_when_a_card_fails_runs_before_or_after_one_numbered_before_it() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    let every = sqlx::migrate!();
    let but_one = every.iter().filter(|one| one.version != 17).cloned();
    let but_one = Migrator::with_migrations(but_one.collect());
    let told = TestDatabase::ROLES.told();

    let first = pg::migrate(empty.database(), HISTORY, but_one, &told).await;
    let before = empty.versions().await.unwrap();
    let second = migrate(empty.database(), TestDatabase::ROLES).await;
    let after = empty.versions().await.unwrap();
    empty.remove().await.unwrap();

    assert_eq!((first, second), (Ok(()), Ok(())));
    assert_eq!(
        before,
        [
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 19, 20, 21, 22, 23, 24
        ]
    );
    assert_eq!(
        after,
        [
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 19, 20, 21, 22, 23, 24
        ]
    );
}
