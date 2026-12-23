// SPDX-License-Identifier: Apache-2.0
//! `serve` where no run of the built program can show it: a failure that the program cannot be made to meet on a test's machine, and a start and a stop under settings that a test chooses, its forge's address among them, run in the test's own process.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::process::Command;
use std::str::FromStr;
use std::sync::mpsc;
use std::time::Duration;

use board_application::Failure;
use cli::{Serve, Serving, Unserved};
use flow_application::{Failed, Landing};
use flow_processes::Told;
use landing_infrastructure::GitHub;
use pg::{Address, TestDatabase, Timeouts};
use tokio::sync::oneshot;
use wire::board::CardId;
use wire::{Code, Open, Saying};

use super::{SETTINGS, Server, Settings, served};
use crate::read::OnGitHub;
use crate::refusals::{unopened, unstored};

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

/// Returns landing over GitHub at an address where nothing listens, by no account: these tests' boards hold no pull, so the engine never asks it.
fn nowhere() -> Landing {
    Landing::new(GitHub::new("http://127.0.0.1:1", None).unwrap())
}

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

/// The address that a test's server is asked to listen on: a port of the loopback that the system chooses, which the server says.
const LOOPBACK: &str = "127.0.0.1:0";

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
        first_token: None,
    }
}

/// Returns a connection to `listen`, where the server said that it listens.
fn connected(listen: SocketAddr) -> TcpStream {
    let stream = TcpStream::connect(listen).unwrap();
    stream.set_read_timeout(Some(WAIT)).unwrap();
    stream
}

