// SPDX-License-Identifier: Apache-2.0
//! `serve` where no run of the built program can show it: a failure that the program cannot be made to meet on a test's machine, and a start and a stop under settings that a test chooses, run in the test's own process. A start whose forge stands where the test chooses is in `forge`, what its router mounts in `mounted`, what its pages answer in `pages`, and what its metrics do in `metrics`. A claim that its calls answer and its keys sign is in `claimed`. How a front logs in to its database by a token is in `login`, how the program ends with its engine's loop in `looped`, an engine that runs alone in `alone`, which database role each part runs as in `roles`, and what the start check refuses in `unready`.

mod alone;
/// What a test puts on the program's database by hand, which these tests, the built program's and the engine's take: one file, which each reaches.
#[path = "../../tests/shared/by_hand.rs"]
mod by_hand;
mod claimed;
mod forge;
mod login;
mod looped;
mod metrics;
mod mounted;
/// What a router mounts, which these tests and the built program's both read: one file, which both reach.
#[path = "../../tests/shared/mounts.rs"]
mod mounts;
mod pages;
mod paths;
mod roles;
mod unready;

use std::cell::Cell;
use std::future::Future;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::mpsc;
use std::time::Duration;

use board_application::{Busy, Failure};
use cli::{ListenFlag, Part, Refused, Serving};
use landing_application::Landing;
use landing_infrastructure::GitHub;
use outward::TestServer;
use pg::{Address, DatabaseRoles, TestDatabase, Timeouts};
use serde_json::json;
use tokio::sync::oneshot;
use wire::{Code, Saying};

use super::signing::tests::Folder;
use super::{Ready, SETTINGS, Settings, SigningIn, bound, listening, run, served};
use crate::database::tests::{by_password, opener};
use crate::handed::address_as;
use crate::refusals::{unopened, unstored};
use crate::refused::parts;
use crate::tables::migrated;

/// How long a test waits at most, for an answer or for the server to end: under the time that a test may run.
const WAIT: Duration = Duration::from_secs(2);

/// The settings of a test: a stop that waits 300 ms at most.
const QUICK: Settings = Settings {
    stop: Duration::from_millis(300),
};

/// Returns landing over a stand-in for GitHub that is not there, by no account: these tests' boards hold no pull, so the engine never asks it.
fn nowhere() -> Landing {
    let (_, outward) = TestServer::start(Vec::new(), None).unwrap();
    Landing::new(GitHub::new(outward, "http://127.0.0.1", None).unwrap())
}

/// Makes a test database of its own, brought to the program's tables, which holds no organisation, and which the tests' two database roles reach.
pub(super) async fn fresh() -> TestDatabase {
    fresh_with(TestDatabase::TIMEOUTS).await
}

/// Makes the database of [`fresh`], each role of which waits for a lock and sits idle there as `timeouts` say.
async fn fresh_with(timeouts: Timeouts) -> TestDatabase {
    let DatabaseRoles { callers, platform } = TestDatabase::ROLES;
    let test = TestDatabase::create_with(timeouts, &[callers, platform])
        .await
        .unwrap();
    let shown = Address::read("postgresql://keeper@db.example/served").unwrap();
    let brought = migrated(test.database(), TestDatabase::ROLES, &shown, "migrate").await;
    brought.ok().unwrap();
    test
}

/// The address that a test's server is asked to listen on: a port of the loopback that the system chooses, which the server says.
const LOOPBACK: &str = "127.0.0.1:0";

/// Returns what `serve` is asked to serve: its front on the test database, as the callers' database role, listening on [`LOOPBACK`], told no address for its metrics and no issuer, with a key drawn for the test, which `folder` holds.
fn front(test: &TestDatabase, folder: &Folder) -> Serving {
    let [signing_key, _] = folder.key("front");
    Serving {
        database: by_password(address_as(test, TestDatabase::ROLES.callers)),
        part: Part::Front {
            listen: LOOPBACK.parse().unwrap(),
            metrics: None,
            signing_key,
            checking_key: None,
            delivery_secret: None,
            issuer: None,
        },
    }
}

