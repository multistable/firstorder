// SPDX-License-Identifier: Apache-2.0
//! What the front's metrics answer, served in the test's own process beside a front that ends when the test has asked what it asks: which numbers, where the database does not answer, at which path, and until when. That `serve` mounts them at the address of `--metrics` alone, and refuses one that it cannot take, is held by the built program's tests, in `tests/firstorder/serve/metrics.rs`.

use std::collections::BTreeSet;
use std::future::pending;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::routing::get;
use flow_application::{hold_lease, renew_lease};
use flow_infrastructure::{PostgresCell, PostgresFleet};
use pg::{TestDatabase, Timeouts};
use tokio::net::TcpListener;
use tokio::sync::Notify;
use tokio::time::error::Elapsed;

use super::mounts::mounted;
use super::{LOOPBACK, WAIT, connected, fresh, fresh_with};
use crate::serve::metrics::{LIMIT, beside, router};

/// What the metrics say before the number of the first gauge, with a space after that gauge's name.
const BEFORE: &str = "\
# HELP firstorder_engine_lease_end_timestamp_seconds The time at which the engine's lease runs out, in seconds since the start of 1970 in UTC. It is by the database's clock. It is 0 where no engine ever had the lease.
# TYPE firstorder_engine_lease_end_timestamp_seconds gauge
firstorder_engine_lease_end_timestamp_seconds ";

/// What the metrics say between the first gauge's number and the second's, with a space after the second gauge's name.
const BETWEEN: &str = "
# HELP firstorder_engine_failed_beats How many of the engine's beats failed, one after another, as it stood at the last renewal of its lease. A whole beat takes it to 0 at the next renewal, and a claim of the lease begins it at 0.
# TYPE firstorder_engine_failed_beats gauge
firstorder_engine_failed_beats ";

/// An answer: its status, its media type where it has one, and its body.
type Answer = (u16, Option<String>, String);

/// Returns the answer of the metrics where the lease runs out at `seconds`, or 0 where no engine ever had it, and `failed_beats` of the engine's beats failed, one after another.
fn gauges(seconds: i64, failed_beats: u32) -> Answer {
    let media_type = "text/plain; version=0.0.4".to_owned();
    let body = format!("{BEFORE}{seconds}{BETWEEN}{failed_beats}\n");
    (200, Some(media_type), body)
}

/// Returns an answer of `status` with no media type and no body.
fn bare(status: u16) -> Answer {
    (status, None, String::new())
}

/// Returns the router of the metrics that read the fleet's row of `test` as the front does, as the callers' database role, each read for `limit` at most.
fn reading(test: &TestDatabase, limit: Duration) -> Router {
    let front = test.as_role(TestDatabase::ROLES.callers).unwrap();
    router(PostgresFleet::new(front), limit)
}

/// Serves `metrics`, their router, on a port of the loopback that the system chooses, beside a front that is `asking`, handed that address, and that ends once it has asked; and returns what it found.
async fn scraped<T>(metrics: Router, asking: impl AsyncFnOnce(SocketAddr) -> T) -> T {
    let socket = TcpListener::bind(LOOPBACK).await.unwrap();
    let listen = socket.local_addr().unwrap();
    let mut found = None;
    let front = async {
        found = Some(asking(listen).await);
        Ok(())
    };
    beside(Some(socket), metrics, front).await.ok().unwrap();
    found.unwrap()
}

