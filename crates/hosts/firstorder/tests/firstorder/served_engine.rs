// SPDX-License-Identifier: Apache-2.0
//! The engine that `serve` runs beside its endpoints: the migrations that it runs over, what it says while another program's holds the lease, how its failures are told, that it works in every organisation, and the platform's actor that it asks for in each.

use std::io::ErrorKind;
use std::net::{SocketAddr, TcpListener};
use std::str::FromStr;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use board_application::Store as _;
use board_infrastructure::PostgresStore;
use flow_application::{LeaseNumber, Store as _, hold_lease};
use flow_infrastructure::PostgresCell;
use flow_ports::Failure;
use pg::{Bound, TestDatabase};
use serde_json::json;
use wire::Time;
use wire::board::{ActorId, CardId};

use crate::calls::BETA;
use crate::logged::{engine, logged, untimed};
use crate::policy::folder;
use crate::running::WAIT;
use crate::serve::{
    LOCAL, LOOPBACK, VARIABLE, asked, fresh, heard_out, local, on, serve, signalled, stands_by,
    started, stopped, stopped_with_errors,
};
use crate::shaped::shaped;

/// How long the test waits before it looks again whether the first program's engine holds the lease, or whether a program's server has ended.
const PAUSE: Duration = Duration::from_millis(10);

/// A time long past, in microseconds since the Unix epoch: the start of 2026.
const LONG_AGO: i64 = 1_767_225_600_000_000;

/// `serve` runs the flow's migrations after the board's, bottom-up, before the engine that runs over both stores begins.
///
/// Scenario: the program serves a made-up policy on an empty test database, and is sent a request to end once ready.
///
/// Expected behavior:
/// - it was ready, and exits 0;
/// - each history holds its migrations, and every migration of the board's was installed before any of the flow's.
#[tokio::test]
async fn serve_runs_the_flows_migrations_after_the_boards() {
    let test = fresh().await;
    let policy = folder("served after the board", "OPS", "grace@example.com");
    let mut command = serve(&on(&policy, LOOPBACK).each_ref().map(String::as_str));
    test.hand_to(&mut command, VARIABLE);
    let (running, listen) = started(&mut command);
    let ready = asked(listen, "/readyz");
    let (exit, answer) = stopped(running, "TERM");
    let board = test.installed(board_infrastructure::HISTORY).await.unwrap();
    let flow = test.installed(flow_infrastructure::HISTORY).await.unwrap();
    test.remove().await.unwrap();

    assert_eq!(ready, 200);
    assert_eq!(exit, Some(0), "{answer}");
    let (Some(board), Some(flow)) = (board.iter().max(), flow.iter().min()) else {
        panic!("a history holds no migration: {board:?}, {flow:?}");
    };
    assert!(board < flow, "the board's at {board}, the flow's at {flow}");
}

/// Of two programs that serve one database, the engine of the one that starts first holds the lease, and the other's stands by and says so, after where it listens; both serve and are ready, and both stop with their answer and nothing on standard error. They keep one platform's actor between them.
///
/// Scenario: a program serves a made-up policy on an empty test database; once its engine holds the first lease, a second program serves the same policy on the same database; each is asked `/readyz`, then the second and the first are sent a request to end; last, the test asks access for the platform's actor with an id of its own.
///
/// Expected behavior:
/// - the second program says, after where it listens, that its engine stands by, as the committed schema of what `serve` says admits;
/// - both answer `/readyz` 200, and both exit 0 with their answer and nothing on standard error;
/// - access answers the platform's actor that the programs kept, and not the test's id.
#[tokio::test]
async fn of_two_programs_on_one_database_the_second_stands_by() {
    let test = fresh().await;
    let policy = folder("served twice", "OPS", "grace@example.com");
    let words = on(&policy, LOOPBACK);
    let mut command = serve(&words.each_ref().map(String::as_str));
    test.hand_to(&mut command, VARIABLE);
    let (first, first_at) = started(&mut command);
    held(&test).await;
    let mut command = serve(&words.each_ref().map(String::as_str));
    test.hand_to(&mut command, VARIABLE);
    let (mut second, second_at) = started(&mut command);

    stands_by(&mut second);
    let ready = (asked(first_at, "/readyz"), asked(second_at, "/readyz"));
    let (second_exit, second_answer) = stopped(second, "TERM");
    let (first_exit, first_answer) = stopped(first, "TERM");
    let mine = ActorId::from_str("00000000-0000-0000-0000-000000000099").unwrap();
    let platform = platform(&local(&test), mine).await;
    test.remove().await.unwrap();

    assert_eq!(ready, (200, 200));
    assert_eq!(second_exit, Some(0), "{second_answer}");
    assert_eq!(first_exit, Some(0), "{first_answer}");
    assert_ne!(platform, mine);
}

