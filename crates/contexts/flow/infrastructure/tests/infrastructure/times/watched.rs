// SPDX-License-Identifier: Apache-2.0
//! What the front reads of the fleet's row, as the callers' database role: the time at which the engine's lease runs out, and how many of the engine's beats failed, one after another, with the two migrations that grant those reads. The two times that it reads beside them are held in `oldest`.

use firstorder_flow_infrastructure::{Fleet, HISTORY, PostgresFleet, migrate};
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
    let runs_out = async || fleet.read().await.map(|fleet| fleet.runs_out);

    let never = runs_out().await;
    let claimed = empty.cell(at(0, 999_999)).claim().await.unwrap().unwrap();
    let stands = runs_out().await;
    let renewal = empty.cell(at(10, 0)).renew(claimed.number, 0).await;
    let renewed = runs_out().await;
    let (claiming, _) = empty.claiming(at(100, 0)).await;
    let beside = runs_out().await;
    drop(claiming);
    let back = empty.cell(at(20, 0)).give_back(claimed.number).await;
    let given_back = runs_out().await;
    empty.remove().await.unwrap();

    assert_eq!(never, Ok(None));
    assert_eq!(stands, Ok(Some(1_797_760_845)));
    assert_eq!(renewal, Ok(Some(at(55, 0))));
    assert_eq!(renewed, Ok(Some(1_797_760_855)));
    assert_eq!(beside, Ok(Some(1_797_760_855)));
    assert_eq!(back, Ok(()));
    assert_eq!(given_back, Ok(Some(1_797_760_820)));
}

/// The callers' database role reads how many of the engine's beats failed, one after another, as the last renewal of its lease wrote it, beside when that lease runs out; a give-back leaves the number, and the next claim takes it to 0.
///
/// Scenario: on an empty database of the flow's shape, as the callers' database role, the fleet's row is read before any claim; after the cell's side claims a lease at 0 s past 20 December 2026, 10:00:00 UTC, and renews it at 10 s after 2 failed beats; after it gives the lease back at 20 s; and after it claims another at 30 s.
///
/// Expected behavior:
/// - before any claim no beat failed, and no engine ever had a lease;
/// - after the renewal 2 beats failed, and the lease runs out 55 s past that instant, at 1797760855 s since 1970;
/// - after the give-back they are 2 still, and the lease ran out at 1797760820;
/// - after the next claim they are 0, and the lease runs out at 1797760875.
#[tokio::test]
async fn the_callers_read_the_failed_beats_that_a_renewal_wrote_and_a_claim_takes_to_0() {
    let empty = Empty::create().await.unwrap();
    let fleet = PostgresFleet::new(empty.callers());

    let never = fleet.read().await;
    let first = empty.cell(at(0, 0)).claim().await.unwrap().unwrap().number;
    empty.cell(at(10, 0)).renew(first, 2).await.unwrap();
    let renewed = fleet.read().await;
    empty.cell(at(20, 0)).give_back(first).await.unwrap();
    let given_back = fleet.read().await;
    empty.cell(at(30, 0)).claim().await.unwrap().unwrap();
    let claimed = fleet.read().await;
    empty.remove().await.unwrap();

    let reads = [never, renewed, given_back, claimed].map(Result::unwrap);
    let expected = [
        (None, 0),
        (Some(1_797_760_855), 2),
        (Some(1_797_760_820), 2),
        (Some(1_797_760_875), 0),
    ];
    let expected = expected.map(|(runs_out, failed_beats)| Fleet {
        runs_out,
        failed_beats,
        oldest_due_card: None,
        oldest_due_effect: None,
    });
    assert_eq!(reads, expected);
}

