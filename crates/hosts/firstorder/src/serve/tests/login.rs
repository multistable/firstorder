// SPDX-License-Identifier: Apache-2.0
//! A front that logs in to its database by a token, for a workload whose identity the test gives, on a database of the tests' Postgres whose server takes the newest token alone: what no run of the built program can show, since it finds its identity where it runs.
//!
//! The tests' Postgres speaks no TLS, and a token is sent to a server that is checked alone, so a server of the test's own stands before it, which speaks TLS and hands on what each side says.

use std::io;
use std::net::Ipv4Addr;
use std::sync::Arc;
use std::time::Duration;

use cli::{Part, Serving};
use pg::{Address, DatabaseRoles, TestAuthority, TestDatabase};
use rustls::ServerConfig;
use rustls::pki_types::PrivatePkcs8KeyDer;
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _, copy_bidirectional};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;
use tokio::task::{JoinSet, spawn_blocking};
use tokio::time;
use tokio_rustls::TlsAcceptor;
use tracing::instrument::WithSubscriber as _;
use tracing::subscriber::NoSubscriber;
use tracing_subscriber::filter::{LevelFilter, Targets};
use wire::{Code, Open};

use super::super::served;
use super::{Folder, LOOPBACK, QUICK, WAIT, asked, heard, nowhere, parts};
use crate::captured::Captured;
use crate::database::tests::{by_token, certified, handing, made_up, signing, token};
use crate::handed::address;
use crate::logging::subscriber;
use crate::tables::migrated;

/// The server before the tests' Postgres, on a port of the loopback address, which ends with the value.
struct Before {
    /// Its port.
    port: u16,
    /// The authority that signed its certificate.
    file: TestAuthority,
    /// What takes its connections.
    _task: JoinSet<()>,
}

impl Before {
    /// Starts the server before the one that holds `test`.
    async fn of(test: &TestDatabase) -> Self {
        let behind = Address::read(&address(test)).unwrap().login().unwrap();
        let (file, certificate, key) = certified();
        #[expect(
            deprecated,
            reason = "the library calls its `ring` provider deprecated for having no post-quantum key exchange; `ring` is the build's one crypto library"
        )]
        let provider = rustls::crypto::ring::default_provider();
        let key = PrivatePkcs8KeyDer::from(key.serialize_der()).into();
        let settings = ServerConfig::builder_with_provider(Arc::new(provider))
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![certificate.der().clone()], key)
            .unwrap();
        let tls = TlsAcceptor::from(Arc::new(settings));
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let mut task = JoinSet::new();
        task.spawn(async move {
            let mut connections = JoinSet::new();
            while let Ok((client, _)) = listener.accept().await {
                let behind = (behind.host.clone(), behind.port);
                connections.spawn(handed_on(client, tls.clone(), behind));
            }
        });
        Self {
            port,
            file,
            _task: task,
        }
    }
}

/// Answers `client`, which asks for TLS first, that it is spoken, and then hands on what it says to the server at `behind`, and what that answers, until one of them ends.
async fn handed_on(
    mut client: TcpStream,
    tls: TlsAcceptor,
    behind: (String, u16),
) -> io::Result<()> {
    let mut asks_for_tls = [0; 8];
    client.read_exact(&mut asks_for_tls).await?;
    client.write_all(b"S").await?;
    let mut client = tls.accept(client).await?;
    let mut server = TcpStream::connect(behind).await?;
    copy_bidirectional(&mut client, &mut server).await?;
    Ok(())
}

/// What a front that logs in by a token did, over eleven minutes of a clock that jumped, in which its workload is asked for credentials three times.
struct Seen {
    /// What `/readyz` answered once the server took the third token alone, and no connection was left from before.
    ready: Option<u16>,
    /// Why an opening by the first token was refused then: its code and its details.
    first: (Open<Code>, Value),
    /// Each line that was logged from its start to its end, of every target and at every level, spans too.
    logged: Vec<String>,
    /// All else that was printed: each line that it said, and its answer.
    printed: String,
    /// What no line may hold of the three tokens, as [`secrets`] says.
    secrets: Vec<String>,
}

/// Makes a test database of the program's tables, whose front's role is `role`, which no other test makes.
async fn made(role: &str) -> TestDatabase {
    let DatabaseRoles { callers, platform } = TestDatabase::ROLES;
    let roles = [role, callers, platform];
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &roles).await;
    let test = test.unwrap();
    let roles = DatabaseRoles {
        callers: role,
        platform,
    };
    let shown = Address::read("postgresql://keeper@db.example/served").unwrap();
    let brought = migrated(test.database(), roles, &shown, "migrate").await;
    brought.ok().unwrap();
    test
}

/// Returns what no line may hold of `tokens`, each signed with the credentials that [`made_up`] makes of its place: the token, its signature, and the secret and the session token that signed it.
fn secrets(tokens: &[String]) -> Vec<String> {
    let of_one = |(token, nth): (&String, usize)| {
        let (_, signature) = token.split_once("X-Amz-Signature=").unwrap();
        let [secret, session] = ["secret", "session"].map(|part| format!("made-up-{part}-{nth}"));
        [token.clone(), signature.to_owned(), secret, session]
    };
    tokens.iter().zip(1..).flat_map(of_one).collect()
}

