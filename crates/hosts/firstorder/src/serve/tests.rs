// SPDX-License-Identifier: Apache-2.0
//! `serve` where no run of the built program can show it: a failure that the program cannot be made to meet on a test's machine, and a start and a stop under settings that a test chooses, run in the test's own process.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::process::Command;
use std::time::Duration;

use cli::{Serving, Unserved};
use pg::{Address, TestDatabase, Timeouts};
use tokio::sync::oneshot;
use wire::Code;

use super::{Settings, served, unopened};

/// The table that keeps the board's history of migrations, whose name names the lock that a run of them takes first.
const BOARDS_HISTORY: &str = "board_migrations";

/// How long a test waits at most, for an answer or for the server to end: under the time that a test may run.
const WAIT: Duration = Duration::from_secs(2);

/// The settings of a test: a lock and an idle transaction waited for 1 s, and a stop that waits 300 ms, at most.
const QUICK: Settings = Settings {
    timeouts: Timeouts {
        lock: Duration::from_secs(1),
        idle: Duration::from_secs(1),
    },
    stop: Duration::from_millis(300),
};

/// Makes an empty test database of its own.
async fn fresh() -> TestDatabase {
    TestDatabase::create(QUICK.timeouts).await.unwrap()
}

/// Returns the whole address of `test`, as `hand_to` gives it to a program's environment: the program, run in the test's own process here, reads it there.
fn address(test: &TestDatabase) -> String {
    let mut command = Command::new("firstorder");
    test.hand_to(&mut command, "FIRSTORDER_DATABASE");
    let given = command
        .get_envs()
        .find_map(|(name, value)| (name == "FIRSTORDER_DATABASE").then_some(value));
    given.flatten().unwrap().to_str().unwrap().to_owned()
}

/// Returns an address of the loopback that no program held a moment ago.
fn free() -> SocketAddr {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
}

/// Returns what `serve` is asked to serve: the test database, under a policy of one board, listening on `listen`.
fn serving(test: &TestDatabase, listen: SocketAddr) -> Serving {
    let roles = [
        "intake",
        "waiting_for_yes",
        "waiting_to_start",
        "working",
        "needs_person",
        "awaiting_signoff",
        "landing",
        "done",
        "dropped",
    ];
    let columns = roles.map(|role| format!("{{ name = \"{role}\", role = \"{role}\" }}"));
    let board = format!(
        "[[board]]\nid = \"main\"\nprefix = \"OPS\"\nreopen_within_days = 14\ncolumns = [{}]\ntypes = {{}}\n",
        columns.join(", ")
    );
    let people = "person = []\n\n[working]\ndays = [\"monday\"]\nzone = \"Europe/London\"\n\n[reminders]\nunseen_after_hours = 24\n";
    Serving {
        database: address(test),
        policy: BTreeMap::from([
            ("board.toml".to_owned(), board),
            ("people.toml".to_owned(), people.to_owned()),
            ("tags.toml".to_owned(), "[tag]\n".to_owned()),
        ]),
        listen,
    }
}

/// Returns a connection to `listen`, once the server accepts one: each refused connection is the event that it tries again on.
fn connected(listen: SocketAddr) -> TcpStream {
    let stream = loop {
        if let Ok(stream) = TcpStream::connect(listen) {
            break stream;
        }
        std::thread::yield_now();
    };
    stream.set_read_timeout(Some(WAIT)).unwrap();
    stream
}

/// Asks `path` of the server at `listen`, and returns the status that it answers.
fn asked(listen: SocketAddr, path: &str) -> Option<u16> {
    let mut stream = connected(listen);
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: firstorder\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    answer.split(' ').nth(1)?.parse().ok()
}

/// Returns the refusal of `unserved`, its code, its message and its fix.
fn refused(unserved: &Unserved) -> (Code, String, &str) {
    (
        unserved.refusal.code(),
        unserved.refusal.to_string(),
        &unserved.fix,
    )
}

