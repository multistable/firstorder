// SPDX-License-Identifier: Apache-2.0
//! `serve`, run by the built program on a test database of its own, asked over HTTP and stopped by a signal. What its front makes of a delivery of the forge's app is in `deliveries`, the key that each of its parts signs with in `keys`, where its front's metrics are in `metrics`, how it reads the issuer that people sign in at, and signs them in from a browser, in `sign_in`, what its pages answer, and to whom, in `pages`, its two parts beside each other are in `parts`, which build it says that it is in `ready`, its refusal of the forge's token as it starts in `token`, and what it does on a database that nobody made ready for it in `unfit`.

mod deliveries;
mod keys;
mod metrics;
mod pages;
mod parts;
mod ready;
mod sign_in;
mod token;
mod unfit;

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::os::unix::process::ExitStatusExt;
use std::process::Command;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use board_application::Store;
use board_infrastructure::PostgresStore;
use pg::{Bound, DatabaseRoles, TestDatabase, Timeouts};
use serde_json::{Value, json};

use crate::handed::address_as;
use crate::logged::{logged, lost, no_database};
use crate::organisations::{log, made, migrated};
use crate::policy::folder;
use crate::running::{Running, WAIT, ended, program};
use crate::schema::admitted;
use crate::unreached::NOWHERE;

pub(crate) use keys::{engine, front, order_signing_key, signing_key};

/// The schema of `serve`, as the repository holds it.
pub(crate) const SCHEMA: &str = include_str!("../../../../../contracts/serve.json");

/// The schema of a line that `serve`, `up` or `smoke` says before its answer, as the repository holds it.
pub(crate) const SAYINGS: &str = include_str!("../../../../../contracts/serve-sayings.json");

/// The address that a test tells the program to listen on: a port of the loopback that the system chooses, which the program says.
pub(crate) const LOOPBACK: &str = "127.0.0.1:0";

/// The variable that names the database to serve on.
pub(crate) use cli::DATABASE_VARIABLE as VARIABLE;

/// How long each role of a test's database waits for a lock and sits idle there, as `up` gives the roles that it makes: a program that a test runs waits as its role's own settings say.
pub(crate) const WAITS: Timeouts = Timeouts {
    lock: Duration::from_secs(5),
    idle: Duration::from_secs(10),
};

/// Makes an empty test database of its own, whose server holds the two database roles that the tests name to `migrate`.
pub(crate) async fn fresh() -> TestDatabase {
    let DatabaseRoles { callers, platform } = TestDatabase::ROLES;
    TestDatabase::create_with(WAITS, &[callers, platform])
        .await
        .unwrap()
}

/// The id of the organisation that `up` makes, as access names it, which the tests make by `org create` for a program to serve.
pub(crate) const LOCAL: &str = access_infrastructure::LOCAL;

/// Returns `test` as its migrations' database role takes it, bound to the organisation [`LOCAL`]: what a test builds access's store, and the board's units that it hands that store, from.
pub(crate) fn local(test: &TestDatabase) -> Bound {
    access_infrastructure::bound(test.database().clone(), &LOCAL.parse().unwrap())
}

/// Returns `serve` of the built program with `words` after its own and no `FIRSTORDER_DATABASE`, its output and its errors kept.
pub(crate) fn serve(words: &[&str]) -> Command {
    let mut command = program(&["serve"]);
    command.args(words);
    command
}

/// Returns `serve` of the built program for its front on `test`, as the tests' callers' database role, listening on [`LOOPBACK`].
pub(crate) fn front_of(test: &TestDatabase) -> Command {
    let mut command = front(&["--listen", LOOPBACK]);
    command.env(VARIABLE, address_as(test, TestDatabase::ROLES.callers));
    command
}

/// Returns `serve` of the built program for its engine on `test`, as the tests' platform's database role.
pub(crate) fn engine_of(test: &TestDatabase) -> Command {
    let mut command = engine();
    command.env(VARIABLE, address_as(test, TestDatabase::ROLES.platform));
    command
}

/// Starts `command`, which runs `serve` for its engine, and returns it once it says that it beats, on its first line, which the committed schema of what `serve` says admits. It fails the test where the program says another line first, or none in time.
pub(crate) fn beating(command: &mut Command) -> Running {
    let mut running = Running::reading(command);
    let line = running
        .line()
        .expect("the program says that its engine beats in time");
    let said: Value = serde_json::from_str(&line).unwrap_or_default();
    assert_eq!(said, json!({"said": "beating"}), "{line}");
    assert!(admitted(SAYINGS, &said), "{line}");
    running
}

/// Starts `command`, which runs `serve` or `up`, and returns it with the address that it says that it listens on, once it says so, within [`WAIT`]. It fails the test, by the words for where it listens, where the program does not say so in time, or says another line first; and where the line is not one that the committed schema of what `serve` says admits, or names an address that is not the loopback's, which another machine might reach.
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
    assert!(admitted(SAYINGS, &said), "{line}");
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

