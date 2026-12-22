// SPDX-License-Identifier: Apache-2.0
//! `serve`, run by the built program on a test database of its own and a made-up policy's folder, asked over HTTP and stopped by a signal.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use board_application::Store;
use board_infrastructure::PostgresStore;
use pg::{TestDatabase, Timeouts};
use serde_json::{Value, json};

use crate::line;
use crate::policy::folder;
use crate::running::{Running, WAIT};

/// The schema of `serve`, as the repository holds it.
pub(crate) const SCHEMA: &str = include_str!("../../../../../contracts/serve.json");

/// The variable that names the database to serve on.
pub(crate) const VARIABLE: &str = "FIRSTORDER_DATABASE";

/// An address of a database whose socket's folder does not exist, which no server answers at once.
pub(crate) const NOWHERE: &str =
    "postgres:///firstorder?host=/firstorder-no-such-folder&user=nobody";

/// Makes an empty test database of its own.
pub(crate) async fn fresh() -> TestDatabase {
    let wait = Duration::from_secs(1);
    TestDatabase::create(Timeouts {
        lock: wait,
        idle: wait,
    })
    .await
    .unwrap()
}

/// Returns an address of the loopback that no program held a moment ago.
pub(crate) fn free() -> SocketAddr {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
}

/// Returns `serve` of the built program with `words` after its own and no `FIRSTORDER_DATABASE`, its output and its errors kept.
pub(crate) fn serve(words: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_firstorder"));
    command
        .arg("serve")
        .args(words)
        .env_remove(VARIABLE)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

/// Returns the words that serve the policy in `policy` on `listen`.
pub(crate) fn on(policy: &Path, listen: SocketAddr) -> [String; 4] {
    [
        "--policy".to_owned(),
        policy.to_str().unwrap().to_owned(),
        "--listen".to_owned(),
        listen.to_string(),
    ]
}

/// Asks `path` of the server that `running` runs at `listen`, once it accepts a connection, and returns the status that it answers; none where the program ends before it accepts one, and for nothing else. Each refused connection is the event that it tries again on. The listening, the request and the answer are waited for together, within one [`WAIT`] from the start: where the program does not listen, take the request or answer within it, the test fails, saying which of them it waited for. Once connected, only a status line answers: an answer that is empty, or that is none, fails the test by the words for the answer. Where the program never listens and two tests try to connect at once, their tries can connect to each other, and each test then fails at the answer in place of the listening, within its own bound.
#[expect(
    clippy::disallowed_methods,
    reason = "what the program is asked is waited for within one `WAIT` from the start, as every other wait on it is bounded by `WAIT`"
)]
pub(crate) fn asked(running: &mut Running, listen: SocketAddr, path: &str) -> Option<u16> {
    let start = Instant::now();
    let mut stream = loop {
        if let Ok(stream) = TcpStream::connect(listen) {
            break stream;
        }
        if running.ended() {
            return None;
        }
        assert!(start.elapsed() < WAIT, "the program listens in time");
        std::thread::yield_now();
    };
    let left = |what: &str| {
        WAIT.checked_sub(start.elapsed())
            .filter(|left| !left.is_zero())
            .expect(what)
    };
    stream
        .set_write_timeout(Some(left("the program takes the request in time")))
        .unwrap();
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: firstorder\r\nConnection: close\r\n\r\n"
    )
    .expect("the program takes the request in time");
    let mut answer = Vec::new();
    let mut part = [0; 4096];
    loop {
        stream
            .set_read_timeout(Some(left("the program answers in time")))
            .unwrap();
        let read = stream.read(&mut part).expect("the program answers in time");
        if read == 0 {
            break;
        }
        answer.extend_from_slice(&part[..read]);
    }
    let answer = String::from_utf8_lossy(&answer);
    let status = answer
        .strip_prefix("HTTP/1.1 ")
        .and_then(|rest| rest.get(..3)?.parse().ok());
    assert!(status.is_some(), "the program answers in time: {answer:?}");
    status
}

