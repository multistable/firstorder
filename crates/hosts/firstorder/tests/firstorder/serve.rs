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

/// The schema of a line that `serve` says before its answer, as the repository holds it.
const SAYINGS: &str = include_str!("../../../../../contracts/serve-sayings.json");

/// The address that a test tells the program to listen on: a port of the loopback that the system chooses, which the program says.
pub(crate) const LOOPBACK: &str = "127.0.0.1:0";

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
pub(crate) fn on(policy: &Path, listen: &str) -> [String; 4] {
    [
        "--policy".to_owned(),
        policy.to_str().unwrap().to_owned(),
        "--listen".to_owned(),
        listen.to_owned(),
    ]
}

/// Starts `command`, which runs `serve`, and returns it with the address that it says that it listens on, once it says so, within [`WAIT`]. It fails the test, by the words for where it listens, where the program does not say so in time, or says another line first; and where the line is not one that the committed schema of what `serve` says admits, or names an address that is not the loopback's, which another machine might reach.
pub(crate) fn started(command: &mut Command) -> (Running, SocketAddr) {
    let mut running = Running::reading(command);
    let line = running
        .line()
        .expect("the program says where it listens in time");
    let said: Value = serde_json::from_str(&line).unwrap_or_default();
    assert_eq!(
        said["said"], "listening",
        "the program says where it listens in time: {line}"
    );
    let schema: Value = serde_json::from_str(SAYINGS).unwrap();
    assert!(
        jsonschema::validator_for(&schema).unwrap().is_valid(&said),
        "{line}"
    );
    let address: SocketAddr = said["address"].as_str().unwrap().parse().unwrap();
    assert!(address.ip().is_loopback(), "{line}");
    (running, address)
}

/// Asks `path` of the server at `address`, where it said that it listens, and returns the status that it answers. It connects once, and waits for the connection, the request and the answer together, within one [`WAIT`] from the start: where the program does not take the connection, take the request or answer within it, the test fails, saying which of them it waited for. Only a status line answers: an answer that is empty, or that is none, fails the test by the words for the answer.
#[expect(
    clippy::disallowed_methods,
    reason = "what the program is asked is waited for within one `WAIT` from the start, as every other wait on it is bounded by `WAIT`"
)]
pub(crate) fn asked(address: SocketAddr, path: &str) -> u16 {
    let start = Instant::now();
    let left = |what: &str| {
        WAIT.checked_sub(start.elapsed())
            .filter(|left| !left.is_zero())
            .expect(what)
    };
    let mut stream =
        TcpStream::connect_timeout(&address, left("the program takes the connection in time"))
            .expect("the program takes the connection in time");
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
    status.unwrap_or_else(|| panic!("the program answers in time: {answer:?}"))
}

/// Sends `signal` to the program that `running` runs, by its name, and returns the status that it exits with and the last line that it printed, its answer, with nothing on standard error. Each line between what the test read and the answer is a saying that the committed schema of what `serve` says admits: where one is not, it fails the test by the words for the sayings.
pub(crate) fn stopped(running: Running, signal: &str) -> (Option<i32>, Value) {
    let (exit, answer, errors) = stopped_with_errors(running, signal);
    assert!(errors.is_empty(), "{errors:?}");
    (exit, answer)
}

/// The lines that the engine writes to standard error of a beat that met its store lost: the board's store's, or the flow's.
pub(crate) const LOST: [&str; 2] = [
    "The engine's beat failed: board_lost.",
    "The engine's beat failed: flow_lost.",
];

/// Takes the program's next line, within [`WAIT`], and fails the test where it is not the saying that its engine stands by, which the committed schema of what `serve` says admits.
pub(crate) fn stands_by(running: &mut Running) {
    let line = running
        .line()
        .expect("the program says that its engine stands by in time");
    let said: Value = serde_json::from_str(&line).unwrap_or_default();
    assert_eq!(said, json!({"said": "standing_by"}), "{line}");
    let schema: Value = serde_json::from_str(SAYINGS).unwrap();
    assert!(
        jsonschema::validator_for(&schema).unwrap().is_valid(&said),
        "{line}"
    );
}