/// Returns the address that `saying` says the server listens on.
fn heard(saying: &Saying) -> SocketAddr {
    match saying {
        Saying::Listening { address } => address.parse().unwrap(),
        Saying::StandingBy => {
            panic!("the server said that its engine stands by, not where it listens")
        }
    }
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
fn refused(unserved: &Unserved) -> (Open<Code>, String, &str) {
    (
        unserved.refusal.code(),
        unserved.refusal.to_string(),
        &unserved.fix,
    )
}

/// A failure of the driver's, for which Postgres gave no code, says only what is known: that the driver failed and Postgres gave no code, not that Postgres never answered, nor that it refused.
///
/// Scenario: the database at an address fails to open with a failure that the driver reported with no code of Postgres's.
///
/// Expected behavior:
/// - the refusal is `usage`, and says that the driver failed and Postgres gave no code, and neither that Postgres had not answered nor that it refused;
/// - its fix says, first, to see that the database asks for a password, plain or SCRAM, and then, if it does, to report the refusal.
#[test]
fn a_failure_of_the_drivers_own_is_not_the_databases_refusal() {
    let address = Address::read("postgresql://keeper@db.example/served").unwrap();
    let failure = pg::Failure::Reported {
        code: None,
        words: "the driver's own words".to_owned(),
    };

    let unserved = unopened(&failure, &address, "serve");

    let (code, message, fix) = refused(&unserved);
    assert_eq!(code, Code::Usage);
    assert!(
        message.ends_with("The driver failed, and Postgres gave no code."),
        "{message}"
    );
    assert!(!message.contains("before"), "{message}");
    assert!(!message.contains("refused"), "{message}");
    let (first, then) = fix.split_once(". ").unwrap();
    assert!(
        first.starts_with("See that the database asks its clients for a password, plain or SCRAM"),
        "{fix}"
    );
    assert!(then.starts_with("If it does, report the refusal"), "{fix}");
}

/// A stop ends within its bound, whatever a client holds open, and the program answers where it listened.
///
/// Scenario: the server serves a test database under settings whose stop waits 300 ms, on a port that the system chooses; once it says where it listens, a client connects there and sends part of a request's head, `GET /he`, and holds the connection open; `/healthz` is asked on another, so that both were accepted; then the server is told to stop.
///
/// Expected behavior:
/// - `/healthz` answers 200;
/// - the server ends within the test's wait, though the client still holds its connection, and answers the address that it said it listens on.
#[tokio::test]
async fn a_stop_ends_within_its_bound_whatever_a_client_holds_open() {
    let test = fresh().await;
    let (stop, stopped) = oneshot::channel::<()>();
    let (tell, told) = mpsc::channel();
    let client = std::thread::spawn(move || {
        let listen = told.recv_timeout(WAIT).unwrap();
        let mut held = connected(listen);
        held.write_all(b"GET /he").unwrap();
        let health = asked(listen, "/healthz");
        stop.send(()).unwrap();
        (listen, held, health)
    });

    let ended = tokio::time::timeout(
        WAIT,
        served(
            serving(&test, LOOPBACK.parse().unwrap()),
            QUICK,
            nowhere(),
            move || {
                Ok(async move {
                    let _ = stopped.await;
                })
            },
            &mut |saying| {
                tell.send(heard(saying)).unwrap();
                true
            },
            |_| {},
        ),
    )
    .await;
    let (listen, held, health) = client.join().unwrap();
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
/// - the server does not serve: it says nothing, and the refusal is `busy`;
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

    let mut said = Vec::new();
    let ended = served(
        serving(&test, LOOPBACK.parse().unwrap()),
        settings,
        nowhere(),
        || Ok(std::future::pending::<()>()),
        &mut |saying| {
            said.push(saying.clone());
            true
        },
        |_| {},
    )
    .await;
    holding.finish().await.unwrap();
    test.remove().await.unwrap();

    assert_eq!(said, []);
    let unserved = ended.err().unwrap();
    let (code, message, fix) = refused(&unserved);
    assert_eq!(code, Code::Busy, "{message}");
    assert!(message.contains("another program holds"), "{message}");
    assert!(fix.contains("Run `serve` again"), "{fix}");
    let details = serde_json::to_value(&unserved.refusal).unwrap()["details"].clone();
    let database = details["database"].as_str().unwrap();
    assert!(database.ends_with(&format!("/{name}")), "{details}");
}

/// The program's own settings are those that `serve`'s description says, so that a change to one is a change to a test too.
///
/// Scenario: the settings that the composition gives `serve` are read.
///
/// Expected behavior:
/// - a connection waits 5 s for a lock and leaves a transaction idle 10 s at most, and a stop waits 10 s at most;
/// - none is zero, which Postgres and a stop would each read as no bound at all.
#[test]
fn the_programs_settings_are_its_own_numbers() {
    let seconds = Duration::from_secs;

    assert_eq!(
        SETTINGS,
        Settings {
            timeouts: Timeouts {
                lock: seconds(5),
                idle: seconds(10),
            },
            stop: seconds(10),
        }
    );
}

/// A failure of the database or of its store reads as the case that it is: a database that cannot be reached, or whose connections each wait out the pool, is `away`; a lock or a connection not given in time while the tables are brought or the policy kept is `busy`; neither is `usage` nor a `bug`.
///
/// Scenario: the database at an address fails to open as `Busy`, then as `Lost`; the board's store fails the migrations and the policy's keeping as `Busy`, then as `Lost`.
///
/// Expected behavior:
/// - each failure to open is `away`;
/// - each `Busy` of the store is `busy`, and each `Lost` is `away`.
#[test]
fn a_failure_of_the_database_reads_as_its_case() {
    let address = Address::read("postgresql://keeper@db.example/served").unwrap();
    let doings = ["The board's migrations", "The policy's keeping"];

    let opened = [pg::Failure::Busy, pg::Failure::Lost]
        .map(|failure| unopened(&failure, &address, "serve").refusal.code());
    let stored = doings.map(|doing| {
        [Failure::Busy, Failure::Lost]
            .map(|failure| unstored(failure, &address, doing, "serve").refusal.code())
    });

    assert_eq!(opened, [Code::Away, Code::Away]);
    assert_eq!(stored, [[Code::Busy, Code::Away], [Code::Busy, Code::Away]]);
}

/// A server told to listen on port 0 says, and answers, the port that the system chose, not the one that it was given.
///
/// Scenario: the server serves a test database on `127.0.0.1:0`, and is told to stop as soon as it serves.
///
/// Expected behavior:
/// - it says once, before it answers, that it listens on `127.0.0.1`, on a port that is not 0;
/// - it answers that it listened on that address.
#[tokio::test]
async fn a_server_on_port_zero_answers_the_port_that_the_system_chose() {
    let test = fresh().await;
    let listen: SocketAddr = LOOPBACK.parse().unwrap();

    let mut said = Vec::new();
    let ended = served(
        serving(&test, listen),
        QUICK,
        nowhere(),
        || Ok(async {}),
        &mut |saying| {
            said.push(heard(saying));
            true
        },
        |_| {},
    )
    .await;
    test.remove().await.unwrap();

    let listened: SocketAddr = ended.ok().unwrap().listened.parse().unwrap();
    assert_eq!(said, [listened]);
    assert_eq!(listened.ip(), listen.ip());
    assert_ne!(listened.port(), 0);
}

/// The engine's line of standard error names a failure by its code, and a card by its id, and nothing of the install; standing by is no line of it.
///
/// Scenario: the engine's loop tells that its beat met the board's store lost, that the advance of a card met the flow's store busy, and that it stands by.
///
/// Expected behavior:
/// - the first two are a line each, of the failure's code, and of the card's id;
/// - standing by is no line.
#[test]
fn the_engines_line_names_the_failures_code_alone() {
    let card = CardId::from_str("00000000-0000-0000-0000-000000000001").unwrap();
    let told = [
        Told::Failed(flow_application::Failure::Board(Failure::Lost)),
        Told::NotAdvanced {
            card,
            failure: flow_application::Failure::Flow(flow_ports::Failure::Busy),
        },
        Told::StandsBy,
    ];

    let lines = told.each_ref().map(super::engine::line);

    assert_eq!(
        lines,
        [
            Some("The engine's beat failed: board_lost.".to_owned()),
            Some(
                "The engine did not advance card 00000000-0000-0000-0000-000000000001: flow_busy."
                    .to_owned()
            ),
            None,
        ]
    );
}

/// The line of a reading that the forge itself failed follows a failed beat's: it names the card by its id and the failure by its code, and nothing that the forge said, nor the time that it named.
///
/// Scenario: the engine's loop tells that the forge failed the reading of a card's pulls, refused, limited until a time, unreachable and unreadable.
///
/// Expected behavior:
/// - a line each, of the card's id and the code `forge_refused`, `forge_limited`, `forge_unreachable` or `forge_unreadable`.
#[test]
fn a_failed_readings_line_names_the_card_and_the_code_alone() {
    let card = CardId::from_str("00000000-0000-0000-0000-000000000001").unwrap();
    let until = serde_json::from_value(serde_json::json!("2027-01-01T00:00:00Z")).unwrap();
    let failed = [
        Failed::Refused,
        Failed::Limited { until },
        Failed::Unreachable,
        Failed::Unreadable,
    ];

    let lines = failed.map(|failed| super::engine::line(&Told::NotRead { card, failed }));

    let said = |code: &str| {
        Some(format!(
            "The engine did not read the pulls of card 00000000-0000-0000-0000-000000000001: {code}."
        ))
    };
    assert_eq!(
        lines,
        [
            said("forge_refused"),
            said("forge_limited"),
            said("forge_unreachable"),
            said("forge_unreadable"),
        ]
    );
}

/// With no token, `serve` builds the forge that its engine reads and asks it nothing, as it starts: a served program with no token, on a board with no pull, is an install that starts.
///
/// Scenario: the server, as the program composes it, with no `FIRSTORDER_FORGE_TOKEN` and its forge at the address of a listener of the test's own, which accepts nothing, serves an empty test database under a policy of one board; the line that says where it listens does not go out, so that it ends there, once its start is done.
///
/// Expected behavior:
/// - it says, once, where it listens, and ends refused `bug`, since that line did not go out;
/// - no connection came to the forge's address.
#[test]
fn with_no_token_serve_starts_and_asks_no_forge() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let test = runtime.block_on(fresh());
    let forge = TcpListener::bind(LOOPBACK).unwrap();
    let at = format!("http://{}", forge.local_addr().unwrap());
    let server = Server {
        variable: None,
        forge: OnGitHub {
            address: &at,
            token: None,
        },
        settings: QUICK,
        errors: |_| {},
    };
    let mut said = Vec::new();

    let ended = server.serve(serving(&test, LOOPBACK.parse().unwrap()), &mut |saying| {
        said.push(heard(saying));
        false
    });
    runtime.block_on(test.remove()).unwrap();

    assert_eq!(said.len(), 1, "{said:?}");
    let unserved = ended.err().unwrap();
    let (code, message, _) = refused(&unserved);
    assert_eq!(code, Code::Bug, "{message}");
    assert!(message.contains("did not go out"), "{message}");
    forge.set_nonblocking(true).unwrap();
    let asked = forge.accept().map(|(_, from)| from);
    assert!(
        asked
            .as_ref()
            .is_err_and(|error| error.kind() == ErrorKind::WouldBlock),
        "{asked:?}"
    );
}

