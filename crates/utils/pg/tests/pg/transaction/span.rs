// SPDX-License-Identifier: Apache-2.0
//! Each transaction, the call outward to the database, is one span, opened before it waits for its connection, named and with its fields named as OpenTelemetry's semantic conventions name those of a client of Postgres, with the key that it is bound to as `org` and how it ended as `outcome`: read as the lines that a logger like the program's writes.

use std::io::{self, Write};
use std::num::NonZeroU32;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use firstorder_pg::{
    Bound, Failure, Key, TestAuthority, TestDatabase, TestServer, Timeouts, Transaction,
};
use serde_json::{Value, json};
use tracing::Level;
use tracing::subscriber::{DefaultGuard, set_default};
use tracing_subscriber::fmt::format::FmtSpan;

use crate::tls::{HOST, address, authority, checked, opened, proof};
use crate::{fresh, fresh_with};

/// The opening of the crate's own targets: its spans, and no line of the driver's.
const OURS: &str = "firstorder_pg";

/// A wait for a lock, and a time that a transaction may sit idle, each of which no test here waits out: longer than a test may run.
const WAIT: Duration = Duration::from_secs(10);

/// What a logger wrote.
#[derive(Clone, Default)]
struct Kept(Arc<Mutex<Vec<u8>>>);

impl Write for Kept {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The spans of this test's thread, kept from when it was made, at every level.
struct Spans {
    /// What was written.
    kept: Kept,
    /// While it stands, the thread's spans are kept.
    _guard: DefaultGuard,
}

impl Spans {
    /// Begins to keep the spans of this thread, each a line when it opens and another when it closes, without its times.
    fn begin() -> Self {
        let kept = Kept::default();
        let writer = kept.clone();
        let logger = tracing_subscriber::fmt()
            .json()
            .flatten_event(true)
            .without_time()
            .with_max_level(Level::TRACE)
            .with_span_events(FmtSpan::NEW | FmtSpan::CLOSE)
            .with_span_list(false)
            .with_writer(move || writer.clone())
            .finish();
        Self {
            kept,
            _guard: set_default(logger),
        }
    }

    /// Returns each line that was written so far of the targets that begin with `target`, in order.
    fn lines_of(&self, target: &str) -> Vec<Value> {
        let written = String::from_utf8(self.kept.0.lock().unwrap().clone()).unwrap();
        written
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
            .filter(|line| line["target"].as_str().unwrap().starts_with(target))
            .collect()
    }

    /// Returns each line of the crate's own that was written so far, in order.
    fn lines(&self) -> Vec<Value> {
        self.lines_of(OURS)
    }

    /// Returns each statement that the driver told so far, in order, by its first words, and the name of the span that it stood under, none where it stood under none.
    fn statements(&self) -> Vec<(Value, Value)> {
        self.lines_of("sqlx::query")
            .into_iter()
            .map(|line| (line["summary"].clone(), line["span"]["name"].clone()))
            .collect()
    }

    /// Returns the line of each span of the crate's own that closed, in order, without its target.
    fn closed(&self) -> Vec<Value> {
        self.lines()
            .into_iter()
            .filter(|line| line["message"] == "close")
            .map(|mut line| {
                line.as_object_mut().unwrap().remove("target").unwrap();
                line
            })
            .collect()
    }

    /// Returns the spans that closed of the test database `database`, as [`Spans::closed`] does, without the name and the port of the tests' server, which are the machine's own: the test of a stand-in server holds them.
    fn closed_on(&self, database: &str) -> Vec<Value> {
        self.closed()
            .into_iter()
            .filter(|line| line["span"]["db.namespace"] == database)
            .map(|mut line| {
                let span = line["span"].as_object_mut().unwrap();
                span.remove("server.address");
                span.remove("server.port");
                line
            })
            .collect()
    }
}

/// Returns the line of a span that closed, of a transaction on the database `database`, that ended as `outcome`, with the fields `more` beside: the whole of it, so that nothing else, as the text of a statement, is in it.
fn ended(database: &str, outcome: &str, more: &[(&str, &str)]) -> Value {
    let mut span = json!({
        "name": "postgresql",
        "db.system.name": "postgresql",
        "db.namespace": database,
        "outcome": outcome,
    });
    for (name, value) in more {
        span[*name] = json!(value);
    }
    json!({"level": "DEBUG", "message": "close", "span": span})
}

/// Returns the fields of a failure that the server gave the code `code`, and `more`.
fn coded<'a>(code: &'a str, more: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    [("error.type", code), ("db.response.status_code", code)]
        .into_iter()
        .chain(more.iter().copied())
        .collect()
}

