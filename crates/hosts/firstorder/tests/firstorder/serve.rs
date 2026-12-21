// SPDX-License-Identifier: Apache-2.0
//! `serve`, run by the built program on a test database of its own and a made-up policy's folder, asked over HTTP and stopped by a signal.

use std::ffi::OsStr;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use board_application::Store;
use board_infrastructure::PostgresStore;
use pg::{TestDatabase, Timeouts};
use serde_json::{Value, json};

use crate::line;
use crate::policy::folder;

/// The schema of `serve`, as the repository holds it.
const SCHEMA: &str = include_str!("../../../../../contracts/serve.json");

/// The variable that names the database to serve on.
pub(crate) const VARIABLE: &str = "FIRSTORDER_DATABASE";

/// An address of a database whose socket's folder does not exist, which no server answers at once.
const NOWHERE: &str = "postgres:///firstorder?host=/firstorder-no-such-folder&user=nobody";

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

/// Asks `path` of the server that `child` runs at `listen`, once it accepts a connection, and returns the status that it answers; none where `child` ends before it accepts one. It waits on no clock: each refused connection is the event that it tries again on.
pub(crate) fn asked(child: &mut Child, listen: SocketAddr, path: &str) -> Option<u16> {
    let mut stream = loop {
        if let Ok(stream) = TcpStream::connect(listen) {
            break stream;
        }
        if child.try_wait().unwrap().is_some() {
            return None;
        }
        std::thread::yield_now();
    };
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: firstorder\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    answer.split(' ').nth(1)?.parse().ok()
}

