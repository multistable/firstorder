// SPDX-License-Identifier: Apache-2.0
//! A database whose password is asked again on a timer: what each connection sends to a stand-in server that asks for it in clear, over TLS, and what ends the asking.
//!
//! No test waits out the five minutes between two asks: each pauses the runtime's clock until the next ask, and the clock then jumps to it. The clock runs as the machine's does while a connection is opened, so that no wait of the pool's passes meanwhile.

use std::collections::VecDeque;
use std::future;
use std::sync::Mutex;
use std::time::Duration;

use firstorder_pg::{
    Address, Database, Failure, Met, NoPassword, Password, PasswordSource, TestAuthority,
    TestServer, Unopened,
};
use serde_json::{Value, json};
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};
use tokio::time::{self, Instant};
use tracing::Level;
use tracing_subscriber::fmt::format::FmtSpan;

use super::{HOST, address, authority, checked, proof};
use crate::captured::Captured;

/// Why a source of these tests gives no password.
const NONE: NoPassword = NoPassword {
    code: "no_credentials",
};

/// A source of a test's own, which tells the test of each ask.
struct Told {
    /// Its answers, one for each ask, in order. Once they run out, it never answers.
    answers: Mutex<VecDeque<Result<&'static str, NoPassword>>>,
    /// What it tells the test by.
    tell: UnboundedSender<()>,
}

impl PasswordSource for Told {
    async fn password(&self) -> Result<Password, NoPassword> {
        // A test that waits for no more asks has dropped its end.
        let _ = self.tell.send(());
        let answer = self.answers.lock().unwrap().pop_front();
        match answer {
            Some(answer) => answer.map(|text| Password::new(text.to_owned())),
            None => future::pending().await,
        }
    }
}

/// Returns a source that gives `answers`, and where the test hears of each ask, until the source is gone.
fn source<const N: usize>(
    answers: [Result<&'static str, NoPassword>; N],
) -> (Told, UnboundedReceiver<()>) {
    let (tell, asked) = mpsc::unbounded_channel();
    let answers = Mutex::new(VecDeque::from(answers));
    (Told { answers, tell }, asked)
}

/// Waits until a source is asked, on a clock that jumps there, and returns how long that took by it; or none where the source is gone. The task that asked has then done what it does with an answer, since the test's runtime has one thread, and that task gives it back only when it waits.
async fn next(asked: &mut UnboundedReceiver<()>) -> Option<Duration> {
    time::pause();
    let before = Instant::now();
    let told = asked.recv().await;
    let waited = before.elapsed();
    time::resume();
    told.map(|()| waited)
}

/// Returns a stand-in server that asks for a password in clear, whose certificate the authority in the file signed, and that file, which stands as long as the value.
async fn asking() -> (TestServer, TestAuthority) {
    let authority = authority();
    let file = TestAuthority::write(&authority.pem()).unwrap();
    let server = TestServer::asking(&proof(HOST, &authority)).await.unwrap();
    (server, file)
}

/// Returns how a connection went whose client sent `password` and was let in.
fn logged_in(password: &str) -> Met {
    Met::LoggedIn(password.to_owned())
}

/// Begins to keep what this test's thread logs, the driver's lines among it, at every level, each span as it opens and as it closes, without the times.
fn logging() -> Captured {
    Captured::by(|kept| {
        tracing_subscriber::fmt()
            .json()
            .flatten_event(true)
            .without_time()
            .with_max_level(Level::TRACE)
            .with_span_events(FmtSpan::NEW | FmtSpan::CLOSE)
            .with_writer(kept)
            .finish()
    })
}

/// Returns the lines that `logged` holds of the asking itself, in order.
fn told_of_asks(logged: &Captured) -> Vec<Value> {
    logged
        .lines()
        .iter()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|line| line["target"] == "firstorder_pg::database::password")
        .collect()
}

/// A connection sends the password of the last ask before it was opened, and one that is open from before goes on.
///
/// Scenario: a database is opened, by an address that holds a password of its own, with a source that gives `first`, and then `second`; a transaction is begun and held; once the source is asked again, another is begun, which takes a new connection; both are finished.
///
/// Expected behavior:
/// - the source is asked again five minutes after the opening, by the clock;
/// - the first connection sent `first`, and the second `second`; none sent the address's own;
/// - both transactions are finished.
#[tokio::test]
async fn a_connection_sends_the_last_password_that_was_asked_and_one_open_from_before_goes_on() {
    let (mut server, file) = asking().await;
    let holding = address(&server, &format!("{}&password=xxxx", checked(&file)));
    let (source, mut asked) = source([Ok("first"), Ok("second")]);

    let database = Database::open_asking(&holding, source).await.unwrap();
    let opening = asked.recv().await;
    let before = database.begin().await.unwrap();
    let waited = next(&mut asked).await.unwrap();
    let after = database.begin().await.unwrap();
    let met = [server.met().await, server.met().await];
    let finished = [before.finish().await, after.finish().await];

    assert_eq!(opening, Some(()));
    let five_minutes = Duration::from_secs(290)..Duration::from_secs(301);
    assert!(five_minutes.contains(&waited), "{waited:?}");
    assert_eq!(met, [Some(logged_in("first")), Some(logged_in("second"))]);
    assert_eq!(finished, [Ok(()), Ok(())]);
}