/// Sends `signal` to the program that `running` runs, by its name, and returns the status that it exits with and the one line that it printed, with nothing on standard error.
pub(crate) fn stopped(running: Running, signal: &str) -> (Option<i32>, Value) {
    let sent = Command::new("kill")
        .args([format!("-{signal}"), running.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
    let output = running.output();
    (output.status.code(), line(&output).unwrap())
}

/// The lines that the engine writes to standard error of a beat that met its store lost: the board's store's, or the flow's.
pub(crate) const LOST: [&str; 2] = [
    "The engine's beat failed: board_lost.",
    "The engine's beat failed: flow_lost.",
];

/// Sends the running program a request to end, and returns the status that it exits with, the one line that it printed, and each line of its standard error.
pub(crate) fn stopped_with_errors(running: Running) -> (Option<i32>, Value, Vec<String>) {
    let sent = Command::new("kill")
        .args(["-TERM".to_owned(), running.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
    let output = running.output();
    let text = std::str::from_utf8(&output.stdout).unwrap();
    let one = text.strip_suffix('\n').unwrap();
    assert!(!one.contains('\n'), "{text}");
    let errors = std::str::from_utf8(&output.stderr)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    (
        output.status.code(),
        serde_json::from_str(one).unwrap(),
        errors,
    )
}

/// Runs `command` to its end, and returns the status that it exits with and the one line that it printed, with nothing on standard error.
pub(crate) fn ended(command: &mut Command) -> (Option<i32>, Value) {
    let output = Running::spawn(command).output();
    (output.status.code(), line(&output).unwrap())
}

/// Returns whether the committed schema of `serve` admits `answer`.
pub(crate) fn admitted(answer: &Value) -> bool {
    let schema: Value = serde_json::from_str(SCHEMA).unwrap();
    jsonschema::validator_for(&schema).unwrap().is_valid(answer)
}

/// `serve` brings its database's tables to the board's, takes its policy, answers its health and its readiness, and stops on a request to end or an interrupt, saying where it listened and the policy's number.
///
/// Scenario: the program serves a made-up policy that holds on an empty test database, named by `FIRSTORDER_DATABASE`, and is asked `/healthz` and `/readyz`, then sent a request to end; then it serves the same policy on the same database again, now migrated, and is sent an interrupt.
///
/// Expected behavior:
/// - each time, both paths answer 200, and the board's store then reads the policy kept, number 1: the second run, whose files are the same, keeps none;
/// - each time, it exits 0 with one line, which the committed schema admits: its result is the address that it listened on and the policy 1, its arguments are the folder and that address, and it offers nothing to run next.
#[tokio::test]
async fn serve_migrates_answers_and_stops_on_a_signal() {
    let test = fresh().await;
    let policy = folder("served", "OPS", "grace@example.com");
    let store = PostgresStore::new(test.database().clone());

    for signal in ["TERM", "INT"] {
        let listen = free();
        let mut command = serve(&on(&policy, listen).each_ref().map(String::as_str));
        test.hand_to(&mut command, VARIABLE);
        let mut running = Running::spawn(&mut command);
        let health = asked(&mut running, listen, "/healthz");
        let ready = asked(&mut running, listen, "/readyz");
        let (_, kept) = store.policy(store.begin().await.unwrap()).await.unwrap();
        let kept = kept.map(|kept| kept.number.get().get());
        let (exit, answer) = stopped(running, signal);

        assert_eq!(
            (health, ready, kept),
            (Some(200), Some(200), Some(1)),
            "{signal}"
        );
        assert_eq!(exit, Some(0), "{signal}: {answer}");
        assert!(admitted(&answer), "{answer}");
        assert_eq!(
            answer,
            json!({
                "ok": true,
                "command": "firstorder serve",
                "args": {"policy": policy.to_str().unwrap(), "listen": listen.to_string()},
                "result": {"listened": listen.to_string(), "policy": 1},
                "next_actions": [],
            })
        );
    }
    test.remove().await.unwrap();
}

/// `serve` runs access's migrations before the board's, bottom-up, so that a table of the board may name one of access's.
///
/// Scenario: the program serves a made-up policy on an empty test database, and is sent a request to end once ready.
///
/// Expected behavior:
/// - it was ready, and exits 0;
/// - each history holds its migrations, and every migration of access's was installed before any of the board's.
#[tokio::test]
async fn serve_runs_accesss_migrations_before_the_boards() {
    let test = fresh().await;
    let policy = folder("served in order", "OPS", "grace@example.com");
    let listen = free();
    let mut command = serve(&on(&policy, listen).each_ref().map(String::as_str));
    test.hand_to(&mut command, VARIABLE);
    let mut running = Running::spawn(&mut command);
    let ready = asked(&mut running, listen, "/readyz");
    let (exit, answer) = stopped(running, "TERM");
    let access = test.installed("access_migrations").await.unwrap();
    let board = test.installed("board_migrations").await.unwrap();
    test.remove().await.unwrap();

    assert_eq!(ready, Some(200));
    assert_eq!(exit, Some(0), "{answer}");
    let (Some(access), Some(board)) = (access.iter().max(), board.iter().min()) else {
        panic!("a history holds no migration: {access:?}, {board:?}");
    };
    assert!(
        access < board,
        "access's at {access}, the board's at {board}"
    );
}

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
    let listen = free();
    let mut command = serve(&on(&policy, listen).each_ref().map(String::as_str));
    test.hand_to(&mut command, VARIABLE);
    let mut running = Running::spawn(&mut command);
    let ready = asked(&mut running, listen, "/readyz");
    let (exit, answer) = stopped(running, "TERM");
    let board = test.installed("board_migrations").await.unwrap();
    let flow = test.installed("flow_migrations").await.unwrap();
    test.remove().await.unwrap();

    assert_eq!(ready, Some(200));
    assert_eq!(exit, Some(0), "{answer}");
    let (Some(board), Some(flow)) = (board.iter().max(), flow.iter().min()) else {
        panic!("a history holds no migration: {board:?}, {flow:?}");
    };
    assert!(board < flow, "the board's at {board}, the flow's at {flow}");
}

/// A test database's address reaches a program's environment alone, under the variable that the test names, and no argument of it.
///
/// Scenario: a test database's address is handed to a command that runs `serve`.
///
/// Expected behavior:
/// - the command's environment sets one variable, `FIRSTORDER_DATABASE`, to an address of the test database's name;
/// - its arguments are `serve` alone.
#[tokio::test]
async fn a_test_databases_address_reaches_the_environment_alone() {
    let test = fresh().await;
    let mut command = Command::new(env!("CARGO_BIN_EXE_firstorder"));
    command.arg("serve");

    test.hand_to(&mut command, VARIABLE);
    let name = test.name().to_owned();
    test.remove().await.unwrap();

    let set: Vec<_> = command.get_envs().collect();
    let [(variable, Some(address))] = set.as_slice() else {
        panic!("one variable is set: {set:?}");
    };
    assert_eq!(*variable, VARIABLE);
    let address = address.to_str().unwrap();
    assert!(
        address.starts_with("postgres"),
        "the address of a Postgres database"
    );
    assert!(
        address.contains(&format!("/{name}")),
        "the test database's address"
    );
    assert_eq!(command.get_args().collect::<Vec<_>>(), ["serve"]);
}

/// `serve` answers that it is not ready once its database is gone, though it runs.
///
/// Scenario: the program serves a test database, which answers `/readyz`; the test database is then removed, and `/readyz` and `/healthz` are asked again.
///
/// Expected behavior:
/// - `/readyz` answers 200, then 503; `/healthz` answers 200;
/// - it still stops on a request to end, with exit 0, and its one line;
/// - each line of its standard error is the engine's for a beat that met the store lost.
#[tokio::test]
async fn serve_is_not_ready_once_its_database_is_gone() {
    let test = fresh().await;
    let policy = folder("served unready", "OPS", "grace@example.com");
    let listen = free();
    let mut command = serve(&on(&policy, listen).each_ref().map(String::as_str));
    test.hand_to(&mut command, VARIABLE);
    let mut running = Running::spawn(&mut command);

    let before = asked(&mut running, listen, "/readyz");
    test.remove().await.unwrap();
    let after = asked(&mut running, listen, "/readyz");
    let health = asked(&mut running, listen, "/healthz");
    let (exit, answer, errors) = stopped_with_errors(running);

    assert_eq!((before, after, health), (Some(200), Some(503), Some(200)));
    assert_eq!(exit, Some(0), "{answer}");
    assert!(
        errors.iter().all(|error| LOST.contains(&error.as_str())),
        "{errors:?}"
    );
}

/// A signal that comes while the program starts ends it at once, as the system ends a program, whatever it waits on.
///
/// Scenario: the program serves a made-up policy on a database at a port of the loopback where a test's socket accepts a connection and never answers; once the program has connected, it is sent `TERM`.
///
/// Expected behavior:
/// - it ends within the test's wait, by the signal, with no status of its own;
/// - it prints nothing.
#[test]
fn a_signal_while_serve_starts_ends_it() {
    let policy = folder("stopped while starting", "OPS", "grace@example.com");
    let database = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = database.local_addr().unwrap().port();
    let (accepted, connected) = mpsc::channel();
    thread::spawn(move || {
        let _ = accepted.send(database.accept());
    });
    let mut command = serve(&on(&policy, free()).each_ref().map(String::as_str));
    command.env(
        VARIABLE,
        format!("postgresql://keeper@127.0.0.1:{port}/served"),
    );
    let running = Running::spawn(&mut command);

    let held = connected.recv_timeout(WAIT).expect("the program connects");
    let sent = Command::new("kill")
        .args(["-TERM", &running.id().to_string()])
        .status()
        .unwrap();
    let output = running.output();
    drop(held);

    assert!(sent.success());
    assert_eq!(output.status.code(), None, "{output:?}");
    assert_eq!(output.status.signal(), Some(15), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
}

/// An address to listen on that another program holds is refused `address_taken` before anything connects.
///
/// Scenario: the test holds an address of the loopback, and the program is told to listen on it, its database named by an address that cannot be reached.
///
/// Expected behavior:
/// - it exits 4 with one line, which the committed schema admits: the refusal `address_taken`, not to be tried again as it was sent, and not `away`, since it listens before it connects;
/// - its details give the address, under `listen`.
#[test]
fn an_address_that_another_program_holds_is_taken() {
    let held = TcpListener::bind("127.0.0.1:0").unwrap();
    let listen = held.local_addr().unwrap();
    let policy = folder("served taken", "OPS", "grace@example.com");
    let mut command = serve(&on(&policy, listen).each_ref().map(String::as_str));
    command.env(VARIABLE, NOWHERE);

    let (exit, answer) = ended(&mut command);

    assert_eq!(exit, Some(4), "{answer}");
    assert!(admitted(&answer), "{answer}");
    assert_eq!(
        (&answer["error"]["code"], &answer["error"]["retryable"]),
        (&json!("address_taken"), &json!(false))
    );
    assert_eq!(
        answer["error"]["details"],
        json!({ "listen": listen.to_string() })
    );
}

/// An address to listen on that is not this machine's is refused `usage`, with the system's own words.
///
/// Scenario: the program is told to listen on an address of a network kept for documentation, `192.0.2.1`, its database named by an address that cannot be reached.
///
/// Expected behavior:
/// - it exits 2 with one line, the refusal `usage`, whose message names the address and gives the system's words after it;
/// - its details give the address, under `listen`.
#[test]
fn an_address_that_is_not_this_machines_is_usage() {
    let policy = folder("served elsewhere", "OPS", "grace@example.com");
    let listen: SocketAddr = "192.0.2.1:7171".parse().unwrap();
    let mut command = serve(&on(&policy, listen).each_ref().map(String::as_str));
    command.env(VARIABLE, NOWHERE);

    let (exit, answer) = ended(&mut command);

    assert_eq!(exit, Some(2), "{answer}");
    let message = answer["error"]["message"].as_str().unwrap();
    assert!(
        message.starts_with("The address `192.0.2.1:7171` cannot be listened on: "),
        "{message}"
    );
    assert_eq!(
        answer["error"]["details"],
        json!({ "listen": "192.0.2.1:7171" })
    );
}

/// A policy that does not hold is refused `bad_policy` before anything connects, with `policy check` of its folder to run next.
///
/// Scenario: the program serves a made-up policy whose second board repeats the first's prefix, its database named by an address that cannot be reached.
///
/// Expected behavior:
/// - it exits 6 with one line, which the committed schema admits: the refusal `bad_policy`, and not `away`, since it judges the policy before it connects;
/// - it offers `policy check` of the folder.
#[test]
fn a_policy_that_does_not_hold_is_refused_before_anything_connects() {
    let policy = folder("served refused policy", "FO", "grace@example.com");
    let mut command = serve(&on(&policy, free()).each_ref().map(String::as_str));
    command.env(VARIABLE, NOWHERE);

    let (exit, answer) = ended(&mut command);

    assert_eq!(exit, Some(6), "{answer}");
    assert!(admitted(&answer), "{answer}");
    assert_eq!(answer["error"]["code"], json!("bad_policy"));
    assert_eq!(
        answer["next_actions"][0]["command"],
        json!(format!(
            "firstorder policy check '{}'",
            policy.to_str().unwrap()
        ))
    );
}