/// Runs `statement` in `transaction`, as a store runs its own, and returns whether it ran.
async fn runs(transaction: &mut Transaction, statement: &'static str) -> bool {
    sqlx::raw_sql(statement)
        .execute(transaction.connection())
        .await
        .is_ok()
}

/// Returns `test`'s database bound to `key`.
fn bound(test: &TestDatabase, key: &str) -> Bound {
    Bound::new(test.database().clone(), Key::read(key).unwrap())
}

/// Each transaction is one span, at `debug`, that says its database, the key that it is bound to, and whether it was kept or dropped, and nothing of a statement.
///
/// Scenario: a test database is bound to `acme` and to `beta`, and a transaction of each is begun; `beta`'s runs a statement of marked words, and one that fails, and is dropped; `acme`'s is finished; then a transaction bound to none is dropped; one bound to none is bound to `acme` after its beginning and finished; and one of `acme`'s is asked to be bound to `beta`, which is refused.
///
/// Expected behavior:
/// - five spans close, in the order in which the transactions ended, each at `debug`, named `postgresql`, with the system, the name of the database, `org`, the outcome and no other field, so no text of a statement and no code of the one that failed;
/// - `beta`'s is `dropped` and `acme`'s is `kept`, each under its own key;
/// - the one bound to none is `dropped`, with no `org`; the one bound later is `kept`, under `acme`; the one refused is `dropped`, under `acme` still.
#[tokio::test]
async fn a_transactions_span_says_its_database_its_key_and_whether_it_was_kept() {
    let test = fresh(WAIT, WAIT).await.unwrap();
    let (acme, beta) = (bound(&test, "acme"), bound(&test, "beta"));
    let spans = Spans::begin();

    let first = acme.begin().await.unwrap();
    let mut second = beta.begin().await.unwrap();
    let statements = [
        runs(&mut second, "SELECT 'Tapirwords'").await,
        runs(&mut second, "SELECT 1 / 0").await,
    ];
    drop(second);
    first.finish().await.unwrap();
    drop(test.database().begin().await.unwrap());
    let later = test.database().begin().await.unwrap();
    let later = later.bind_to(Key::read("acme").unwrap()).await.unwrap();
    later.finish().await.unwrap();
    let again = acme.begin().await.unwrap().bind_to(beta.key().clone());
    let again = again.await.err();
    let name = test.name().to_owned();
    let closed = spans.closed_on(&name);
    test.remove().await.unwrap();

    assert_eq!(statements, [true, false]);
    assert_eq!(again, Some(Failure::BoundAgain));
    assert_eq!(
        closed,
        [
            ended(&name, "dropped", &[("org", "beta")]),
            ended(&name, "kept", &[("org", "acme")]),
            ended(&name, "dropped", &[]),
            ended(&name, "kept", &[("org", "acme")]),
            ended(&name, "dropped", &[("org", "acme")]),
        ]
    );
}

/// A transaction's span opens before the transaction waits for a connection, so that the wait is in it.
///
/// Scenario: a test database is connected again through one connection, which a transaction holds; another is begun, and the first is finished only once the second waits.
///
/// Expected behavior:
/// - the second's span opens before the first's closes: two spans open, and then two close, the first's `kept` and, once it is dropped, the second's `dropped`.
#[tokio::test]
async fn a_transactions_span_opens_before_the_wait_for_a_connection() {
    let test = fresh(WAIT, WAIT).await.unwrap();
    let timeouts = Timeouts {
        lock: WAIT,
        idle: WAIT,
    };
    let alone = test.connected(NonZeroU32::MIN, timeouts).await.unwrap();
    let spans = Spans::begin();

    let holding = alone.begin().await.unwrap();
    let (waited, finished) = TestDatabase::both(alone.begin(), holding.finish()).await;
    finished.unwrap();
    drop(waited.unwrap());
    let steps: Vec<(Value, Value)> = spans
        .lines()
        .into_iter()
        .map(|line| (line["message"].clone(), line["span"]["outcome"].clone()))
        .collect();
    drop(alone);
    test.remove().await.unwrap();

    assert_eq!(
        steps,
        [
            (json!("new"), Value::Null),
            (json!("new"), Value::Null),
            (json!("close"), json!("kept")),
            (json!("close"), json!("dropped")),
        ]
    );
}