/// Runs a front, by a token, on a database of its own, as a role of its own whose password is the first token; lets the eleven minutes pass; makes the third token the role's password and ends each connection of the role's; asks the front whether it is ready; and then opens the database once more by the first token.
async fn seen() -> Seen {
    let role = format!("firstorder_planted_{:016x}", getrandom::u64().unwrap());
    let test = made(&role).await;
    let before = Before::of(&test).await;
    let tokens = [1, 2, 3].map(|nth| token(&role, before.port, nth));
    // The test's own statement holds the token, and what its driver logs of it is no line of the front's.
    let takes = |token: &str| {
        test.administered(format!("ALTER ROLE {role} PASSWORD '{token}'"))
            .with_subscriber(NoSubscriber::default())
    };
    takes(&tokens[0]).await.unwrap();
    let (identity, _) = handing([1, 2, 3].map(|nth| Ok(made_up(nth))));
    let given = by_token(&role, before.port, test.name(), &before.file);
    let folder = Folder::new("login");
    let [signing_key, _] = folder.key("front");
    let serving = Serving {
        database: given.clone(),
        part: Part::Front {
            listen: LOOPBACK.parse().unwrap(),
            metrics: None,
            signing_key,
            checking_key: None,
            delivery_secret: None,
            issuer: None,
            pool_issuers: Vec::new(),
        },
    };

    let all = Targets::new().with_default(LevelFilter::TRACE);
    let captured = Captured::by(|kept| subscriber(all, kept));
    let (tell, told) = oneshot::channel();
    let (stop, stopped) = oneshot::channel::<()>();
    let front = async {
        let (opener, mut tell) = (signing(identity), Some(tell));
        let stops = || {
            Ok(async {
                let _ = stopped.await;
            })
        };
        let forge = |_: Option<&_>| Ok((nowhere(), None));
        served(serving, &opener, QUICK, forge, stops, &mut |saying| {
            tell.take().unwrap().send(saying.clone()).is_ok()
        })
        .await
    };
    let caller = async {
        let said = time::timeout(WAIT, told).await.unwrap();
        let said = said.expect("the front listens");
        time::pause();
        time::sleep(Duration::from_mins(11)).await;
        time::resume();
        takes(&tokens[2]).await.unwrap();
        let ended = format!(
            "SELECT pg_terminate_backend(pid, 5000) FROM pg_stat_activity WHERE usename = '{role}'"
        );
        test.administered(ended).await.unwrap();
        let listen = heard(&said);
        let ready = spawn_blocking(move || asked(listen, "/readyz")).await;
        stop.send(()).unwrap();
        (said, ready.unwrap())
    };
    let (ended, (said, ready)) = tokio::join!(front, caller);
    let logged = captured.lines();

    let (identity, _) = handing([Ok(made_up(1))]);
    let refused = signing(identity).open(&given, "serve").await.err().unwrap();
    let (code, _, _, details) = parts(&refused);
    test.administered(format!("DROP OWNED BY {role}; DROP ROLE {role}"))
        .await
        .unwrap();
    test.remove().await.unwrap();

    Seen {
        ready,
        first: (code, details["postgres_code"].clone()),
        logged,
        printed: json!([said, ended.ok().unwrap()]).to_string(),
        secrets: secrets(&tokens),
    }
}

/// A front that logs in by a token opens connections for as long as it serves, each by the newest token: one that ended lets nobody in, and the front does not notice.
///
/// Scenario: a front serves by a token, as a role whose password is the first token; eleven minutes pass, on a clock that jumps, in which it signs two tokens more; the third token is made the role's password, so that the server takes that one alone, and every connection of the role's is ended; `/readyz` is asked, which takes a new connection; the front is told to stop; and the database is opened once more by the first token.
///
/// Expected behavior:
/// - `/readyz` answers 200;
/// - the opening by the first token is refused `usage`, with Postgres's code for a password that fails, `28P01`: so the front's new connection was not opened by it.
#[tokio::test]
async fn a_front_opens_its_connections_by_the_newest_token() {
    let seen = seen().await;

    assert_eq!(seen.ready, Some(200));
    assert_eq!(seen.first, (Code::Usage.into(), json!("28P01")));
}

/// Nothing that a front prints holds a token that it logs in by, or what signed it: no log line of any crate at any level, no span, no line that it says, and not its answer.
///
/// Scenario: the front of the test before is run, from its start to its end, under a logger that writes every target at every level.
///
/// Expected behavior:
/// - the lines hold one of the database's driver;
/// - no line, nothing that it said and no part of its answer holds a token, a token's signature, or the secret or the session token of credentials that it was given.
#[tokio::test]
async fn nothing_that_a_front_prints_holds_a_token() {
    let seen = seen().await;

    let of_the_driver = |line: &String| line.contains(r#""target":"sqlx"#);
    assert!(seen.logged.iter().any(of_the_driver), "{:?}", seen.logged);
    for secret in &seen.secrets {
        for line in &seen.logged {
            assert!(!line.contains(secret), "{line}");
        }
        assert!(!seen.printed.contains(secret), "{}", seen.printed);
    }
}