/// A program that is sent a request to end as soon as it listens, while another program's engine holds the lease, still says that its engine stands by, before its answer, though its first beat finds that only once its server has ended.
///
/// Scenario: a program serves a made-up policy on an empty test database; once its engine holds the first lease, a unit of the test's own is fenced for that lease, and so holds the fleet's row, which every beat waits for; a second program then serves the same policy on the same database, and is sent a request to end as soon as it says where it listens; once nothing listens there any more, the test finishes its unit, so that the second program's beat goes on; then the first program is sent a request to end.
///
/// Expected behavior:
/// - the second program says once, between where it listens and its answer, that its engine stands by: its first beat is not skipped, and what that beat told is said though the server had ended;
/// - both exit 0 with their answer and nothing on standard error, so that the second's beat waited for the row within the program's own wait for a lock, 5 s.
#[tokio::test]
async fn a_program_ended_as_it_starts_still_says_that_its_engine_stands_by() {
    let test = fresh().await;
    let policy = folder("served and ended at once", "OPS", "grace@example.com");
    let words = on(&policy, LOOPBACK);
    let mut command = serve(&words.each_ref().map(String::as_str));
    test.hand_to(&mut command, VARIABLE);
    let (first, _) = started(&mut command);
    held(&test).await;
    let board = PostgresStore::new(local(&test));
    let flow = flow_infrastructure::PostgresStore::new(local(&test));
    let unit = board.begin().await.unwrap();
    let unit = flow.fence(unit, LeaseNumber::FIRST).await.unwrap();
    let mut command = serve(&words.each_ref().map(String::as_str));
    test.hand_to(&mut command, VARIABLE);
    let (second, second_at) = started(&mut command);

    signalled(&second, "TERM");
    freed(second_at);
    board.finish(unit).await.unwrap();
    let (second_exit, second_answer, said, errors) = heard_out(second);
    let (first_exit, first_answer) = stopped(first, "TERM");
    test.remove().await.unwrap();

    // The errors come first: a beat that waited past its limit for the row says so there, and says no stand-by.
    assert_eq!(errors, Vec::<String>::new());
    assert_eq!(said, [json!({"said": "standing_by"})]);
    assert_eq!(second_exit, Some(0), "{second_answer}");
    assert_eq!(first_exit, Some(0), "{first_answer}");
}

/// A card that the engine fails to advance is told on standard error, in one log line that names its organisation, the card and the failure's code, and nowhere else, whichever organisation it is of: the engine works in each that has work, by the policy kept there, and asks access for its platform's actor there.
///
/// Scenario: a test database is brought to the program's tables, and an engine's lease that ran out long ago kept a due time, long past, for a card that the board does not hold, one in `beta`, which keeps no policy, and another in `local`; then a program serves a made-up policy on it, which it keeps in `local` alone, and is sent a request to end once it listens; last, the test asks access for `beta`'s platform's actor with an id of its own.
///
/// Expected behavior:
/// - its standard error holds one log line for each, at `warn`, of the program's own target: `engine.advance` that `failed`, of the organisation and the card, each by its id, with since when the card has failed, and its time: `beta`'s with the code `board_corrupt`, since the policy of `local` does not judge it and `beta` has none, and `local`'s with the code `no_such_card`. Its first beat claims the lease and advances the cards due, which its stop waits for;
/// - access answers the platform's actor that the program kept in `beta`, and not the test's id;
/// - it exits 0 with its answer, with no line before it but sayings that the committed schema of what `serve` says admits.
#[tokio::test]
async fn a_card_that_the_engine_fails_to_advance_is_one_line_of_standard_error() {
    let test = fresh().await;
    let [theirs, ours] = ["98", "99"]
        .map(|end| CardId::from_str(&format!("00000000-0000-0000-0000-0000000000{end}")).unwrap());
    due_long_ago(&test, &[(BETA, theirs), (LOCAL, ours)]).await;
    let policy = folder("served with a card due", "OPS", "grace@example.com");
    let mut command = serve(&on(&policy, LOOPBACK).each_ref().map(String::as_str));
    test.hand_to(&mut command, VARIABLE);
    let (running, _) = started(&mut command);
    let (exit, answer, errors) = stopped_with_errors(running, "TERM");
    let mine = ActorId::from_str("00000000-0000-0000-0000-000000000099").unwrap();
    let kept = platform(&within(&test, BETA), mine).await;
    test.remove().await.unwrap();

    assert_eq!(
        errors
            .iter()
            .map(|line| untimed(logged(line)))
            .collect::<Vec<_>>(),
        [
            (BETA, theirs, "board_corrupt"),
            (LOCAL, ours, "no_such_card")
        ]
        .map(|(org, card, code)| engine("engine.advance", Some(org), Some(card), code))
    );
    assert_ne!(kept, mine);
    assert_eq!(exit, Some(0), "{answer}");
}