/// The binding and the finishing of a transaction stand under its span, and a statement of a store's own under none.
///
/// Scenario: a transaction of a test database bound to `acme` runs a store's statement, and is finished; the driver tells each statement that it ran.
///
/// Expected behavior:
/// - four are told: the one that sets the key, under the span; the store's, under none; and the one that goes ahead of the commit, and the commit, each under the span.
#[tokio::test]
async fn the_binding_and_the_finishing_stand_under_the_span_and_a_stores_statement_under_none() {
    let test = fresh(WAIT, WAIT).await.unwrap();
    let acme = bound(&test, "acme");
    let spans = Spans::begin();

    let mut transaction = acme.begin().await.unwrap();
    let ran = runs(&mut transaction, "SELECT 2").await;
    transaction.finish().await.unwrap();
    let statements = spans.statements();
    test.remove().await.unwrap();

    let under = json!("postgresql");
    assert!(ran);
    assert_eq!(
        statements,
        [
            (json!("SET LOCAL firstorder.key = …"), under.clone()),
            (json!("SELECT 2"), Value::Null),
            (json!("SELECT 1"), under.clone()),
            (json!("COMMIT"), under),
        ]
    );
}

/// A transaction that could not be begun is a span that failed, with the server's code where it gave one, and under the key that it would have been bound to.
///
/// Scenario: a test database bound to `acme` is dropped, and a transaction is begun on it.
///
/// Expected behavior:
/// - the transaction is not begun;
/// - one span closes: `failed`, under `acme`, with `3D000`, Postgres's code for a database that is not there, as its failure's type and as its response's status.
#[tokio::test]
async fn a_transaction_that_could_not_be_begun_is_a_span_that_failed_under_its_key() {
    let test = fresh(WAIT, WAIT).await.unwrap();
    let acme = bound(&test, "acme");
    let name = test.name().to_owned();
    test.remove().await.unwrap();
    let spans = Spans::begin();

    let begun = acme.begin().await.is_ok();

    assert!(!begun);
    assert_eq!(
        spans.closed_on(&name),
        [ended(&name, "failed", &coded("3D000", &[("org", "acme")]))]
    );
}

/// A span names the server by its host and its port, never by its user, and a connection that breaks with no code of the server's is told as lost.
///
/// Scenario: a stand-in server lets in the user `keeper` of an address that names the host `db.example`, the server's port and the database `served`, and answers what is said to it with a record of TLS that does not decrypt; a database is opened there, and a transaction begun on it.
///
/// Expected behavior:
/// - the opening of the database, its first connection, opens no span;
/// - the transaction is not begun: `Failure::Lost`;
/// - its span is `failed`, with `lost` as its failure's type and no code, names the host, the port as a number and the database, and holds no name of the user.
#[tokio::test]
async fn a_span_names_its_server_and_a_connection_that_broke_is_lost() {
    let authority = authority();
    let file = TestAuthority::write(&authority.pem()).unwrap();
    let server = TestServer::spoiling(&proof(HOST, &authority))
        .await
        .unwrap();
    let spans = Spans::begin();

    let database = opened(&address(&server, &checked(&file))).await.unwrap();
    let opening = spans.lines();
    let failure = database.begin().await.err();

    let mut lost = ended(
        "served",
        "failed",
        &[("server.address", "db.example"), ("error.type", "lost")],
    );
    lost["span"]["server.port"] = json!(server.port());
    assert_eq!(opening, Vec::<Value>::new());
    assert_eq!(failure, Some(Failure::Lost));
    assert_eq!(spans.closed(), [lost]);
}

