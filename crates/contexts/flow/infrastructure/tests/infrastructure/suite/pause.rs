// SPDX-License-Identifier: Apache-2.0
//! The cards that an organisation's pause concerns on Postgres, held to their clauses, on a fresh database of the flow's shape; and what only Postgres shows of a pause: a line that is none, and a run untold of the migration that keeps what a pause stops and a resume wakes.

use firstorder_flow_infrastructure::{HISTORY, migrate};
use flow_ports::suite::{self, Stores as _, at};
use flow_ports::{Attempts as _, Failure, Pools as _};
use pg::{Failure as Postgres, TestDatabase, Unmigrated};

use crate::empty::{DatabaseRole, Empty, ours};

/// A card that a pause kept back is due once its organisation is resumed, once, and no other card is, by the row rule, and by the store's own filters where none binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the platform's database role; and again on another, as the migrations' database role, which no row rule binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists, on both.
#[tokio::test]
async fn a_card_that_a_pause_kept_back_is_made_due_once_and_no_other_is() {
    for role in [DatabaseRole::Platform, DatabaseRole::Migrations] {
        let empty = Empty::create_as(role).await.unwrap();
        suite::a_card_that_a_pause_kept_back_is_made_due_once_and_no_other_is(&empty).await;
        empty.remove().await.unwrap();
    }
}

/// Each card that has an attempt is made due by one call, and no other card is, by the row rule, and by the store's own filters where none binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the platform's database role; and again on another, as the migrations' database role, which no row rule binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists, on both.
#[tokio::test]
async fn each_card_that_has_an_attempt_is_made_due_and_no_other_is() {
    for role in [DatabaseRole::Platform, DatabaseRole::Migrations] {
        let empty = Empty::create_as(role).await.unwrap();
        suite::each_card_that_has_an_attempt_is_made_due_and_no_other_is(&empty).await;
        empty.remove().await.unwrap();
    }
}

/// A pause whose line is no line's number is `Corrupt` for whoever reads it.
///
/// Scenario: as the migrations' database role, `acme` is kept as paused by hand, by the line 0. As the callers' database role, a unit locks the organisation's row, another shares it, and a third reads the line by which the organisation is paused.
///
/// Expected behavior:
/// - each of the three is `Corrupt`, saying that 0 is no line's number.
#[tokio::test]
async fn a_pause_by_no_line_is_corrupt() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    empty
        .kept(
            "INSERT INTO organisation_flow (org, paused_since, paused_by, paused_line)
            VALUES ('acme', now(), gen_random_uuid(), 0)",
        )
        .await
        .unwrap();
    let pools = empty.pools();
    let unit = empty.begin(at(0, 0)).await;
    let locked = pools.lock_organisation(unit).await.err();
    let unit = empty.begin(at(0, 0)).await;
    let shared = pools.share_organisation(unit).await.err();
    let unit = empty.begin(at(0, 0)).await;
    let read = empty.attempts().pause_line(unit).await.err();
    empty.remove().await.unwrap();

    let corrupt = Some(Failure::Corrupt(
        "The line of the organisation's pause, 0, is no line's number.".to_owned(),
    ));
    assert_eq!([locked, shared, read], [&corrupt; 3].map(Clone::clone));
}

/// The migration that keeps what a pause stops and a resume wakes is refused, on a database that ran those before it, where its run is not told both of the flow's database roles' names; and it keeps nothing, so that a later run told them grants the callers' the stop of an attempt and the platform's the read of a pause's line, and leaves the row of an organisation that was never paused as it was.
///
/// Scenario: an empty database runs the flow's migrations before the twenty-second, told both names, and `acme`'s row is kept by hand, with no pause; then every migration is run, told only the callers' name, and told only the platform's; then the versions that ran are read; then every migration is run, told both, after which, bound to `acme`, the callers' database role marks each attempt as stopped by hand, where there is none, and the platform's reads the line of `acme`'s pause.
///
/// Expected behavior:
/// - the second run and the third are refused, with the code of a raised exception, `P0001`, and the sentence that says what to tell it, and the history holds those before the twenty-second;
/// - the fourth runs, the mark is let through, and the read finds `acme`'s row.
#[tokio::test]
async fn a_run_that_grants_what_a_pause_keeps_untold_is_refused_and_keeps_nothing() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty.migrated_below(22).await.unwrap();
    empty
        .kept("INSERT INTO organisation_flow (org) VALUES ('acme')")
        .await
        .unwrap();
    let before = empty.versions().await.unwrap();
    let told = TestDatabase::ROLES.told();
    let callers_alone = pg::migrate(empty.database(), HISTORY, sqlx::migrate!(), &told[..1]).await;
    let platform_alone = pg::migrate(empty.database(), HISTORY, sqlx::migrate!(), &told[1..]).await;
    let versions = empty.versions().await.unwrap();
    migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();
    let callers = empty.callers();
    let mut done = Vec::new();
    for (role, statement) in [
        (&callers, "UPDATE attempts SET stopped_at = now()"),
        (
            empty.served(),
            "SELECT paused_line FROM organisation_flow WHERE org = 'acme'",
        ),
    ] {
        let mut unit = ours(role).begin().await.unwrap();
        let ran = sqlx::query(statement).execute(unit.connection()).await;
        let rows = ran.map(|ran| ran.rows_affected());
        done.push(rows.map_err(|error| TestDatabase::code(&Postgres::of(&error))));
    }
    empty.remove().await.unwrap();

    let refused = Err(Unmigrated::Failed(Postgres::Reported {
        code: Some("P0001".to_owned()),
        words: "The flow's migrations grant the callers' database role the line of a pause and the stop of an attempt, and the platform's the line of a pause, and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow's `migrate` sets from its `DatabaseRoles`.".to_owned(),
    }));
    assert_eq!([callers_alone, platform_alone], [refused.clone(), refused]);
    assert_eq!(versions, before);
    assert_eq!(done, [Ok(0), Ok(1)]);
}