/// The board's use case that gives the engine its actor keeps the platform's actor in a unit that it finishes: the first id that it is asked with stays the platform's, and a later ask, in a unit of its own, answers it, whatever id that ask brings. No organisation's making has kept one before it, as where the policy names no owner.
///
/// Scenario: a test database is brought to the program's tables, access's, the board's and the flow's; the use case is asked for the platform's actor with an id of the test's own, then again with another.
///
/// Expected behavior:
/// - both asks answer the first id.
#[tokio::test]
async fn the_platforms_actor_keeps_the_first_id_that_the_engines_use_case_is_asked_with() {
    let test = fresh().await;
    shaped(test.database()).await;
    let first = ActorId::from_str("00000000-0000-0000-0000-000000000001").unwrap();
    let second = ActorId::from_str("00000000-0000-0000-0000-000000000002").unwrap();

    let ours = local(&test);
    let answers = [platform(&ours, first).await, platform(&ours, second).await];
    test.remove().await.unwrap();

    assert_eq!(answers, [first, first]);
}

/// Waits, within [`WAIT`], until a unit is fenced for the first lease: until an engine holds it. It fails the test where none does in time. Each look is a unit that keeps nothing.
#[expect(
    clippy::disallowed_methods,
    reason = "the engine is waited for within one `WAIT` from the start, as every other wait on a program is bounded by `WAIT`"
)]
async fn held(test: &TestDatabase) {
    let board = PostgresStore::new(local(test));
    let flow = flow_infrastructure::PostgresStore::new(local(test));
    let start = Instant::now();
    // A channel that nobody sends on paces the looks.
    let (_tell, pace) = mpsc::channel::<()>();
    loop {
        let unit = board.begin().await.unwrap();
        match flow.fence(unit, LeaseNumber::FIRST).await {
            Ok(unit) => {
                board.finish(unit).await.unwrap();
                return;
            }
            Err(Failure::Superseded) => {}
            Err(failure) => panic!("the fence failed: {failure:?}"),
        }
        assert!(
            start.elapsed() < WAIT,
            "the first program's engine holds the lease in time"
        );
        let _ = pace.recv_timeout(PAUSE);
    }
}

/// Waits, within [`WAIT`], until nothing listens at `address`, where a program that was sent a request to end said that it listens: until its server has ended, since the test made no connection that the server would wait for. Each look listens there itself, for a moment, which is refused while the program does, and it connects to nothing, so that no look keeps the server from its end. It fails the test where the program still listens after that.
#[expect(
    clippy::disallowed_methods,
    reason = "the server's end is waited for within one `WAIT` from the start, as every other wait on a program is bounded by `WAIT`"
)]
fn freed(address: SocketAddr) {
    let start = Instant::now();
    // A channel that nobody sends on paces the looks.
    let (_tell, pace) = mpsc::channel::<()>();
    while let Err(error) = TcpListener::bind(address) {
        assert_eq!(error.kind(), ErrorKind::AddrInUse, "{error}");
        assert!(start.elapsed() < WAIT, "the server ends in time");
        let _ = pace.recv_timeout(PAUSE);
    }
}

/// Returns the database bound to the organisation `org`, as `serve` binds its engine's stores to one.
fn within(test: &TestDatabase, org: &str) -> Bound {
    access_infrastructure::bound(test.database().clone(), &org.parse().unwrap())
}

/// Returns the platform's actor that the board's use case answers, asked with `id`, on the board's store and access's, bound as `bound` is.
async fn platform(bound: &Bound, id: ActorId) -> ActorId {
    let board = PostgresStore::new(bound.clone());
    let access = access_infrastructure::PostgresStore::new(bound.clone());
    board_application::platform(&board, &access, id)
        .await
        .unwrap()
}

/// Brings the test database to the program's tables, access's, the board's and the flow's, then claims the first lease at [`LONG_AGO`], which has long run out, and keeps each of `cards` due then in its organisation, fenced for that lease.
pub(crate) async fn due_long_ago(test: &TestDatabase, cards: &[(&str, CardId)]) {
    shaped(test.database()).await;
    let cell = PostgresCell::new(test.database().fixed(LONG_AGO));
    let lease = hold_lease(&cell, None).await.unwrap().unwrap();
    let then: Time = serde_json::from_value(json!("2026-01-01T00:00:00Z")).unwrap();
    for &(org, card) in cards {
        let board = PostgresStore::new(within(test, org).fixed(LONG_AGO));
        let flow = flow_infrastructure::PostgresStore::new(within(test, org));
        let unit = board.begin().await.unwrap();
        let unit = flow.fence(unit, lease.number).await.unwrap();
        let unit = flow.keep_due(unit, card, Some(then)).await.unwrap();
        board.finish(unit).await.unwrap();
    }
}