/// Takes the program's next line, within [`WAIT`], and fails the test where it is not the saying that its engine stands by, which the committed schema of what `serve` says admits.
pub(crate) fn stands_by(running: &mut Running) {
    let line = running
        .line()
        .expect("the program says that its engine stands by in time");
    let said: Value = serde_json::from_str(&line).unwrap_or_default();
    assert_eq!(said, json!({"said": "standing_by"}), "{line}");
    assert!(admitted(SAYINGS, &said), "{line}");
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
    signalled(&running, signal);
    heard_out(running)
}

/// Sends `signal` to the program that `running` runs, by its id, and waits for nothing that the program does of it.
pub(crate) fn signalled(running: &Running, signal: &str) {
    let sent = Command::new("kill")
        .args([format!("-{signal}"), running.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
}

/// Waits for the program that `running` runs to end, and returns what [`halted`] does of it.
pub(crate) fn heard_out(running: Running) -> (Option<i32>, Value, Vec<Value>, Vec<String>) {
    let read = running.heard();
    let output = running.output();
    let printed = String::from_utf8_lossy(&output.stdout);
    let after: Vec<&str> = printed.lines().skip(read).collect();
    let Some((answer, sayings)) = after.split_last() else {
        panic!("the program answers on a line after what the test read: {printed}");
    };
    let mut said = Vec::new();
    for saying in sayings {
        let saying: Value = serde_json::from_str(saying).unwrap_or_default();
        assert!(
            admitted(SAYINGS, &saying),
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

/// A statement that fails where the database keeps other than what the making of `local` with no first token kept: no token, four actors and one grant.
const AS_MADE: &str = "DO $$ BEGIN
    IF ((SELECT count(*) FROM tokens), (SELECT count(*) FROM actors), (SELECT count(*) FROM grants))
        <> (0, 4, 1) THEN
        RAISE EXCEPTION 'a token, an actor or a grant was kept or lost since the making';
    END IF;
END $$";

/// `serve` answers its health and its readiness, and stops on a request to end or an interrupt, saying where it listened; and it writes nothing of an organisation's as it starts.
///
/// Scenario: the organisation `local` is made on an empty test database with a made-up policy; the program's front serves there, the database named by `FIRSTORDER_DATABASE`, on a port of the loopback that the system chooses, and is asked `/healthz` and `/readyz` where it says that it listens, then sent a request to end; then it serves on the same database again, and is sent an interrupt.
///
/// Expected behavior:
/// - each time, both paths answer 200, and the board's store then reads the policy that `local` was made with, still its number 2;
/// - each time, it first says, on a line that the committed schema of what it says admits, the address of the loopback that it listens on;
/// - each time, it then exits 0 with one line more and nothing on standard error, which the committed schema admits: its result is the address that it said, its arguments are its part and the address that it was given, port 0, and nothing of its key's file, and it offers nothing to run next;
/// - after both, the log of `local` holds the two lines of its making alone, and the database keeps what that making kept: no token, four actors, the platform's, those of its two kinds of agents and its first admin's, and that admin's grant.
#[tokio::test]
async fn serve_answers_and_stops_on_a_signal() {
    let test = fresh().await;
    made(&test, &folder("served", "OPS", "grace@example.com"));
    let store = PostgresStore::new(local(&test));

    for signal in ["TERM", "INT"] {
        let (running, listen) = started(&mut front_of(&test));
        let health = asked(listen, "/healthz");
        let ready = asked(listen, "/readyz");
        let (_, kept) = store.policy(store.begin().await.unwrap()).await.unwrap();
        let kept = kept.map(|kept| kept.number.get().get());
        let (exit, answer, said, errors) = halted(running, signal);

        assert_eq!((health, ready, kept), (200, 200, Some(2)), "{signal}");
        assert_eq!((said, errors), (vec![], vec![]), "{signal}");
        assert_eq!(exit, Some(0), "{signal}: {answer}");
        assert!(admitted(SCHEMA, &answer), "{answer}");
        assert_eq!(
            answer,
            json!({
                "ok": true,
                "command": "firstorder serve",
                "args": {"part": "front", "listen": LOOPBACK},
                "result": {"listened": listen.to_string()},
                "next_actions": [],
            })
        );
    }
    let lines = log(&test, &LOCAL.parse().unwrap()).await;
    let as_made = test.kept(AS_MADE).await;
    test.remove().await.unwrap();

    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_eq!(as_made, Ok(()));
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

/// `serve` answers that it is not ready once its database is gone, though it runs, and says why in one line; and its engine, another program on that database, runs on too, and tells what it lost.
///
/// Scenario: the program's front serves on a test database of its tables that holds no organisation, and answers `/readyz`, and its engine beats beside it; the test database is then removed, and `/readyz` and `/healthz` are asked again.
///
/// Expected behavior:
/// - `/readyz` answers 200, then 503; `/healthz` answers 200;
/// - each still stops on a request to end, with exit 0;
/// - the front's standard error holds one line, for the one time that it asked the database that was gone: a log line at `warn`, of a connection that was not made, with Postgres's code for a database that is not there, and no name;
/// - each line of the engine's standard error is such a line, or its log line, at `warn`, of a beat that failed, or of a lease not given back, with the code that a store lost gives, the board's or the flow's.
#[tokio::test]
async fn serve_is_not_ready_once_its_database_is_gone() {
    let test = fresh().await;
    migrated(&test);
    let (running, listen) = started(&mut front_of(&test));
    let engine = beating(&mut engine_of(&test));

    let before = asked(listen, "/readyz");
    test.remove().await.unwrap();
    let after = asked(listen, "/readyz");
    let health = asked(listen, "/healthz");
    let (exit, answer, told) = stopped_with_errors(running, "TERM");
    let (engine_exit, engine_answer, errors) = stopped_with_errors(engine, "TERM");

    assert_eq!((before, after, health), (200, 503, 200));
    assert_eq!(exit, Some(0), "{answer}");
    let told: Vec<Value> = told.iter().map(|line| logged(line)).collect();
    assert_eq!(told, [no_database()]);
    assert_eq!(engine_exit, Some(0), "{engine_answer}");
    assert!(errors.iter().all(|error| lost(error)), "{errors:?}");
}

/// A signal that comes while the program starts ends it at once, as the system ends a program, whatever it waits on.
///
/// Scenario: the program serves on a database at a port of the loopback where a test's socket accepts a connection and never answers; once the program has connected, it is sent `TERM`.
///
/// Expected behavior:
/// - it ends within the test's wait, by the signal, with no status of its own;
/// - it prints nothing.
#[test]
fn a_signal_while_serve_starts_ends_it() {
    let database = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = database.local_addr().unwrap().port();
    let (accepted, connected) = mpsc::channel();
    thread::spawn(move || {
        let _ = accepted.send(database.accept());
    });
    let mut command = front(&["--listen", LOOPBACK]);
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
/// - its message names `--listen` and the address; its fix names the flag, and says how its address is written, as the program takes one; and its details give the address, under `listen`.
#[test]
fn an_address_that_another_program_holds_is_taken() {
    let held = TcpListener::bind("127.0.0.1:0").unwrap();
    let listen = held.local_addr().unwrap();
    let mut command = front(&["--listen", &listen.to_string()]);
    command.env(VARIABLE, NOWHERE);

    let (exit, answer) = ended(&mut command);

    assert_eq!(exit, Some(4), "{answer}");
    assert!(admitted(SCHEMA, &answer), "{answer}");
    assert_eq!(
        (&answer["error"]["code"], &answer["error"]["retryable"]),
        (&json!("address_taken"), &json!(false))
    );
    assert_eq!(
        answer["error"]["details"],
        json!({ "listen": listen.to_string() })
    );
    let message = answer["error"]["message"].as_str().unwrap();
    let names = format!("The address that `--listen` gives, `{listen}`, is held already: ");
    assert!(message.starts_with(&names), "{message}");
    assert_eq!(
        answer["fix"],
        "Give `--listen` an address that nothing holds, written `<IP address>:<port>`, or stop the program that holds this one."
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
    let listen: SocketAddr = "192.0.2.1:7171".parse().unwrap();
    let mut command = front(&["--listen", &listen.to_string()]);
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

/// What `--listen` is given that is no address to listen on is said back in neither stream, since it may be a database's address with its password, given to the wrong flag.
///
/// Scenario: the program is told to listen on a database's address whose user's part holds a password, with `FIRSTORDER_LOG` at `trace`, and its two streams are kept whole.
///
/// Expected behavior:
/// - it exits 2 with one line, which the committed schema admits: the refusal `usage`, which names `--listen`;
/// - neither stream holds the password, the user or the host.
#[test]
fn an_address_to_listen_on_that_holds_a_password_is_said_in_neither_stream() {
    let mut command = serve(&[
        "--part",
        "front",
        "--listen",
        "postgresql://keeper:s3cret@db.example/firstorder",
    ]);
    command
        .env(VARIABLE, NOWHERE)
        .env(cli::LOG_VARIABLE, "trace");

    let output = Running::spawn(&mut command).output();

    let [out, err] = [output.stdout, output.stderr].map(|text| String::from_utf8(text).unwrap());
    let answer: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(output.status.code(), Some(2), "{answer}");
    assert!(admitted(SCHEMA, &answer), "{answer}");
    assert_eq!(answer["error"]["code"], "usage");
    assert_eq!(answer["error"]["details"]["argument"], "--listen");
    for held in ["s3cret", "keeper", "db.example"] {
        assert!(!out.contains(held), "standard output holds {held}: {out}");
        assert!(!err.contains(held), "standard error holds {held}: {err}");
    }
}
