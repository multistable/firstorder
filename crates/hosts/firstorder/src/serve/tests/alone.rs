// SPDX-License-Identifier: Apache-2.0
//! The engine run alone where no run of the built program can show it: its stop under a bound that a test chooses, and its end where its line did not go out.

use std::future::{Future, pending, ready};
use std::num::NonZeroU32;
use std::time::Duration;

use cli::{Parts, Refused, Serving};
use flow_application::{LeaseNumber, Store as _, hold_lease};
use flow_infrastructure::{PostgresCell, PostgresStore};
use pg::{TestDatabase, Timeouts};
use wire::{Code, Saying, Served};

use super::super::{Settings, served};
use super::{QUICK, WAIT, fresh, nowhere, parts};
use crate::handed::address;

/// The settings of a test whose stop is to be cut: a lock waited for, and a transaction left idle, for 30 s, longer than the test waits, and a stop that waits 300 ms at most.
const CUT: Settings = Settings {
    timeouts: Timeouts {
        lock: Duration::from_secs(30),
        idle: Duration::from_secs(30),
    },
    ..QUICK
};

/// The stop of an engine that runs alone ends within its bound, though its beat waits on a lock that nobody lets go before it has ended, and is no fault.
///
/// Scenario: a lease is claimed on a test database, and a unit of the test's own is fenced for it, and so holds the fleet's row, which every beat waits for; the unit runs on a connection of its own, which Postgres lets sit idle in a transaction for 30 s, so that it holds the row until the test finishes it; the engine runs alone there under settings that wait for a lock 30 s and for a stop 300 ms, and is told to stop as soon as it begins; once it has ended, the test finishes its unit.
///
/// Expected behavior:
/// - it ends within the test's wait of 2 s, and answers, with no address;
/// - it says once that it beats, and nothing else;
/// - the test's unit finishes, which it could not had Postgres ended its session: so the row was held for as long as the engine ran.
#[tokio::test]
async fn an_engines_stop_alone_ends_within_its_bound_though_its_beat_waits() {
    let test = fresh().await;
    let cell = PostgresCell::new(test.database().clone());
    let lease = hold_lease(&cell, None).await.unwrap().unwrap();
    let holder = test.connected(NonZeroU32::MIN, CUT.timeouts).await.unwrap();
    let bound = crate::database::local(&holder).ok().unwrap();
    let board = board_infrastructure::PostgresStore::new(bound.clone());
    let unit = board_application::Store::begin(&board).await.unwrap();
    let held = PostgresStore::new(bound)
        .fence(unit, lease.number)
        .await
        .unwrap();

    let (said, ended) = outcome(&test, CUT, ready(()), |_| true).await;
    let finished = board_application::Store::finish(&board, held).await;
    test.remove().await.unwrap();

    assert_eq!(ended.ok().unwrap(), Served { listened: None });
    assert_eq!(said, [Saying::Beating]);
    assert!(finished.is_ok(), "{:?}", finished.err());
}

/// An engine that runs alone and whose line did not go out ends at once, before it beats, as a server does before it serves.
///
/// Scenario: the engine runs alone on a test database where no engine has held a lease, under a stop that never comes; the line that it says does not go out; last, the test claims a lease there.
///
/// Expected behavior:
/// - it says one line, that it beats;
/// - it ends within the test's wait, refused `bug`, with the sentence that the line did not go out;
/// - the test's lease is the first, so that the engine claimed none.
#[tokio::test]
async fn an_engine_alone_whose_line_did_not_go_out_ends_before_it_beats() {
    let test = fresh().await;

    let (said, ended) = outcome(&test, QUICK, pending(), |_| false).await;
    let cell = PostgresCell::new(test.database().clone());
    let lease = hold_lease(&cell, None).await.unwrap().unwrap();
    test.remove().await.unwrap();

    let refused = ended.err().unwrap();
    let (code, message, _, _) = parts(&refused);
    assert_eq!(code, Code::Bug);
    assert_eq!(
        message,
        "The line that says that the engine beats did not go out, so it does not beat."
    );
    assert_eq!(said, [Saying::Beating]);
    assert_eq!(lease.number, LeaseNumber::FIRST);
}

/// Runs the engine alone on `test` under `settings` until `stop` ends, each line that it says going out where `out` says so, and returns what it said and how it ended, which it does within the tests' wait.
async fn outcome(
    test: &TestDatabase,
    settings: Settings,
    stop: impl Future<Output = ()> + Send + 'static,
    out: impl Fn(&Saying) -> bool,
) -> (Vec<Saying>, Result<Served, Box<Refused>>) {
    let mut said = Vec::new();
    let serving = Serving {
        database: address(test),
        parts: Parts::Engine,
    };
    let ended = tokio::time::timeout(
        WAIT,
        served(
            serving,
            settings,
            || Ok(nowhere()),
            || Ok(stop),
            &mut |line| {
                said.push(line.clone());
                out(line)
            },
        ),
    )
    .await
    .expect("the engine ends");
    (said, ended)
}
