// SPDX-License-Identifier: Apache-2.0
//! `serve`, run by the built program on a test database of its own and a made-up policy's folder, asked over HTTP and stopped by a signal.

use std::ffi::OsStr;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use board_application::Store;
use board_infrastructure::PostgresStore;
use pg::{TestDatabase, Timeouts};
use serde_json::{Value, json};

use crate::line;
use crate::policy::folder;
use crate::running::{Running, WAIT};

/// The schema of `serve`, as the repository holds it.
const SCHEMA: &str = include_str!("../../../../../contracts/serve.json");

/// The variable that names the database to serve on.
const VARIABLE: &str = "FIRSTORDER_DATABASE";

/// An address of a database whose socket's folder does not exist, which no server answers at once.
const NOWHERE: &str = "postgres:///firstorder?host=/firstorder-no-such-folder&user=nobody";

/// Makes an empty test database of its own.
async fn fresh() -> TestDatabase {
    let wait = Duration::from_secs(1);
    TestDatabase::create(Timeouts {
        lock: wait,
        idle: wait,
    })
    .await
    .unwrap()
}

/// Returns an address of the loopback that no program held a moment ago.
fn free() -> SocketAddr {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
}

/// Returns `serve` of the built program with `words` after its own and no `FIRSTORDER_DATABASE`, its output and its errors kept.
fn serve(words: &[&str]) -> Command {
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
fn on(policy: &Path, listen: SocketAddr) -> [String; 4] {
    [
        "--policy".to_owned(),
        policy.to_str().unwrap().to_owned(),
        "--listen".to_owned(),
        listen.to_string(),
    ]
}

/// Asks `path` of the server that `running` runs at `listen`, once it accepts a connection, and returns the status that it answers; none where the program ends before it accepts one. It waits on no clock for the connection: each refused one is the event that it tries again on; its write and its read are each bounded by [`WAIT`].
fn asked(running: &mut Running, listen: SocketAddr, path: &str) -> Option<u16> {
    let mut stream = loop {
        if let Ok(stream) = TcpStream::connect(listen) {
            break stream;
        }
        if running.ended() {
            return None;
        }
        std::thread::yield_now();
    };
    stream.set_read_timeout(Some(WAIT)).unwrap();
    stream.set_write_timeout(Some(WAIT)).unwrap();
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: firstorder\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    answer.split(' ').nth(1)?.parse().ok()
}

/// Sends `signal` to the program that `running` runs, by its name, and returns the status that it exits with and the one line that it printed, with nothing on standard error.
fn stopped(running: Running, signal: &str) -> (Option<i32>, Value) {
    let sent = Command::new("kill")
        .args([format!("-{signal}"), running.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
    let output = running.output();
    (output.status.code(), line(&output).unwrap())
}

/// Runs `command` to its end, and returns the status that it exits with and the one line that it printed, with nothing on standard error.
fn ended(command: &mut Command) -> (Option<i32>, Value) {
    let output = Running::spawn(command).output();
    (output.status.code(), line(&output).unwrap())
}

/// Returns whether the committed schema of `serve` admits `answer`.
fn admitted(answer: &Value) -> bool {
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
/// - it still stops on a request to end, with exit 0.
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
    let (exit, answer) = stopped(running, "TERM");

    assert_eq!((before, after, health), (Some(200), Some(503), Some(200)));
    assert_eq!(exit, Some(0), "{answer}");
}

/// A database that cannot be reached is refused `away`, named by its socket's folder and its name alone; an address given as an argument stands over the variable.
///
/// Scenario: the program serves a made-up policy that holds on an address given as `--database` whose socket's folder does not exist, with `FIRSTORDER_DATABASE` set to bytes that are no text.
///
/// Expected behavior:
/// - it exits 7 with one line, which the committed schema admits: the refusal `away`, to be tried again;
/// - its message names the database as `/firstorder-no-such-folder/firstorder`, and so do its details, under `database`; the line holds no user;
/// - it offers `serve` again first, as it ran, with the database as a placeholder, `<database>`, that it says.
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
    assert_eq!(
        answer["error"]["details"],
        json!({ "database": "/firstorder-no-such-folder/firstorder" })
    );
    let again = &answer["next_actions"][0];
    assert_eq!(
        again["command"],
        json!(format!(
            "firstorder serve --policy '{}' --listen {} --database <database>",
            words[1], words[3]
        ))
    );
    assert!(
        again["params"]["database"]["description"].is_string(),
        "{again}"
    );
    assert!(!answer.to_string().contains("nobody"), "{answer}");
}

/// An address whose user and password slipped out of place is refused `usage` before anything connects, given as an argument or held by the variable, and no line holds the password or the user, whether they slipped into the database's name, the host or a socket's folder, or came from `PGHOST`; nor does one whose parameter `password` is named in percent-encoding.
///
/// Scenario: the program serves a made-up policy on each of seven addresses of a user `keeper` and a password `s3cret`: four whose `//` or `:` slipped, one with them percent-encoded with their `@` in the host's place, one with them in the parameter `host`, and one with them in a socket's folder; each given as `--database`, then held by `FIRSTORDER_DATABASE` (the percent-encoded ones hold the placeholder `xxxx` as their password, which the scan for secrets passes over); then on an address that names no host, where `PGHOST` holds them; then on an address given as `--database` whose parameter is named `pass%77ord`, with the placeholder `xxxx` that the scan for secrets passes over.
///
/// Expected behavior:
/// - each exits 2 with one line, which the committed schema admits: the refusal `usage`;
/// - each but the last says that the address does not read, and the last that it holds a password;
/// - no line holds `s3cret`, `xxxx` or `keeper`.
#[test]
fn an_address_out_of_place_is_refused_and_no_line_holds_its_password() {
    let policy = folder("served out of place", "OPS", "grace@example.com");
    let slipped = [
        "postgresql:keeper:s3cret@127.0.0.1:5433/served",
        "postgresql:/keeper:s3cret@127.0.0.1:5433/served",
        "postgresql:///keeper:s3cret@127.0.0.1:5433/served",
        "postgresql://keeper/s3cret@db.example/served",
        "postgresql://keeper%3Axxxx%40127.0.0.1:5433/served",
        "postgresql:///served?host=keeper%3Axxxx%40127.0.0.1",
        "postgresql:///served?host=/keeper:s3cret@run",
    ];
    let mut runs = Vec::new();
    for address in slipped {
        let mut given = serve(&on(&policy, free()).each_ref().map(String::as_str));
        given.args(["--database", address]);
        let mut held = serve(&on(&policy, free()).each_ref().map(String::as_str));
        held.env(VARIABLE, address);
        runs.push((ended(&mut given), "does not read"));
        runs.push((ended(&mut held), "does not read"));
    }
    let mut hosted = serve(&on(&policy, free()).each_ref().map(String::as_str));
    hosted
        .env(VARIABLE, "postgresql:///served")
        .env("PGHOST", "keeper:s3cret@127.0.0.1");
    runs.push((ended(&mut hosted), "does not read"));
    let mut encoded = serve(&on(&policy, free()).each_ref().map(String::as_str));
    encoded.args([
        "--database",
        "postgresql://keeper@db.example/served?pass%77ord=xxxx",
    ]);
    runs.push((ended(&mut encoded), "holds a password"));

    for ((exit, answer), said) in runs {
        assert_eq!(exit, Some(2), "{answer}");
        assert!(admitted(&answer), "{answer}");
        assert_eq!(answer["error"]["code"], json!("usage"));
        let message = answer["error"]["message"].as_str().unwrap();
        assert!(message.contains(said), "{message}");
        for secret in ["s3cret", "xxxx", "keeper"] {
            assert!(!answer.to_string().contains(secret), "{answer}");
        }
    }
}

/// TLS asked for by an address, or by the environment's `PGSSLMODE` for an address that names no `sslmode`, is refused `usage` as the address is read, before anything connects, since this build speaks no TLS to its database; the refusal says which asked, and its fix stops that one asking.
///
/// Scenario: the program serves a made-up policy on an address given as `--database` whose `sslmode` is `require`, then held by `FIRSTORDER_DATABASE` with `sslmode` of `verify-full`; then on an address held by the variable that names no `sslmode`, with `PGSSLMODE` set to `require`; then on that address with `PGSSLMODE` set to `prefer`, as the fix says, where no database answers.
///
/// Expected behavior:
/// - the first three exit 2 with one line, which the committed schema admits: the refusal `usage`, whose message says that this build speaks no TLS;
/// - the first two say that the address asks, by its `sslmode`, and their fix says to leave it out of the address or set it to `disable` or `prefer`;
/// - the third says that the environment asks, by `PGSSLMODE`, and its fix says to unset it or set it to `disable` or `prefer`;
/// - the last is not refused for TLS: it reads, and is `away`.
#[test]
fn an_address_that_asks_for_tls_is_refused_as_it_is_read() {
    let policy = folder("served over tls", "OPS", "grace@example.com");
    let mut given = serve(&on(&policy, free()).each_ref().map(String::as_str));
    given.args([
        "--database",
        "postgresql://keeper@127.0.0.1:5433/served?sslmode=require",
    ]);
    let mut held = serve(&on(&policy, free()).each_ref().map(String::as_str));
    held.env(
        VARIABLE,
        "postgresql://keeper@127.0.0.1:5433/served?sslmode=verify-full",
    );

    let mut asked = serve(&on(&policy, free()).each_ref().map(String::as_str));
    asked.env(VARIABLE, NOWHERE).env("PGSSLMODE", "require");
    let mut fixed = serve(&on(&policy, free()).each_ref().map(String::as_str));
    fixed.env(VARIABLE, NOWHERE).env("PGSSLMODE", "prefer");

    let runs = [
        (ended(&mut given), "by its `sslmode`", "Leave `sslmode` out"),
        (ended(&mut held), "by its `sslmode`", "Leave `sslmode` out"),
        (ended(&mut asked), "by `PGSSLMODE`", "Unset `PGSSLMODE`"),
    ];
    let (exit, answer) = ended(&mut fixed);

    for ((exit, answer), asker, fix) in runs {
        assert_eq!(exit, Some(2), "{answer}");
        assert!(admitted(&answer), "{answer}");
        assert_eq!(answer["error"]["code"], json!("usage"));
        let message = answer["error"]["message"].as_str().unwrap();
        assert!(message.contains("speaks no TLS"), "{message}");
        assert!(message.contains(asker), "{message}");
        let said = answer["fix"].as_str().unwrap();
        assert!(said.starts_with(fix), "{said}");
        assert!(said.contains("`disable` or `prefer`"), "{said}");
    }
    assert_eq!(exit, Some(7), "{answer}");
    assert_eq!(answer["error"]["code"], json!("away"), "{answer}");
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

/// A database that its server refuses to open is refused `usage`, since the address is what is wrong, and named by its host and its name alone.
///
/// Scenario: a test database is made and its address handed to the program, then the test database is removed before the program serves it.
///
/// Expected behavior:
/// - it exits 2 with one line, the refusal `usage`, whose message says that the database refused the connection;
/// - its details give Postgres's code for a database that does not exist, `3D000`, under `postgres_code`, and the database by its host and its name, under `database`.
#[tokio::test]
async fn a_database_that_its_server_refuses_is_usage() {
    let test = fresh().await;
    let policy = folder("served refused", "OPS", "grace@example.com");
    let mut command = serve(&on(&policy, free()).each_ref().map(String::as_str));
    test.hand_to(&mut command, VARIABLE);
    let name = test.name().to_owned();
    test.remove().await.unwrap();

    let (exit, answer) = ended(&mut command);

    assert_eq!(exit, Some(2), "{answer}");
    assert!(admitted(&answer), "{answer}");
    let message = answer["error"]["message"].as_str().unwrap();
    assert!(message.contains("refused the connection"), "{message}");
    let details = &answer["error"]["details"];
    assert_eq!(details["postgres_code"], json!("3D000"), "{answer}");
    let database = details["database"].as_str().unwrap();
    assert!(database.ends_with(&format!("/{name}")), "{answer}");
}

/// Reads one message of Postgres's protocol from `stream`, its length first, and returns its body.
fn message(stream: &mut TcpStream) -> std::io::Result<Vec<u8>> {
    let mut length = [0; 4];
    stream.read_exact(&mut length)?;
    let mut body = vec![0; usize::try_from(u32::from_be_bytes(length)).unwrap_or(4) - 4];
    stream.read_exact(&mut body)?;
    Ok(body)
}

/// Stands in for a Postgres server that asks for GSSAPI: takes one connection of `database`, answers a request for TLS, whose body is its code, 80877103, with `N`, answers the first message after it with the request for GSSAPI, and holds the connection until the client closes it or [`WAIT`] passes.
fn asks_for_gssapi(database: &TcpListener) -> std::io::Result<()> {
    let (mut stream, _) = database.accept()?;
    stream.set_read_timeout(Some(WAIT))?;
    if message(&mut stream)? == 80_877_103_u32.to_be_bytes() {
        stream.write_all(b"N")?;
        message(&mut stream)?;
    }
    stream.write_all(&[b'R', 0, 0, 0, 8, 0, 0, 0, 7])?;
    stream.read_to_end(&mut Vec::new())?;
    Ok(())
}

/// A server that asks for a way to sign in that the driver lacks is refused `usage`, which says only what is known: the driver failed, and Postgres gave no code.
///
/// Scenario: a test's socket on the loopback stands in for a Postgres server that asks for GSSAPI: it answers a request for TLS with `N`, and the program's first message with the request for GSSAPI; the program serves a made-up policy on a database at that socket.
///
/// Expected behavior:
/// - it exits 2 with one line, which the committed schema admits: the refusal `usage`, whose message says that the driver failed and Postgres gave no code, and not that Postgres had not answered;
/// - its fix says first to see that the database asks for a password, and then to report the refusal;
/// - its details give the database by its host and its name.
#[test]
fn a_server_that_asks_for_a_way_to_sign_in_that_the_driver_lacks_is_usage() {
    let policy = folder("served by gssapi", "OPS", "grace@example.com");
    let database = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = database.local_addr().unwrap().port();
    thread::spawn(move || asks_for_gssapi(&database));
    let mut command = serve(&on(&policy, free()).each_ref().map(String::as_str));
    command.env(
        VARIABLE,
        format!("postgresql://keeper@127.0.0.1:{port}/served"),
    );

    let (exit, answer) = ended(&mut command);

    assert_eq!(exit, Some(2), "{answer}");
    assert!(admitted(&answer), "{answer}");
    assert_eq!(answer["error"]["code"], json!("usage"), "{answer}");
    let message = answer["error"]["message"].as_str().unwrap();
    assert!(
        message.ends_with("The driver failed, and Postgres gave no code."),
        "{message}"
    );
    let fix = answer["fix"].as_str().unwrap();
    assert!(
        fix.starts_with("See that the database asks its clients for a password"),
        "{fix}"
    );
    assert!(fix.contains("If it does, report the refusal"), "{fix}");
    assert_eq!(
        answer["error"]["details"]["database"],
        json!("127.0.0.1/served"),
        "{answer}"
    );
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