/// Sends `signal` to the program that `running` runs, as [`stopped`] does, and returns the status that it exits with, its answer, and each line of its standard error, which the caller holds to what may be there.
pub(crate) fn stopped_with_errors(
    running: Running,
    signal: &str,
) -> (Option<i32>, Value, Vec<String>) {
    let (exit, answer, _, errors) = halted(running, signal);
    (exit, answer, errors)
}

/// Sends `signal` to the program that `running` runs, by its id, and returns the status that it exits with, its answer, each saying between what the test read and that answer, and each line of its standard error.
pub(crate) fn halted(
    running: Running,
    signal: &str,
) -> (Option<i32>, Value, Vec<Value>, Vec<String>) {
    let sent = Command::new("kill")
        .args([format!("-{signal}"), running.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
    let read = running.heard();
    let output = running.output();
    let printed = String::from_utf8_lossy(&output.stdout);
    let after: Vec<&str> = printed.lines().skip(read).collect();
    let Some((answer, sayings)) = after.split_last() else {
        panic!("the program answers on a line after what the test read: {printed}");
    };
    let schema: Value = serde_json::from_str(SAYINGS).unwrap();
    let sayings_admitted = jsonschema::validator_for(&schema).unwrap();
    let mut said = Vec::new();
    for saying in sayings {
        let saying: Value = serde_json::from_str(saying).unwrap_or_default();
        assert!(
            sayings_admitted.is_valid(&saying),
            "the program says nothing before its answer but sayings: {printed}"
        );
        said.push(saying);
    }
    let errors = String::from_utf8_lossy(&output.stderr)
        .lines()
        .map(str::to_owned)
        .collect();
    (
        output.status.code(),
        serde_json::from_str(answer).unwrap(),
        said,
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
/// Scenario: the program serves a made-up policy that holds on an empty test database, named by `FIRSTORDER_DATABASE`, on a port of the loopback that the system chooses, and is asked `/healthz` and `/readyz` where it says that it listens, then sent a request to end; then it serves the same policy on the same database again, now migrated, and is sent an interrupt.
///
/// Expected behavior:
/// - each time, both paths answer 200, and the board's store then reads the policy kept, number 1: the second run, whose files are the same, keeps none;
/// - each time, it first says, on a line that the committed schema of what it says admits, the address of the loopback that it listens on;
/// - the second time, its engine stands by, since the first's lease stands, and it says so on a line that the schema admits;
/// - each time, it then exits 0 with one line more and nothing on standard error, which the committed schema admits: its result is the address that it said and the policy 1, its arguments are the folder and the address that it was given, port 0, and it offers nothing to run next.
#[tokio::test]
async fn serve_migrates_answers_and_stops_on_a_signal() {
    let test = fresh().await;
    let policy = folder("served", "OPS", "grace@example.com");
    let store = PostgresStore::new(test.database().clone());

    for signal in ["TERM", "INT"] {
        let mut command = serve(&on(&policy, LOOPBACK).each_ref().map(String::as_str));
        test.hand_to(&mut command, VARIABLE);
        let (mut running, listen) = started(&mut command);
        if signal == "INT" {
            stands_by(&mut running);
        }
        let health = asked(listen, "/healthz");
        let ready = asked(listen, "/readyz");
        let (_, kept) = store.policy(store.begin().await.unwrap()).await.unwrap();
        let kept = kept.map(|kept| kept.number.get().get());
        let (exit, answer) = stopped(running, signal);

        assert_eq!((health, ready, kept), (200, 200, Some(1)), "{signal}");
        assert_eq!(exit, Some(0), "{signal}: {answer}");
        assert!(admitted(&answer), "{answer}");
        assert_eq!(
            answer,
            json!({
                "ok": true,
                "command": "firstorder serve",
                "args": {"policy": policy.to_str().unwrap(), "listen": LOOPBACK},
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
    let mut command = serve(&on(&policy, LOOPBACK).each_ref().map(String::as_str));
    test.hand_to(&mut command, VARIABLE);
    let (running, listen) = started(&mut command);
    let ready = asked(listen, "/readyz");
    let (exit, answer) = stopped(running, "TERM");
    let access = test.installed("access_migrations").await.unwrap();
    let board = test.installed("board_migrations").await.unwrap();
    test.remove().await.unwrap();

    assert_eq!(ready, 200);
    assert_eq!(exit, Some(0), "{answer}");
    let (Some(access), Some(board)) = (access.iter().max(), board.iter().min()) else {
        panic!("a history holds no migration: {access:?}, {board:?}");
    };
    assert!(
        access < board,
        "access's at {access}, the board's at {board}"
    );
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
/// - it still stops on a request to end, with exit 0;
/// - each line of its standard error is the engine's for a beat that met the store lost.
#[tokio::test]
async fn serve_is_not_ready_once_its_database_is_gone() {
    let test = fresh().await;
    let policy = folder("served unready", "OPS", "grace@example.com");
    let mut command = serve(&on(&policy, LOOPBACK).each_ref().map(String::as_str));
    test.hand_to(&mut command, VARIABLE);
    let (running, listen) = started(&mut command);

    let before = asked(listen, "/readyz");
    test.remove().await.unwrap();
    let after = asked(listen, "/readyz");
    let health = asked(listen, "/healthz");
    let (exit, answer, errors) = stopped_with_errors(running, "TERM");

    assert_eq!((before, after, health), (200, 503, 200));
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
    let mut command = serve(&on(&policy, LOOPBACK).each_ref().map(String::as_str));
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
    let mut command = serve(
        &on(&policy, &listen.to_string())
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
    let mut command = serve(
        &on(&policy, &listen.to_string())
            .each_ref()
            .map(String::as_str),
    );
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
    let mut command = serve(&on(&policy, LOOPBACK).each_ref().map(String::as_str));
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

/// A token that no header may hold, or that is no UTF-8 text, is refused `usage` as `serve` starts, before it connects to anything, so that no forge is asked by it.
///
/// Scenario: the program serves a made-up policy that holds, its database named by an address that cannot be reached, once with `FIRSTORDER_FORGE_TOKEN` set to a made-up token followed by a line feed, as a file of one line gives it, and once to the one byte `0xff`.
///
/// Expected behavior:
/// - each exits 2 with one line, which the committed schema admits: the refusal `usage`, and not `away`, since it reads the token before it connects;
/// - each message names `FIRSTORDER_FORGE_TOKEN`, and holds nothing of the token.
#[test]
fn a_token_that_no_header_may_hold_or_that_is_no_text_is_refused_as_serve_starts() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;

    let policy = folder("served refused token", "OPS", "grace@example.com");
    let tokens = [
        OsString::from("made-up-token-0000\n"),
        OsString::from_vec(vec![0xff]),
    ];

    for token in tokens {
        let mut command = serve(&on(&policy, LOOPBACK).each_ref().map(String::as_str));
        command
            .env(VARIABLE, NOWHERE)
            .env(cli::FORGE_TOKEN_VARIABLE, &token);

        let (exit, answer) = ended(&mut command);

        assert_eq!(exit, Some(2), "{token:?} {answer}");
        assert!(admitted(&answer), "{token:?} {answer}");
        assert_eq!(answer["error"]["code"], json!("usage"), "{token:?}");
        let message = answer["error"]["message"].as_str().unwrap();
        assert!(message.contains("FIRSTORDER_FORGE_TOKEN"), "{message}");
        assert!(!message.contains("made-up"), "{message}");
    }
}