/// Asks for `path` at `listen`, on a thread that may wait, and returns the answer.
async fn answer(listen: SocketAddr, path: &'static str) -> Answer {
    let asking = tokio::task::spawn_blocking(move || {
        let mut stream = connected(listen);
        write!(
            stream,
            "GET {path} HTTP/1.1\r\nHost: firstorder\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
        let mut answer = String::new();
        stream
            .read_to_string(&mut answer)
            .expect("the metrics answer in time");
        answer
    });
    let answer = asking.await.unwrap();
    let (head, body) = answer.split_once("\r\n\r\n").unwrap();
    let status = head.split(' ').nth(1).unwrap().parse().unwrap();
    let media_type = head
        .lines()
        .find_map(|line| line.strip_prefix("content-type: "));
    (status, media_type.map(str::to_owned), body.to_owned())
}

/// The metrics say when the engine's lease runs out, by the clock by which the engine wrote it, the database's, and 0 where no engine ever had one, in the text form that what scrapes them reads; each request reads the row again.
///
/// Scenario: on a test database, the metrics are asked for where no engine has claimed the lease; then the platform's database role claims it at 20 December 2026, 10:00:00 UTC, by the clock that the test gives its database, and they are asked for again.
///
/// Expected behavior:
/// - each answer is 200, in plain text of version 0.0.4, and is two gauges, each with its lines of help and of type;
/// - the first gauge is 0, and then 1797760845, which is 45 s after the claim, in seconds since 1970, whatever the time of the test's own machine;
/// - the second is 0 both times.
#[tokio::test]
async fn the_metrics_say_when_the_lease_runs_out_and_0_where_no_engine_ever_had_it() {
    let test = fresh().await;
    let platform = test.as_role(TestDatabase::ROLES.platform).unwrap();
    let cell = PostgresCell::new(platform.fixed(1_797_760_800_000_000));

    let (never, claimed, stands) = scraped(reading(&test, LIMIT), async |listen| {
        let never = answer(listen, "/metrics").await;
        let claimed = hold_lease(&cell, None).await;
        (never, claimed, answer(listen, "/metrics").await)
    })
    .await;
    test.remove().await.unwrap();

    assert!(matches!(claimed, Ok(Some(_))), "{claimed:?}");
    assert_eq!(never, gauges(0, 0));
    assert_eq!(stands, gauges(1_797_760_845, 0));
}

/// The metrics say how many of the engine's beats failed, one after another, as the last renewal of its lease wrote it, beside when that lease runs out.
///
/// Scenario: on a test database, the platform's database role claims the lease at 20 December 2026, 10:00:00 UTC, by the clock that the test gives its database, and renews it by that clock, after 3 failed beats; the metrics are asked for; it renews it once more, after none, and they are asked for again.
///
/// Expected behavior:
/// - both renewals renew the lease;
/// - the second gauge is 3, and then 0, and the first 1797760845 both times.
#[tokio::test]
async fn the_metrics_say_how_many_beats_failed_as_the_last_renewal_wrote_it() {
    let test = fresh().await;
    let platform = test.as_role(TestDatabase::ROLES.platform).unwrap();
    let cell = PostgresCell::new(platform.fixed(1_797_760_800_000_000));
    let lease = hold_lease(&cell, None).await.unwrap().unwrap();
    let failing = renew_lease(&cell, lease.number, 3).await;

    let (failed, whole, after) = scraped(reading(&test, LIMIT), async |listen| {
        let failed = answer(listen, "/metrics").await;
        let whole = renew_lease(&cell, lease.number, 0).await;
        (failed, whole, answer(listen, "/metrics").await)
    })
    .await;
    test.remove().await.unwrap();

    assert_eq!([failing, whole], [Ok(Some(lease)), Ok(Some(lease))]);
    assert_eq!(failed, gauges(1_797_760_845, 3));
    assert_eq!(after, gauges(1_797_760_845, 0));
}

/// Where the database is gone, the metrics answer 503 and no number, never the last that they knew.
///
/// Scenario: on a test database whose lease the platform's database role has claimed at 20 December 2026, 10:00:00 UTC, the metrics are asked for; the test database is then removed, and they are asked for again.
///
/// Expected behavior:
/// - the first answer is the two gauges, at 1797760845 and 0;
/// - the second is 503, with no body.
#[tokio::test]
async fn the_metrics_answer_503_and_no_number_once_the_database_is_gone() {
    let test = fresh().await;
    let platform = test.as_role(TestDatabase::ROLES.platform).unwrap();
    let cell = PostgresCell::new(platform.fixed(1_797_760_800_000_000));
    hold_lease(&cell, None).await.unwrap().unwrap();

    let (before, after) = scraped(reading(&test, LIMIT), async |listen| {
        let before = answer(listen, "/metrics").await;
        test.remove().await.unwrap();
        (before, answer(listen, "/metrics").await)
    })
    .await;

    assert_eq!(before, gauges(1_797_760_845, 0));
    assert_eq!(after, bare(503));
}

/// Takes the fleet's table of `test` for the migrations' database role alone, holds it for 30 s, and asks for the metrics meanwhile, each read of which takes `limit` at most, again and again, until an answer is no 200, for the tests' wait at most; returns that answer, which came while the table was still held.
async fn stalled(test: &TestDatabase, limit: Duration) -> Result<Answer, Elapsed> {
    scraped(reading(test, limit), async |listen| {
        let holding = test.kept("LOCK TABLE fleet IN ACCESS EXCLUSIVE MODE; SELECT pg_sleep(30)");
        let failing = async {
            loop {
                let answered = answer(listen, "/metrics").await;
                if answered.0 != 200 {
                    break answered;
                }
            }
        };
        tokio::select! {
            biased;
            ended = holding => panic!("the table is held no longer: {ended:?}"),
            answered = tokio::time::timeout(WAIT, failing) => answered,
        }
    })
    .await
}

/// Where the database is slow and not gone, since another session holds the fleet's table, the metrics answer 503 and no number once the database role's own wait for a lock ends, and not when the table is let go.
///
/// Scenario: on a test database whose roles wait 300 ms for a lock, the migrations' database role takes the fleet's table for itself alone, and holds it for 30 s; the metrics are asked for, again and again, until an answer is no 200, for the test's wait of 2 s at most.
///
/// Expected behavior:
/// - that answer comes while the table is still held;
/// - it is 503, with no body.
#[tokio::test]
async fn the_metrics_answer_503_once_the_wait_for_a_held_table_ends() {
    let test = fresh_with(Timeouts {
        lock: Duration::from_millis(300),
        idle: TestDatabase::TIMEOUTS.idle,
    })
    .await;

    let answered = stalled(&test, LIMIT).await;
    test.remove().await.unwrap();

    assert_eq!(answered, Ok(bare(503)));
}

/// The read of a scrape ends at its own limit, whatever it waits for, and the metrics then answer 503 and no number. The limit is over the whole read and does not ask what holds it up, so this holds too for a wait for a connection, and for a server that takes the connection and then says nothing, which no limit of the database's or of the driver's ends.
///
/// Scenario: on a test database whose roles wait 30 s for a lock, which is longer than the test waits, the migrations' database role takes the fleet's table for itself alone, and holds it for 30 s; the metrics, whose every read is given 300 ms, are asked for, again and again, until an answer is no 200, for the test's wait of 2 s at most.
///
/// Expected behavior:
/// - that answer comes while the table is still held, and while the role would wait on;
/// - it is 503, with no body.
#[tokio::test]
async fn the_metrics_answer_503_once_a_reads_limit_is_past_whatever_it_waits_for() {
    let test = fresh_with(Timeouts {
        lock: Duration::from_secs(30),
        idle: TestDatabase::TIMEOUTS.idle,
    })
    .await;

    let answered = stalled(&test, Duration::from_millis(300)).await;
    test.remove().await.unwrap();

    assert_eq!(answered, Ok(bare(503)));
}

/// The address of the metrics answers `/metrics` alone, and nothing of the API, of the server's health or of its pages, and it ends with the front.
///
/// Scenario: what the router of the metrics mounts is read; then, beside a front, a page's address, the two paths of the server's health, an endpoint and a path under `/metrics` are asked for at the metrics' address; the front then ends.
///
/// Expected behavior:
/// - it mounts `/metrics` by `GET`, and no other;
/// - each other path is 404, with no body;
/// - once the front has ended, nothing listens at the address.
#[tokio::test]
async fn the_metrics_address_answers_the_metrics_alone_and_ends_with_the_front() {
    let test = fresh().await;
    let paths = [
        "/",
        "/healthz",
        "/readyz",
        "/v1/orgs/acme/settings",
        "/metrics/more",
    ];

    let (listen, answers) = scraped(reading(&test, LIMIT), async |listen| {
        let mut answers = Vec::new();
        for path in paths {
            answers.push(answer(listen, path).await);
        }
        (listen, answers)
    })
    .await;
    let mounts = mounted(&reading(&test, LIMIT));
    test.remove().await.unwrap();

    assert_eq!(mounts, BTreeSet::from(["get /metrics".to_owned()]));
    for (path, answered) in paths.iter().zip(answers) {
        assert_eq!(answered, bare(404), "{path}");
    }
    assert!(TcpStream::connect(listen).is_err());
}

/// The front ends without a scrape that still waits, as for a database that says nothing: no stop waits for what the metrics' address has yet to answer.
///
/// Scenario: beside a front, at the metrics' address, `/metrics` is answered by what never answers, in the place of the program's own, whose read ends after 5 s; it is asked for, and, once its server has the request, the front ends, while the connection stands open.
///
/// Expected behavior:
/// - the two servers have ended within the test's wait of 2 s, and so well inside those 5 s.
#[tokio::test]
async fn the_front_ends_without_a_scrape_that_waits() {
    let asked = Arc::new(Notify::new());
    let waiting = Arc::clone(&asked);
    let silent = async move || {
        waiting.notify_one();
        pending::<()>().await;
    };
    let metrics = Router::new().route("/metrics", get(silent));

    let ending = scraped(metrics, async |listen| {
        let mut scrape = connected(listen);
        write!(scrape, "GET /metrics HTTP/1.1\r\nHost: firstorder\r\n\r\n").unwrap();
        asked.notified().await;
        scrape
    });
    let ended = tokio::time::timeout(WAIT, ending).await;

    assert!(ended.is_ok(), "{ended:?}");
}