/// The server says where it listens only once it has taken its signals, so that a stop sent on seeing the line is taken.
///
/// Scenario: the server serves a test database on a port that the system chooses; what takes its signals marks that it was called, and stops the server at once; each line that the server says records whether the mark was set.
///
/// Expected behavior:
/// - it says one line, and its signals were taken before it;
/// - it answers.
#[tokio::test]
async fn the_server_says_where_it_listens_once_its_signals_are_taken() {
    let test = fresh().await;
    let taken = Cell::new(false);

    let mut said = Vec::new();
    let ended = served(
        serving(&test, LOOPBACK.parse().unwrap()),
        QUICK,
        nowhere(),
        || {
            taken.set(true);
            Ok(async {})
        },
        &mut |_| {
            said.push(taken.get());
            true
        },
        |_| {},
    )
    .await;
    test.remove().await.unwrap();

    assert_eq!(said, [true]);
    assert!(ended.is_ok());
}

/// A server whose line that it listens did not go out ends at once, before it serves, since nobody would know where.
///
/// Scenario: the server serves a test database on a port that the system chooses, under signals that never come; the line that it says does not go out.
///
/// Expected behavior:
/// - it says one line;
/// - it ends within the test's wait, refusing, and nothing is served at the address that it said.
#[tokio::test]
async fn a_server_whose_line_did_not_go_out_ends_before_it_serves() {
    let test = fresh().await;

    let mut said = Vec::new();
    let ended = tokio::time::timeout(
        WAIT,
        served(
            serving(&test, LOOPBACK.parse().unwrap()),
            QUICK,
            nowhere(),
            || Ok(std::future::pending::<()>()),
            &mut |saying| {
                said.push(heard(saying));
                false
            },
            |_| {},
        ),
    )
    .await;
    test.remove().await.unwrap();

    let [listen] = said.as_slice() else {
        panic!("the server says one line: {said:?}");
    };
    let ended = ended.expect("the server ends at once");
    assert!(ended.is_err());
    assert!(TcpStream::connect(listen).is_err());
}
