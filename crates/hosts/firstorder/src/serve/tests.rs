// SPDX-License-Identifier: Apache-2.0
//! `serve` where no run of the built program can show it: a failure that the program cannot be made to meet on a test's machine, and a start and a stop under settings that a test chooses, run in the test's own process. A start whose forge stands where the test chooses is in `forge`, and what its router mounts in `mounted`. A start on a log kept without digests is in `undigested`. How the program ends with its engine's loop is in `looped`.

mod forge;
mod looped;
mod mounted;
/// What a router mounts, which these tests and the built program's both read: one file, which both reach.
#[path = "../../tests/shared/mounts.rs"]
mod mounts;
/// The made-up policy that these tests serve and the engine's tests keep: one file, which both reach. The built program's tests serve one of their own.
#[path = "../../tests/shared/policy.rs"]
mod policy;
mod undigested;

use std::cell::Cell;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::mpsc;
use std::time::Duration;

use board_application::{Busy, Failure};
use cli::Serving;
use landing_application::Landing;
use landing_infrastructure::GitHub;
use pg::{Address, TestDatabase, Timeouts};
use serde_json::json;
use tokio::sync::oneshot;
use wire::{Code, Saying};

use super::{SETTINGS, Settings, served};
use crate::handed::{Handed, address};
use crate::refusals::{unopened, unstored};
use crate::refused::parts;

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

/// The address that a test's server is asked to listen on: a port of the loopback that the system chooses, which the server says.
const LOOPBACK: &str = "127.0.0.1:0";

/// Returns what `serve` is asked to serve: the test database, under the tests' made-up policy, listening on `listen`.
fn serving(test: &impl Handed, listen: SocketAddr) -> Serving {
    let files = policy::policy();
    Serving {
        database: address(test),
        people: wire::policy::Policy::read(&files).unwrap().people,
        policy: files,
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

/// Returns the address that `saying`, a line of `serve`'s, says the server listens on, and fails the test where it names an organisation or a person, which `up`'s alone does.
fn heard(saying: &Saying) -> SocketAddr {
    match saying {
        Saying::Listening {
            address,
            organisation,
            person,
        } => {
            assert_eq!((organisation, person), (&None, &None), "{saying:?}");
            address.parse().unwrap()
        }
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

    let refused = unopened(&failure, &address, "serve");

    let (code, message, fix, _) = parts(&refused);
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

/// A server whose certificate was refused is told as one: the refusal says certificate, and its fix speaks of the certificates and of the host, and never of a password.
///
/// Scenario: the database at an address fails to open since its server's certificate was refused, with the TLS library's words for one that no believed authority signed.
///
/// Expected behavior:
/// - the refusal is `usage`, and says that the database was not opened, since the server's certificate was refused;
/// - its fix says to see that `sslrootcert` names the certificate of the authority that signed the server's, that the server's names the address's host, and that it is in date;
/// - its details give the database alone, by its host and its name;
/// - no part of it holds the library's words.
#[test]
fn a_server_whose_certificate_was_refused_is_told_as_one() {
    let address = Address::read("postgresql://keeper@db.example/served").unwrap();
    let failure = pg::Failure::Unbelieved {
        words: "invalid peer certificate: UnknownIssuer".to_owned(),
    };

    let refused = unopened(&failure, &address, "serve");

    let (code, message, fix, details) = parts(&refused);
    assert_eq!(code, Code::Usage);
    assert_eq!(
        message,
        "The database at `db.example/served` was not opened. The server's certificate was refused, so no connection was made."
    );
    assert_eq!(
        fix,
        "See that `sslrootcert`, in the database's address, names the certificate of the authority that signed the server's; that the address names the server by a host that the server's certificate names; and that the server's certificate is in date."
    );
    assert_eq!(details, json!({ "database": "db.example/served" }));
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
    // The board's history names the lock that a run of its migrations takes first.
    let holding = test.hold(board_infrastructure::HISTORY).await.unwrap();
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
    )
    .await;
    holding.finish().await.unwrap();
    test.remove().await.unwrap();

    assert_eq!(said, []);
    let refused = ended.err().unwrap();
    let (code, message, fix, details) = parts(&refused);
    assert_eq!(code, Code::Busy, "{message}");
    assert!(message.contains("another program holds"), "{message}");
    assert!(fix.contains("Run `serve` again"), "{fix}");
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

/// `serve`'s published sentence names the seconds that the program's stop waits, so that a change to the setting cannot leave what `describe` lists false.
///
/// Scenario: the sentence of `serve` that the commands publish is read for each number of seconds that it says a wait takes at most, in the form `waiting <n> s at most`.
///
/// Expected behavior:
/// - it names one such wait, of whole seconds, which is the stop of the program's own settings.
#[test]
fn serves_sentence_names_the_seconds_that_its_stop_waits() {
    let said: Vec<Duration> = cli::SERVE
        .says
        .split("waiting ")
        .skip(1)
        .filter_map(|after| after.split_once(" s at most")?.0.parse().ok())
        .map(Duration::from_secs)
        .collect();

    assert_eq!(said, [SETTINGS.stop]);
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
        [Failure::Busy(Busy::NotGiven), Failure::Lost]
            .map(|failure| unstored(failure, &address, doing, "serve").refusal.code())
    });

    assert_eq!(opened, [Code::Away, Code::Away]);
    assert_eq!(stored, [[Code::Busy, Code::Away], [Code::Busy, Code::Away]]);
}

/// A policy's number that another writer kept first is `busy`, and is said as what happened: no wait and no lock, which a reader would look for in vain.
///
/// Scenario: the board's store fails the policy's keeping since another writer kept a policy of its number first.
///
/// Expected behavior:
/// - the refusal is `busy`, and says that nothing was kept, since another writer kept a policy first under the number that this one was to take;
/// - its fix says to run `serve` again, which then reads that policy.
#[test]
fn a_policys_number_that_another_writer_kept_first_is_busy_and_said_so() {
    let address = Address::read("postgresql://keeper@db.example/served").unwrap();
    let taken = Failure::Busy(Busy::NumberTaken);

    let refused = unstored(taken, &address, "The policy's keeping", "serve");

    let (code, message, fix, _) = parts(&refused);
    assert_eq!(code, Code::Busy);
    assert_eq!(
        message,
        "The policy's keeping on the database at `db.example/served` kept nothing: another writer kept a policy first, under the number that this one was to take."
    );
    assert_eq!(
        fix,
        "Run `serve` again: it then reads the policy that the other writer kept."
    );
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
    )
    .await;
    test.remove().await.unwrap();

    let listened: SocketAddr = ended.ok().unwrap().listened.parse().unwrap();
    assert_eq!(said, [listened]);
    assert_eq!(listened.ip(), listen.ip());
    assert_ne!(listened.port(), 0);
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