/// A transaction that could not be bound or finished is a span that failed, with the server's code where it gave one.
///
/// Scenario: in a table whose one column is a unique key checked at commit, which holds the row 1, a transaction bound to `acme` writes the row 1 again and is finished; another divides by zero and is finished; one bound to none divides by zero and is bound to `acme`; and one of a role that is given 500 ms for each transaction sleeps past it, and is finished.
///
/// Expected behavior:
/// - the write runs, and the other statements fail;
/// - each of the four is not bound, or not finished;
/// - four spans close, each `failed`: with `23505`, a unique key that is kept already, under `acme`; with `25P02`, a transaction that met a failure, under `acme`; with `25P02` and no `org`, since it was bound to none; and with `lost` and no code, since the server had told its code, `25P04`, to the statement that it ended, and `finish` met a connection that was gone.
#[tokio::test]
async fn a_transaction_that_could_not_be_bound_or_finished_is_a_span_that_failed() {
    let role = "firstorder_test_bound";
    let test = fresh_with(WAIT, WAIT, &[role]).await.unwrap();
    test.kept("CREATE TABLE marks (n integer UNIQUE DEFERRABLE INITIALLY DEFERRED); INSERT INTO marks VALUES (1)")
        .await
        .unwrap();
    let limit = Duration::from_millis(500);
    let limited = test.as_role_within(role, limit).await.unwrap().unwrap();
    let acme = bound(&test, "acme");
    let spans = Spans::begin();

    let mut deferred = acme.begin().await.unwrap();
    let mut ran = vec![runs(&mut deferred, "INSERT INTO marks VALUES (1)").await];
    let mut failed = vec![deferred.finish().await.is_err()];
    let mut divided = acme.begin().await.unwrap();
    ran.push(runs(&mut divided, "SELECT 1 / 0").await);
    failed.push(divided.finish().await.is_err());
    let mut none = test.database().begin().await.unwrap();
    ran.push(runs(&mut none, "SELECT 1 / 0").await);
    failed.push(none.bind_to(acme.key().clone()).await.is_err());
    let mut long = limited.begin().await.unwrap();
    ran.push(runs(&mut long, "SELECT pg_sleep(2)").await);
    failed.push(long.finish().await.is_err());
    let name = test.name().to_owned();
    let closed = spans.closed_on(&name);
    test.remove().await.unwrap();

    assert_eq!(ran, [true, false, false, false]);
    assert_eq!(failed, [true; 4]);
    assert_eq!(
        closed,
        [
            ended(&name, "failed", &coded("23505", &[("org", "acme")])),
            ended(&name, "failed", &coded("25P02", &[("org", "acme")])),
            ended(&name, "failed", &coded("25P02", &[])),
            ended(&name, "failed", &[("error.type", "lost")]),
        ]
    );
}

/// A transaction whose commit was asked and never answered is a span whose outcome is unknown, never one that says that nothing was kept.
///
/// Scenario: a table's rows are each checked at commit by a trigger: a row 1 ends the session that commits it, and a row 2 waits for a lock that another transaction holds. A transaction bound to `acme` writes the row 1 and is finished; another writes the row 2 and is finished, and its caller stops waiting once the commit waits for the lock.
///
/// Expected behavior:
/// - each statement runs, since the rows are checked at commit;
/// - the first's `finish` fails as `Failure::Lost`, and the second's never answers;
/// - two spans of `acme`'s close, each `unknown`: the first with `57P01`, Postgres's code for a session that was ended by an ask, and the second with no failure.
#[tokio::test]
async fn a_transaction_whose_commit_was_not_answered_is_a_span_of_an_unknown_outcome() {
    let test = fresh(WAIT, WAIT).await.unwrap();
    test.kept(
        "CREATE TABLE marks (n integer);
        CREATE FUNCTION checked() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN
            IF NEW.n = 1 THEN PERFORM pg_terminate_backend(pg_backend_pid());
            ELSE PERFORM pg_advisory_xact_lock(7); END IF;
            RETURN NULL;
        END $$;
        CREATE CONSTRAINT TRIGGER checked AFTER INSERT ON marks
            DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION checked()",
    )
    .await
    .unwrap();
    let acme = bound(&test, "acme");
    let mut holding = test.database().begin().await.unwrap();
    let mut ran = vec![runs(&mut holding, "SELECT pg_advisory_xact_lock(7)").await];
    let spans = Spans::begin();

    let mut first = acme.begin().await.unwrap();
    ran.push(runs(&mut first, "INSERT INTO marks VALUES (1)").await);
    let finished = first.finish().await;
    let mut second = acme.begin().await.unwrap();
    ran.push(runs(&mut second, "INSERT INTO marks VALUES (2)").await);
    let answered = tokio::select! {
        answer = second.finish() => Some(answer),
        () = test.waiting() => None,
    };
    let name = test.name().to_owned();
    let closed: Vec<Value> = spans
        .closed_on(&name)
        .into_iter()
        .filter(|line| line["span"]["org"] == "acme")
        .collect();
    drop(holding);
    test.remove().await.unwrap();

    assert_eq!(ran, [true; 3]);
    assert_eq!(finished, Err(Failure::Lost));
    assert_eq!(answered, None);
    assert_eq!(
        closed,
        [
            ended(&name, "unknown", &coded("57P01", &[("org", "acme")])),
            ended(&name, "unknown", &[("org", "acme")]),
        ]
    );
}