/// An ask that gives no password leaves the last one in use, says so in one line, and ends nothing: the next that gives one is used.
///
/// Scenario: a database is opened with a source that gives `first`, then none, then `third`, and never answers again; after each ask a transaction is begun and held, each of which takes a new connection; the source is then asked once more, and that ask runs out.
///
/// Expected behavior:
/// - the connection opened after the ask that gave none sent `first` again, and the one opened after the next ask sent `third`;
/// - one line was logged by then, a warning that holds the event, the outcome and the source's code, and nothing else;
/// - the ask that ran out is a second such line, of the code `late`, and the source is asked again after it.
#[tokio::test]
async fn an_ask_that_gives_no_password_keeps_the_last_one_and_is_one_line() {
    let line = |code: &str| {
        json!({
            "level": "WARN",
            "target": "firstorder_pg::database::password",
            "event": "database.password",
            "outcome": "failed",
            "code": code,
        })
    };
    let logged = logging();
    let (mut server, file) = asking().await;
    let (source, mut asked) = source([Ok("first"), Err(NONE), Ok("third")]);

    let database = Database::open_asking(&address(&server, &checked(&file)), source)
        .await
        .unwrap();
    asked.recv().await.unwrap();
    let mut held = vec![database.begin().await.unwrap()];
    for _ in 0..2 {
        next(&mut asked).await.unwrap();
        held.push(database.begin().await.unwrap());
    }
    let met = [server.met().await, server.met().await, server.met().await];
    let failed_once = told_of_asks(&logged);
    next(&mut asked).await.unwrap();
    let after_late = next(&mut asked).await;
    let failed_twice = told_of_asks(&logged);

    assert_eq!(
        met,
        [
            Some(logged_in("first")),
            Some(logged_in("first")),
            Some(logged_in("third")),
        ]
    );
    assert_eq!(failed_once, [line("no_credentials")]);
    assert_eq!(failed_twice, [line("no_credentials"), line("late")]);
    assert!(after_late.is_some());
}

/// A source that gives no first password fails the opening, which says which it was, and its server is asked nothing.
///
/// Scenario: a database is opened with a source that gives none, then with one that never answers, on a clock that jumps, and then with one that gives `first`.
///
/// Expected behavior:
/// - the first is not opened: `Unopened::NoPassword` with the source's code, whose sentence says that the source gave none, and the code;
/// - the second is not opened either, with the code `late`;
/// - the first connection that the server met is the third's.
#[tokio::test]
async fn a_source_that_gives_no_first_password_fails_the_opening() {
    let (mut server, file) = asking().await;
    let address = address(&server, &checked(&file));
    let (refusing, _asked) = source([Err(NONE)]);
    let (silent, _asked) = source([]);
    let (giving, _asked) = source([Ok("first")]);

    let refused = Database::open_asking(&address, refusing).await.err();
    time::pause();
    let late = Database::open_asking(&address, silent).await.err();
    time::resume();
    let opened = Database::open_asking(&address, giving).await;

    assert_eq!(refused, Some(Unopened::NoPassword(NONE)));
    assert_eq!(
        refused.map(|refused| refused.to_string()).as_deref(),
        Some("The source of the database's password gave none: `no_credentials`.")
    );
    assert_eq!(
        late,
        Some(Unopened::NoPassword(NoPassword { code: "late" }))
    );
    assert!(opened.is_ok());
    assert_eq!(server.met().await, Some(logged_in("first")));
}