/// Sends `signal` to `child`, by its name, and returns the status that it exits with and the one line that it printed, with nothing on standard error.
pub(crate) fn stopped(child: Child, signal: &str) -> (Option<i32>, Value) {
    let sent = Command::new("kill")
        .args([format!("-{signal}"), child.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
    let output = child.wait_with_output().unwrap();
    (output.status.code(), line(&output).unwrap())
}

/// Runs `command` to its end, and returns the status that it exits with and the one line that it printed, with nothing on standard error.
pub(crate) fn ended(command: &mut Command) -> (Option<i32>, Value) {
    let output = command.output().unwrap();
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
        let mut child = command.spawn().unwrap();
        let health = asked(&mut child, listen, "/healthz");
        let ready = asked(&mut child, listen, "/readyz");
        let (_, kept) = store.policy(store.begin().await.unwrap()).await.unwrap();
        let kept = kept.map(|kept| kept.number.get().get());
        let (exit, answer) = stopped(child, signal);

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
    let mut child = command.spawn().unwrap();
    let ready = asked(&mut child, listen, "/readyz");
    let (exit, answer) = stopped(child, "TERM");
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

/// `serve` answers that it is not ready once its database is gone, though it runs.
///
/// Scenario: the program serves a test database, which answers `/readyz`; the test database is then removed, and `/readyz` and `/healthz` are asked again.
///
/// Expected behavior:
/// - `/readyz` answers 200, then 503; `/healthz` answers 200;
/// - it still stops on a request to end, with exit 0.
#[tokio::test]
async fn serve_is_not_ready_once_its_database_is_gone() {
    let test = fresh().await;
    let policy = folder("served unready", "OPS", "grace@example.com");
    let listen = free();
    let mut command = serve(&on(&policy, listen).each_ref().map(String::as_str));
    test.hand_to(&mut command, VARIABLE);
    let mut child = command.spawn().unwrap();

    let before = asked(&mut child, listen, "/readyz");
    test.remove().await.unwrap();
    let after = asked(&mut child, listen, "/readyz");
    let health = asked(&mut child, listen, "/healthz");
    let (exit, answer) = stopped(child, "TERM");

    assert_eq!((before, after, health), (Some(200), Some(503), Some(200)));
    assert_eq!(exit, Some(0), "{answer}");
}

/// A database that cannot be reached is refused `away`, named by its socket's folder and its name alone; an address given as an argument stands over the variable.
///
/// Scenario: the program serves a made-up policy that holds on an address given as `--database` whose socket's folder does not exist, with `FIRSTORDER_DATABASE` set to bytes that are no text.
///
/// Expected behavior:
/// - it exits 7 with one line, which the committed schema admits: the refusal `away`, to be tried again;
/// - its message names the database as `/firstorder-no-such-folder/firstorder`, and the line holds no user.
#[test]
fn a_database_that_cannot_be_reached_is_away() {
    let policy = folder("served away", "OPS", "grace@example.com");
    let words = on(&policy, free());
    let mut command = serve(&words.each_ref().map(String::as_str));
    command
        .args(["--database", NOWHERE])
        .env(VARIABLE, OsStr::from_bytes(&[0xff]));

    let (exit, answer) = ended(&mut command);

    assert_eq!(exit, Some(7), "{answer}");
    assert!(admitted(&answer), "{answer}");
    assert_eq!(
        (&answer["error"]["code"], &answer["error"]["retryable"]),
        (&json!("away"), &json!(true))
    );
    assert_eq!(
        answer["error"]["message"],
        json!("The database at `/firstorder-no-such-folder/firstorder` cannot be reached.")
    );
    assert!(!answer.to_string().contains("nobody"), "{answer}");
}

/// A database that its server refuses to open is refused `usage`, since the address is what is wrong, and named by its host and its name alone.
///
/// Scenario: a test database is made and its address handed to the program, then the test database is removed before the program serves it.
///
/// Expected behavior:
/// - it exits 2 with one line, the refusal `usage`, whose message says that the database refused the connection with Postgres's code for a database that does not exist, `3D000`.
#[tokio::test]
async fn a_database_that_its_server_refuses_is_usage() {
    let test = fresh().await;
    let policy = folder("served refused", "OPS", "grace@example.com");
    let mut command = serve(&on(&policy, free()).each_ref().map(String::as_str));
    test.hand_to(&mut command, VARIABLE);
    test.remove().await.unwrap();

    let (exit, answer) = ended(&mut command);

    assert_eq!(exit, Some(2), "{answer}");
    assert!(admitted(&answer), "{answer}");
    let message = answer["error"]["message"].as_str().unwrap();
    assert!(message.contains("refused the connection"), "{message}");
    assert!(
        message.ends_with("Postgres failed with `3D000`."),
        "{message}"
    );
}

/// An address to listen on that another program holds is refused `address_taken` before anything connects.
///
/// Scenario: the test holds an address of the loopback, and the program is told to listen on it, its database named by an address that cannot be reached.
///
/// Expected behavior:
/// - it exits 4 with one line, which the committed schema admits: the refusal `address_taken`, not to be tried again as it was sent, and not `away`, since it listens before it connects.
#[test]
fn an_address_that_another_program_holds_is_taken() {
    let held = TcpListener::bind("127.0.0.1:0").unwrap();
    let policy = folder("served taken", "OPS", "grace@example.com");
    let mut command = serve(
        &on(&policy, held.local_addr().unwrap())
            .each_ref()
            .map(String::as_str),
    );
    command.env(VARIABLE, NOWHERE);

    let (exit, answer) = ended(&mut command);

    assert_eq!(exit, Some(4), "{answer}");
    assert!(admitted(&answer), "{answer}");
    assert_eq!(
        (&answer["error"]["code"], &answer["error"]["retryable"]),
        (&json!("address_taken"), &json!(false))
    );
}

/// An address to listen on that is not this machine's is refused `usage`, with the system's own words.
///
/// Scenario: the program is told to listen on an address of a network kept for documentation, `192.0.2.1`, its database named by an address that cannot be reached.
///
/// Expected behavior:
/// - it exits 2 with one line, the refusal `usage`, whose message names the address and gives the system's words after it.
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