/// A failure of the driver's own, which Postgres never saw, is not said to be the database's refusal.
///
/// Scenario: the database at an address fails to open with a failure that the driver reported with no code of Postgres's.
///
/// Expected behavior:
/// - the refusal is `bug`, and says that the driver failed before Postgres answered;
/// - neither its message nor its fix speaks of a refusal or a password.
#[test]
fn a_failure_of_the_drivers_own_is_not_the_databases_refusal() {
    let address = Address::read("postgresql://keeper@db.example/served").unwrap();
    let failure = pg::Failure::Reported {
        code: None,
        words: "the driver's own words".to_owned(),
    };

    let unserved = unopened(&failure, &address);

    let (code, message, fix) = refused(&unserved);
    assert_eq!(code, Code::Bug);
    assert!(
        message.contains("the driver failed before Postgres answered"),
        "{message}"
    );
    for said in [message.as_str(), fix] {
        assert!(!said.contains("refused"), "{said}");
        assert!(!said.contains("password"), "{said}");
    }
}

/// A stop ends within its bound, whatever a client holds open, and the program answers where it listened.
///
/// Scenario: the server serves a test database under settings whose stop waits 300 ms; a client connects and sends part of a request's head, `GET /he`, and holds the connection open; `/healthz` is asked on another, so that both were accepted; then the server is told to stop.
///
/// Expected behavior:
/// - `/healthz` answers 200;
/// - the server ends within the test's wait, though the client still holds its connection, and answers the address that it listened on.
#[tokio::test]
async fn a_stop_ends_within_its_bound_whatever_a_client_holds_open() {
    let test = fresh().await;
    let listen = free();
    let (stop, stopped) = oneshot::channel::<()>();
    let client = std::thread::spawn(move || {
        let mut held = connected(listen);
        held.write_all(b"GET /he").unwrap();
        let health = asked(listen, "/healthz");
        stop.send(()).unwrap();
        (held, health)
    });

    let ended = tokio::time::timeout(
        WAIT,
        served(serving(&test, listen), QUICK, move || {
            Ok(async move {
                let _ = stopped.await;
            })
        }),
    )
    .await;
    let (held, health) = client.join().unwrap();
    drop(held);
    test.remove().await.unwrap();

    assert_eq!(health, Some(200));
    let answer = ended.expect("the stop ends within its bound");
    assert_eq!(answer.ok().unwrap().listened, listen.to_string());
}

/// A lock of the board's migrations that another program holds past the wait is `busy`, which may pass once run again, and neither `away` nor a `bug`.
///
/// Scenario: a test holds the lock that a run of the board's migrations takes first, on a test database whose own connections wait 10 s; the server starts on it under settings whose connections wait 200 ms for a lock.
///
/// Expected behavior:
/// - the server does not serve: the refusal is `busy`;
/// - its message says that another program holds the lock, and its fix says to run `serve` again;
/// - its details give the database by its host and its name, under `database`.
#[tokio::test]
async fn a_lock_of_the_migrations_held_past_its_wait_is_busy() {
    let wait = Duration::from_secs(10);
    let test = TestDatabase::create(Timeouts {
        lock: wait,
        idle: wait,
    })
    .await
    .unwrap();
    let holding = test.hold(BOARDS_HISTORY).await.unwrap();
    let name = test.name().to_owned();
    let settings = Settings {
        timeouts: Timeouts {
            lock: Duration::from_millis(200),
            idle: wait,
        },
        stop: QUICK.stop,
    };

    let ended = served(serving(&test, free()), settings, || {
        Ok(std::future::pending::<()>())
    })
    .await;
    holding.finish().await.unwrap();
    test.remove().await.unwrap();

    let unserved = ended.err().unwrap();
    let (code, message, fix) = refused(&unserved);
    assert_eq!(code, Code::Busy, "{message}");
    assert!(message.contains("another program holds"), "{message}");
    assert!(fix.contains("Run `serve` again"), "{fix}");
    let details = serde_json::to_value(&unserved.refusal).unwrap()["details"].clone();
    let database = details["database"].as_str().unwrap();
    assert!(database.ends_with(&format!("/{name}")), "{details}");
}