/// Returns what `serve` is asked to serve: its engine on the test database, as the platform's database role, with a key drawn for the test, which `folder` holds.
fn engine(test: &TestDatabase, folder: &Folder) -> Serving {
    let [order_signing_key, _] = folder.key("engine");
    Serving {
        database: by_password(address_as(test, TestDatabase::ROLES.platform)),
        part: Part::Engine { order_signing_key },
    }
}

/// Runs both parts on `test`, each as its own of the tests' two database roles, as `up` runs them once its database is ready: listening on [`LOOPBACK`], until what `stops` gives ends, stopping as `settings` say, and saying each line to `saying`.
async fn both<F>(
    test: &TestDatabase,
    settings: Settings,
    stops: impl FnOnce() -> Result<F, Box<Refused>>,
    saying: &mut dyn FnMut(&Saying) -> bool,
) -> Result<(), Box<Refused>>
where
    F: Future<Output = ()> + Send + 'static,
{
    let (socket, listened) = bound(LOOPBACK.parse().unwrap(), ListenFlag::REQUESTS).await?;
    let DatabaseRoles { callers, platform } = TestDatabase::ROLES;
    let ready = Ready {
        socket,
        line: listening(&listened),
        opens: None,
        signing_in: SigningIn::Nobody,
        front: test.as_role(callers).unwrap(),
        engine: test.as_role(platform).unwrap(),
        landing: nowhere(),
        settings,
    };
    run(ready, stops, saying).await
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
        Saying::Listening { address, whom } => {
            assert_eq!(whom, &None, "{saying:?}");
            address.parse().unwrap()
        }
        Saying::Beating | Saying::StandingBy | Saying::Step(_) | Saying::Opens(_) => {
            panic!("the server said another thing than where it listens: {saying:?}")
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
/// - its fix says, first, to see that the database asks for a password, plain or SCRAM, and that its server speaks TLS where the address asks for it, which the driver reports so too, and then, if it does, to report the refusal.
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
    assert!(
        first.ends_with("and that its server speaks TLS where the address asks for it"),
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

/// A server that refused to speak TLS with the program is told as one that was reached, and never as one to try again.
///
/// Scenario: the database at an address fails to open since its server ended the handshake of TLS with an alert, with the TLS library's words for one with no terms in common.
///
/// Expected behavior:
/// - the refusal is `usage`, and says that the server refused to speak TLS with this program;
/// - its fix says to see that the server speaks TLS 1.2 or 1.3, that it serves the address's host, and that it asks for no client's certificate, and then to look at a client's certificate that the address or the environment names, and at a host given in numbers;
/// - its details give the database alone, by its host and its name;
/// - no part of it holds the library's words.
#[test]
fn a_server_that_refused_to_speak_tls_is_told_as_one_that_was_reached() {
    let address = Address::read("postgresql://keeper@db.example/served").unwrap();
    let failure = pg::Failure::Declined {
        words: "received fatal alert: HandshakeFailure".to_owned(),
    };

    let refused = unopened(&failure, &address, "serve");

    let (code, message, fix, details) = parts(&refused);
    assert_eq!(code, Code::Usage);
    assert_eq!(
        message,
        "The database at `db.example/served` was not opened. The server refused to speak TLS with this program, so no connection was made."
    );
    assert_eq!(
        fix,
        "See that the database's server speaks TLS 1.2 or 1.3; that it serves the host that the address names; and that it asks its clients for a password, and for no certificate of theirs. Look too at a client's certificate that the address names by `sslcert`, or the environment by `PGSSLCERT`, which the server may refuse, and at a host that the address gives in numbers, whose name the server may ask for."
    );
    assert_eq!(details, json!({ "database": "db.example/served" }));
}

/// A stop ends within its bound, whatever a client holds open.
///
/// Scenario: both parts run on a test database under settings whose stop waits 300 ms, on a port that the system chooses; once it says where it listens, a client connects there and sends part of a request's head, `GET /he`, and holds the connection open; `/healthz` is asked on another, so that both were accepted; then the server is told to stop.
///
/// Expected behavior:
/// - `/healthz` answers 200;
/// - the program ends within the test's wait, though the client still holds its connection, and is not refused.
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
        (held, health)
    });

    let ended = tokio::time::timeout(
        WAIT,
        both(
            &test,
            QUICK,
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
    let (held, health) = client.join().unwrap();
    drop(held);
    test.remove().await.unwrap();

    assert_eq!(health, Some(200));
    let ended = ended.expect("the stop ends within its bound");
    assert!(ended.is_ok());
}

/// The program's own settings are those that `serve`'s description says, and the limit of a scrape's read is the one that flow's law 70 says, so that a change to one is a change to a test too.
///
/// Scenario: the settings that the composition gives `serve` are read, and the limit that it gives the metrics.
///
/// Expected behavior:
/// - a stop waits 10 s at most, and not zero, which a stop would read as no bound at all;
/// - the read of a scrape takes 5 s at most.
#[test]
fn the_programs_settings_are_its_own_numbers() {
    let stop = Duration::from_secs(10);

    assert_eq!(SETTINGS, Settings { stop });
    assert_eq!(super::metrics::LIMIT, Duration::from_secs(5));
}

/// `serve`'s published sentence names the seconds that the program's stop waits, and what its second wait of as many is for, so that a change to the setting, or to what a stop waits for, cannot leave what `describe` lists false.
///
/// Scenario: the sentence of `serve` that the commands publish is read for each number of seconds that it says a wait takes at most, in the form `waiting <n> s at most`, and for the wait that it says after it is as long again.
///
/// Expected behavior:
/// - it names one wait by its seconds, whole, which is the stop of the program's own settings;
/// - it says one wait that is as long again: for the engine's beat in flight and the give-back of its lease.
#[test]
fn serves_sentence_names_the_seconds_that_its_stop_waits() {
    let said: Vec<Duration> = cli::SERVE
        .says
        .split("waiting ")
        .skip(1)
        .filter_map(|after| after.split_once(" s at most")?.0.parse().ok())
        .map(Duration::from_secs)
        .collect();

    let again: Vec<&str> = cli::SERVE
        .says
        .split("as long again for ")
        .skip(1)
        .filter_map(|after| Some(after.split_once(", ")?.0))
        .collect();

    assert_eq!(said, [SETTINGS.stop]);
    assert_eq!(
        again,
        ["the engine's beat in flight and the give-back of its lease"]
    );
}

/// A failure of the database or of its store reads as the case that it is, whichever command meets it: a database that `serve` cannot reach, or whose connections each wait out the pool, is `away`; a lock or a connection not given in time while `migrate` runs the board's migrations, or `org create` makes an organisation, is `busy`, and a connection lost meanwhile is `away`; none is `usage` or a `bug`.
///
/// Scenario: the database at an address fails to open for `serve` as `Busy`, then as `Lost`; the board's store fails its migrations for `migrate`, and an organisation's making for `org create`, each as `Busy`, then as `Lost`.
///
/// Expected behavior:
/// - each failure to open is `away`;
/// - each `Busy` of the store is `busy`, and each `Lost` is `away`.
#[test]
fn a_failure_of_the_database_reads_as_its_case() {
    let address = Address::read("postgresql://keeper@db.example/served").unwrap();
    let doings = [
        ("The board's migrations", "migrate"),
        ("The organisation's making", "org create"),
    ];

    let opened = [pg::Failure::Busy, pg::Failure::Lost]
        .map(|failure| unopened(&failure, &address, "serve").refusal.code());
    let stored = doings.map(|(doing, command)| {
        [Failure::Busy(Busy::NotGiven), Failure::Lost]
            .map(|failure| unstored(failure, &address, doing, command).refusal.code())
    });

    assert_eq!(opened, [Code::Away, Code::Away]);
    assert_eq!(stored, [[Code::Busy, Code::Away], [Code::Busy, Code::Away]]);
}

/// A policy's number that another writer kept first is `busy`, and is said as what happened: no wait and no lock, which a reader would look for in vain.
///
/// Scenario: the board's store fails an organisation's making for `org create` since another writer kept a policy of its number first.
///
/// Expected behavior:
/// - the refusal is `busy`, and says that nothing was kept, since another writer kept a policy first under the number that this one was to take;
/// - its fix says to run `org create` again, which then reads that policy.
#[test]
fn a_policys_number_that_another_writer_kept_first_is_busy_and_said_so() {
    let address = Address::read("postgresql://keeper@db.example/served").unwrap();
    let taken = Failure::Busy(Busy::NumberTaken);

    let refused = unstored(taken, &address, "The organisation's making", "org create");

    let (code, message, fix, _) = parts(&refused);
    assert_eq!(code, Code::Busy);
    assert_eq!(
        message,
        "The organisation's making on the database at `db.example/served` kept nothing: another writer kept a policy first, under the number that this one was to take."
    );
    assert_eq!(
        fix,
        "Run `org create` again: it then reads the policy that the other writer kept."
    );
}

/// A server told to listen on port 0 says, and answers, the port that the system chose, not the one that it was given.
///
/// Scenario: the front serves a test database on `127.0.0.1:0`, and is told to stop as soon as it serves.
///
/// Expected behavior:
/// - it says once, before it answers, that it listens on `127.0.0.1`, on a port that is not 0;
/// - it answers that it listened on that address.
#[tokio::test]
async fn a_server_on_port_zero_answers_the_port_that_the_system_chose() {
    let (test, folder) = (fresh().await, Folder::new("port"));
    let listen: SocketAddr = LOOPBACK.parse().unwrap();

    let mut said = Vec::new();
    let ended = served(
        front(&test, &folder),
        &opener(),
        QUICK,
        || Ok(nowhere()),
        || Ok(async {}),
        &mut |saying| {
            said.push(heard(saying));
            true
        },
    )
    .await;
    test.remove().await.unwrap();

    let listened: SocketAddr = ended.ok().unwrap().listened.unwrap().parse().unwrap();
    assert_eq!(said, [listened]);
    assert_eq!(listened.ip(), listen.ip());
    assert_ne!(listened.port(), 0);
}

/// The server says where it listens only once it has taken its signals, so that a stop sent on seeing the line is taken.
///
/// Scenario: the front serves a test database on a port that the system chooses, and then both parts do; what takes the signals of each marks that it was called, and stops the program at once; each line that the program says records whether the mark was set.
///
/// Expected behavior:
/// - each says one line, and its signals were taken before it;
/// - each answers.
#[tokio::test]
async fn the_server_says_where_it_listens_once_its_signals_are_taken() {
    let (test, folder) = (fresh().await, Folder::new("signals"));
    let taken = Cell::new(false);
    let stops = || {
        taken.set(true);
        Ok(async {})
    };

    let mut said = Vec::new();
    let mut saying = |_: &Saying| {
        said.push(taken.replace(false));
        true
    };
    let alone = front(&test, &folder);
    let landing = || Ok(nowhere());
    let alone = served(alone, &opener(), QUICK, landing, stops, &mut saying).await;
    let together = both(&test, QUICK, stops, &mut saying).await;
    test.remove().await.unwrap();

    assert_eq!(said, [true, true]);
    assert!(alone.is_ok() && together.is_ok());
}

/// A server whose line that it listens did not go out ends at once, before it serves, since nobody would know where.
///
/// Scenario: the front serves a test database on a port that the system chooses, and then both parts do, under signals that never come; the line that each says does not go out.
///
/// Expected behavior:
/// - each says one line;
/// - each ends within the test's wait, refusing, and nothing is served at the address that it said.
#[tokio::test]
async fn a_server_whose_line_did_not_go_out_ends_before_it_serves() {
    let (test, folder) = (fresh().await, Folder::new("unsaid"));

    let stops = || Ok(std::future::pending::<()>());
    let mut said = Vec::new();
    let mut saying = |line: &Saying| {
        said.push(heard(line));
        false
    };
    let alone = front(&test, &folder);
    let (opener, landing) = (opener(), || Ok(nowhere()));
    let alone = served(alone, &opener, QUICK, landing, stops, &mut saying);
    let alone = tokio::time::timeout(WAIT, alone).await;
    let together = tokio::time::timeout(WAIT, both(&test, QUICK, stops, &mut saying)).await;
    test.remove().await.unwrap();

    assert_eq!(said.len(), 2, "each says one line: {said:?}");
    assert!(alone.expect("the front ends at once").is_err());
    assert!(together.expect("the two end at once").is_err());
    for listen in said {
        assert!(TcpStream::connect(listen).is_err());
    }
}