/// A database with such a source is not opened at an address that asks for no server that is checked, and neither its source nor its server is asked anything.
///
/// Scenario: a database is opened with a source at addresses of a stand-in server that name no `sslmode`, and `disable`, `allow` and `prefer`, and at one of a socket's folder; then at one that asks for `verify-full`.
///
/// Expected behavior:
/// - each of the first five is `Unopened::Unchecked`, whose sentence names what is missing, `verify-full` and `sslrootcert`;
/// - no source of theirs was asked;
/// - the first connection that the server met is the last address's.
#[tokio::test]
async fn an_address_that_checks_no_server_is_refused_before_anything_is_asked() {
    let (mut server, file) = asking().await;
    let mut unchecked = ["", "&sslmode=disable", "&sslmode=allow", "&sslmode=prefer"]
        .map(|asked| address(&server, asked))
        .to_vec();
    let socket = "postgres:///served?host=/firstorder-no-such-folder&user=keeper";
    unchecked.push(Address::read(socket).unwrap());

    for address in &unchecked {
        let (source, mut asked) = source([Ok("first")]);

        let refused = Database::open_asking(address, source).await.err();

        assert_eq!(refused, Some(Unopened::Unchecked), "{address}");
        assert_eq!(asked.recv().await, None, "{address}");
    }
    let (source, _asked) = source([Ok("last")]);
    let opened = Database::open_asking(&address(&server, &checked(&file)), source).await;
    assert!(opened.is_ok());
    assert_eq!(server.met().await, Some(logged_in("last")));
    assert_eq!(
        Unopened::Unchecked.to_string(),
        "The database's address does not ask for a server that is checked, by an `sslmode` of `verify-full` and an `sslrootcert`, and a password that is asked again is sent to no other."
    );
}

/// A database that did not open with the password that its source gave is refused as one that is opened with none is, and its source is asked no more.
///
/// Scenario: a database is opened, with a source that gives `first`, at a stand-in server that ends each handshake of TLS with an alert.
///
/// Expected behavior:
/// - it is not opened: `Unopened::Failed` with the failure `Failure::Declined`, and its sentence is that failure's;
/// - the source was asked once.
#[tokio::test]
async fn a_database_that_does_not_open_with_its_password_says_the_failure() {
    let file = TestAuthority::write(&authority().pem()).unwrap();
    let server = TestServer::declining().await.unwrap();
    let (source, mut asked) = source([Ok("first")]);

    let failed = Database::open_asking(&address(&server, &checked(&file)), source)
        .await
        .err()
        .unwrap();

    assert_eq!(
        failed,
        Unopened::Failed(Failure::Declined {
            words: "error communicating with database: received fatal alert: HandshakeFailure"
                .to_owned(),
        })
    );
    assert_eq!(
        failed.to_string(),
        "The server refused to speak TLS with this program, so no connection was made."
    );
    assert_eq!([asked.recv().await, asked.recv().await], [Some(()), None]);
}

/// A source is asked for as long as a handle on its database stands, and no more once the last is dropped.
///
/// Scenario: a database is opened with a source; a clone of it, and a handle of a fixed time, are made; the first two are dropped, and the source is asked again; then the last is dropped.
///
/// Expected behavior:
/// - the source is asked while the last handle stands;
/// - once it is dropped, the source is gone, and was asked no more.
#[tokio::test]
async fn a_database_whose_last_handle_is_dropped_asks_its_source_no_more() {
    let (server, file) = asking().await;
    let (source, mut asked) = source([Ok("first"), Ok("second"), Ok("third")]);
    let database = Database::open_asking(&address(&server, &checked(&file)), source)
        .await
        .unwrap();
    asked.recv().await.unwrap();
    let clone = database.clone();
    let fixed = clone.fixed(0);

    drop((database, clone));
    let standing = next(&mut asked).await;
    drop(fixed);
    let gone = next(&mut asked).await;

    assert!(standing.is_some());
    assert_eq!(gone, None);
}

/// No password is written: by a log line of any level, the driver's among them, by a span, or by the `Debug` of the value that holds it.
///
/// Scenario: at every level, spans too, a database is opened with a source that gives `kept-first`, then none, then `kept-third`; a transaction is begun and finished on a new connection after each ask; a password is written by its `Debug`.
///
/// Expected behavior:
/// - no line holds `kept-`, though the lines hold the ask that gave none and the spans of the transactions;
/// - the password's `Debug` is `Password(..)`.
#[tokio::test]
async fn no_line_no_span_and_no_debug_holds_a_password() {
    let logged = logging();
    let (server, file) = asking().await;
    let (source, mut asked) = source([Ok("kept-first"), Err(NONE), Ok("kept-third")]);

    let database = Database::open_asking(&address(&server, &checked(&file)), source)
        .await
        .unwrap();
    asked.recv().await.unwrap();
    let mut held = Vec::new();
    for _ in 0..2 {
        held.push(database.begin().await.unwrap());
        next(&mut asked).await.unwrap();
    }
    held.push(database.begin().await.unwrap());
    for transaction in held {
        transaction.finish().await.unwrap();
    }
    let lines = logged.lines();
    let debug = format!("{:?}", Password::new("kept-fourth".to_owned()));

    for line in &lines {
        assert!(!line.contains("kept-"), "{line}");
    }
    for told in ["database.password", "\"outcome\":\"kept\""] {
        assert!(lines.iter().any(|line| line.contains(told)), "{told}");
    }
    assert_eq!(debug, "Password(..)");
}
