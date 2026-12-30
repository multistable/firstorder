// SPDX-License-Identifier: Apache-2.0
//! What the front reads of the fleet's row, as the callers' database role: the time at which the engine's lease runs out, and nothing else of it; and the migration that grants that read.

use firstorder_flow_infrastructure::{HISTORY, PostgresFleet, migrate};
use flow_ports::suite::{Stores, at};
use flow_ports::{Cell, Failure};
use pg::{Failure as Postgres, TestDatabase, Unmigrated};

use crate::empty::Empty;

/// The callers' database role reads when the lease runs out, in whole seconds by the clock by which the lease was written, whether it stands, was renewed or was given back, and waits for no engine; and none where no engine ever had one.
///
/// Scenario: on an empty database of the flow's shape, as the callers' database role, when the lease runs out is read before any claim; after the cell's side claims it at 0.999999 s past 20 December 2026, 10:00:00 UTC; after it renews it at 10 s; while a claim at 100 s holds the fleet's row in a unit that is not kept; and after the lease is given back at 20 s.
///
/// Expected behavior:
/// - before any claim there is none;
/// - after the claim it is 45 s past that instant, 1797760845 s since 1970, with what is finer than a second dropped;
/// - after the renewal it is 55 s past it, 1797760855, and the same while the claim that is not kept holds the row;
/// - after the give-back it is the time of the give-back, 20 s past it, 1797760820.
#[tokio::test]
async fn the_callers_read_when_the_lease_runs_out_and_wait_for_no_engine() {
    let empty = Empty::create().await.unwrap();
    let fleet = PostgresFleet::new(empty.callers());

    let never = fleet.runs_out().await;
    let claimed = empty.cell(at(0, 999_999)).claim().await.unwrap().unwrap();
    let stands = fleet.runs_out().await;
    empty.cell(at(10, 0)).renew(claimed.number).await.unwrap();
    let renewed = fleet.runs_out().await;
    let (claiming, _) = empty.claiming(at(100, 0)).await;
    let beside = fleet.runs_out().await;
    drop(claiming);
    let back = empty.cell(at(20, 0)).give_back(claimed.number).await;
    let given_back = fleet.runs_out().await;
    empty.remove().await.unwrap();

    assert_eq!(never, Ok(None));
    assert_eq!(stands, Ok(Some(1_797_760_845)));
    assert_eq!(renewed, Ok(Some(1_797_760_855)));
    assert_eq!(beside, Ok(Some(1_797_760_855)));
    assert_eq!(back, Ok(()));
    assert_eq!(given_back, Ok(Some(1_797_760_820)));
}

/// The fleet's row missing is `Corrupt` for the read of when the lease runs out, and never read as a lease that no engine ever had.
///
/// Scenario: the fleet's row is deleted by hand, and the callers' database role reads when the lease runs out.
///
/// Expected behavior:
/// - the read is `Corrupt`, saying that the fleet's row is missing.
#[tokio::test]
async fn the_fleets_row_missing_is_corrupt_for_the_read_of_when_the_lease_runs_out() {
    let empty = Empty::create().await.unwrap();
    empty.kept("DELETE FROM fleet").await.unwrap();

    let read = PostgresFleet::new(empty.callers()).runs_out().await;
    empty.remove().await.unwrap();

    let missing = Failure::Corrupt("The fleet's row is missing.".to_owned());
    assert_eq!(read, Err(missing));
}

/// The migration that grants the callers' database role the read of when the lease runs out is refused, on a database that ran those before it, where its run is not told that role's name; and it keeps nothing, so that a later run told it grants that read, and no other of the fleet's row.
///
/// Scenario: an empty database runs the flow's migrations before the twelfth, told both names; then every migration, told only the platform's; then the versions that ran are read; then every migration is run, told both, after which the callers' database role reads when the lease runs out, and by hand the lease's number.
///
/// Expected behavior:
/// - the second run is refused, with the code of a raised exception, `P0001`, and the sentence that says what to tell it, and the history holds the first eleven;
/// - the third runs; the callers' database role reads that no engine ever had the lease, and the read of its number is refused, with the code of a right not held, `42501`.
#[tokio::test]
async fn a_run_that_grants_the_callers_when_the_lease_runs_out_untold_is_refused_and_keeps_nothing()
{
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty.migrated_below(12).await.unwrap();
    let platforms = &TestDatabase::ROLES.told()[1..];
    let untold = pg::migrate(empty.database(), HISTORY, sqlx::migrate!(), platforms).await;
    let versions = empty.versions().await.unwrap();
    migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();
    let runs_out = PostgresFleet::new(empty.callers()).runs_out().await;
    let mut reading = empty.callers().begin().await.unwrap();
    let number = sqlx::query("SELECT engine FROM fleet")
        .execute(reading.connection())
        .await
        .map(|read| read.rows_affected())
        .map_err(|error| TestDatabase::code(&Postgres::of(&error)));
    drop(reading);
    empty.remove().await.unwrap();

    assert_eq!(untold, Err(Unmigrated::Failed(Postgres::Reported {
        code: Some("P0001".to_owned()),
        words: "The flow's migrations grant the callers' database role the read of when the engine's lease runs out, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow's `migrate` sets from its `DatabaseRoles`.".to_owned(),
    })));
    assert_eq!(versions, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
    assert_eq!(runs_out, Ok(None));
    assert_eq!(number, Err("42501".to_owned()));
}