/// An engine whose lease ran out, or is another's, writes no number of failed beats: the renewal that it asks for changes nothing of the fleet's row.
///
/// Scenario: on an empty database of the flow's shape, the cell's side claims a lease at 0 s and renews it at 10 s after 1 failed beat; it renews it at 60 s after 5, once it ran out; it claims another at 60 s, and renews the first at 61 s after 6; as the callers' database role, the failed beats are read after each of the two late renewals.
///
/// Expected behavior:
/// - each of the two late renewals renews none;
/// - after the first of them 1 beat failed, as the renewal in time wrote it;
/// - after the second 0, as the claim began it.
#[tokio::test]
async fn an_engine_whose_lease_no_longer_stands_writes_no_failed_beats() {
    let empty = Empty::create().await.unwrap();
    let fleet = PostgresFleet::new(empty.callers());
    let failed_beats = async || fleet.read().await.map(|fleet| fleet.failed_beats);
    let first = empty.cell(at(0, 0)).claim().await.unwrap().unwrap().number;
    empty.cell(at(10, 0)).renew(first, 1).await.unwrap();

    let ran_out = empty.cell(at(60, 0)).renew(first, 5).await;
    let after_its_end = failed_beats().await;
    empty.cell(at(60, 0)).claim().await.unwrap().unwrap();
    let anothers = empty.cell(at(61, 0)).renew(first, 6).await;
    let beside_anothers = failed_beats().await;
    empty.remove().await.unwrap();

    assert_eq!([ran_out, anothers], [Ok(None), Ok(None)]);
    assert_eq!((after_its_end, beside_anothers), (Ok(1), Ok(0)));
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

    let read = PostgresFleet::new(empty.callers()).read().await;
    empty.remove().await.unwrap();

    let missing = Failure::Corrupt("The fleet's row is missing.".to_owned());
    assert_eq!(read, Err(missing));
}

/// The migration that grants the callers' database role the read of when the lease runs out is refused, on a database that ran those before it, where its run is not told that role's name; and it keeps nothing, so that a later run told it grants that read, and never that of the lease's number.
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
    let read = PostgresFleet::new(empty.callers()).read().await;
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
    assert_eq!(read.map(|fleet| fleet.runs_out), Ok(None));
    assert_eq!(number, Err("42501".to_owned()));
}

/// The migration that keeps how many beats failed is refused, on a database that ran those before it, where its run is not told the callers' database role's name; and it keeps nothing, so that a later run told it keeps the number beside a lease that a release before it claimed, at 0, and grants that role the read of it.
///
/// Scenario: an empty database runs the flow's migrations before the thirteenth, told both names, and the lease is claimed by hand, as the release before claims it, to run out at 1797760845 s since 1970; then every migration is run, told only the platform's name; then the versions that ran are read; then every migration is run, told both, after which the callers' database role reads the fleet's row.
///
/// Expected behavior:
/// - the second run is refused, with the code of a raised exception, `P0001`, and the sentence that says what to tell it, and the history holds the first twelve;
/// - the third runs, and the callers' database role reads that no beat failed, and that lease's end.
#[tokio::test]
async fn a_run_that_grants_the_callers_the_failed_beats_untold_is_refused_and_keeps_nothing() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty.migrated_below(13).await.unwrap();
    empty
        .kept("UPDATE fleet SET engine = nextval('leases'), until = to_timestamp(1797760845)")
        .await
        .unwrap();
    let platforms = &TestDatabase::ROLES.told()[1..];
    let untold = pg::migrate(empty.database(), HISTORY, sqlx::migrate!(), platforms).await;
    let versions = empty.versions().await.unwrap();
    migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();
    let read = PostgresFleet::new(empty.callers()).read().await;
    empty.remove().await.unwrap();

    assert_eq!(untold, Err(Unmigrated::Failed(Postgres::Reported {
        code: Some("P0001".to_owned()),
        words: "The flow's migrations grant the callers' database role the read of how many of the engine's beats failed, one after another, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow's `migrate` sets from its `DatabaseRoles`.".to_owned(),
    })));
    assert_eq!(versions, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
    let claimed = Fleet {
        runs_out: Some(1_797_760_845),
        failed_beats: 0,
        oldest_due_card: None,
        oldest_due_effect: None,
    };
    assert_eq!(read, Ok(claimed));
}
