// SPDX-License-Identifier: Apache-2.0
//! Why Postgres did not do what it was asked, as a caller tells it apart.

use std::io;
use std::time::Duration;

use firstorder_pg::{Database, Failure, Misfit, Reading, TestDatabase, Unfit, Unmigrated};
use rustls::AlertDescription;
use serde_json::json;
use uuid::Uuid;

use crate::logged::{lines_of, logging};
use crate::{fresh, fresh_with, marks};

/// Runs `statement` in a new transaction of `database`, and returns its failure.
async fn failure_of(database: &Database, statement: &'static str) -> Option<Failure> {
    let mut transaction = database.begin().await.unwrap();
    sqlx::query(statement)
        .execute(transaction.connection())
        .await
        .err()
        .map(|error| Failure::of(&error))
}

/// A row that another transaction holds is busy once the wait for its lock ends.
///
/// Scenario: a table holds one row; one transaction locks it, and a second, whose connection waits 200 ms for a lock, writes it.
///
/// Expected behavior:
/// - the write fails as `Failure::Busy`.
#[tokio::test]
async fn a_row_that_another_transaction_holds_is_busy_once_the_wait_ends() {
    let test = fresh(Duration::from_millis(200), Duration::from_secs(2))
        .await
        .unwrap();
    let database = test.database();
    test.kept("CREATE TABLE marks (n integer); INSERT INTO marks VALUES (1)")
        .await
        .unwrap();

    let mut holding = database.begin().await.unwrap();
    sqlx::query("SELECT n FROM marks FOR UPDATE")
        .execute(holding.connection())
        .await
        .unwrap();
    let failure = failure_of(database, "UPDATE marks SET n = 2").await;
    drop(holding);
    test.remove().await.unwrap();

    assert_eq!(failure, Some(Failure::Busy));
}

/// A transaction that sat idle for longer than its connection allows is lost at its next use.
///
/// Scenario: on connections that let a transaction sit idle for 100 ms, one transaction takes a lock and sits idle; a second waits for that lock, which the server gives once it has ended the first; the first then reads.
///
/// Expected behavior:
/// - the read fails as `Failure::Lost`.
#[tokio::test]
async fn a_transaction_idle_for_too_long_is_lost_at_its_next_use() {
    let test = fresh(Duration::from_secs(2), Duration::from_millis(100))
        .await
        .unwrap();
    let database = test.database();

    let mut idle = database.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock(1)")
        .execute(idle.connection())
        .await
        .unwrap();
    let mut waiting = database.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock(1)")
        .execute(waiting.connection())
        .await
        .unwrap();
    let failure = sqlx::query("SELECT 1")
        .execute(idle.connection())
        .await
        .err()
        .map(|error| Failure::of(&error));
    drop((idle, waiting));
    test.remove().await.unwrap();

    assert_eq!(failure, Some(Failure::Lost));
}

/// A transaction that ran for longer than its role's limit is lost, at the statement that the server ended and at `finish`.
///
/// Scenario: a role that a test names is given a limit of 500 ms on each of its transactions; a transaction of that role sleeps on the server for 2 s, and is then finished.
///
/// Expected behavior:
/// - the server ends the sleep with its code for a transaction that ran too long, `25P04`;
/// - that failure is `Failure::Lost`;
/// - `finish` fails as `Failure::Lost`.
#[tokio::test]
async fn a_transaction_that_ran_past_its_roles_limit_is_lost() {
    let role = "firstorder_test_bound";
    let test = fresh_with(Duration::from_secs(1), Duration::from_secs(10), &[role])
        .await
        .unwrap();
    let limit = Duration::from_millis(500);
    let limited = test.as_role_within(role, limit).await.unwrap().unwrap();

    let mut long = limited.begin().await.unwrap();
    let ended = sqlx::query("SELECT pg_sleep(2)")
        .execute(long.connection())
        .await
        .err();
    let finished = long.finish().await;
    test.remove().await.unwrap();

    let code = ended
        .as_ref()
        .and_then(sqlx::Error::as_database_error)
        .and_then(sqlx::error::DatabaseError::code);
    assert_eq!(code.as_deref(), Some("25P04"));
    assert_eq!(ended.as_ref().map(Failure::of), Some(Failure::Lost));
    assert_eq!(finished, Err(Failure::Lost));
}

/// A transaction whose session the server ended is lost, at its next statement and at `finish`, and keeps nothing.
///
/// Scenario: one transaction writes the row 1 to an empty table; a second ends the first's session and waits until it has ended; the first then reads, and is finished; a new transaction reads the table.
///
/// Expected behavior:
/// - the session is ended within the wait;
/// - the read fails as `Failure::Lost`;
/// - `finish` fails as `Failure::Lost`;
/// - the table holds no row.
#[tokio::test]
async fn a_transaction_whose_session_the_server_ended_is_lost_and_keeps_nothing() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    let database = test.database();
    test.kept("CREATE TABLE marks (n integer)").await.unwrap();

    let mut ended = database.begin().await.unwrap();
    let session: i32 =
        sqlx::query_scalar("INSERT INTO marks VALUES (1) RETURNING pg_backend_pid()")
            .fetch_one(ended.connection())
            .await
            .unwrap();
    let mut ending = database.begin().await.unwrap();
    let gone: bool = sqlx::query_scalar("SELECT pg_terminate_backend($1, 3000)")
        .bind(session)
        .fetch_one(ending.connection())
        .await
        .unwrap();
    drop(ending);
    let read = sqlx::query("SELECT 1")
        .execute(ended.connection())
        .await
        .err()
        .map(|error| Failure::of(&error));
    let finished = ended.finish().await;
    let rows = marks(database).await.unwrap();
    test.remove().await.unwrap();

    assert!(gone);
    assert_eq!(read, Some(Failure::Lost));
    assert_eq!(finished, Err(Failure::Lost));
    assert_eq!(rows, Vec::<i32>::new());
}

/// A database dropped since its handle was opened is reported as no database, `3D000`, at the next transaction begun on it, and read as lost by a caller that opened it.
///
/// Scenario: a test database is opened, and a handle on it kept; the database is then dropped, and a transaction is begun on the kept handle; its failure is read as it came, and since the database was opened.
///
/// Expected behavior:
/// - the transaction is not begun: `Failure::Reported` with the code `3D000`;
/// - read since the database was opened, it is `Failure::Lost`.
#[tokio::test]
async fn a_database_dropped_since_it_was_opened_is_lost() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    let database = test.database().clone();

    test.remove().await.unwrap();
    let begun = database.begin().await.err().unwrap();

    assert!(
        matches!(&begun, Failure::Reported { code: Some(code), words: _ } if code == "3D000"),
        "{begun:?}"
    );
    assert_eq!(begun.since_opened(), Failure::Lost);
}

/// A login that the server refuses since the database was opened is reported with Postgres's code, and read by a store as a connection that is lost: a password that has ended says nothing of the store's rows.
///
/// Scenario: a role of the test's own begins a transaction and holds it, so that each next one takes a new connection; the role then loses its right to log in, and a transaction is begun; it is given the right back and loses its password, and another is begun.
///
/// Expected behavior:
/// - neither is begun: the first fails with Postgres's code for a role that may not log in, `28000`, and the second with that for a password that fails, `28P01`;
/// - a store reads each as lost, and not as corrupt.
#[tokio::test]
async fn a_login_refused_since_the_database_was_opened_is_lost() {
    let login = format!("firstorder_planted_{}_login", Uuid::new_v4().simple());
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[&login])
        .await
        .unwrap();
    let database = test.as_role(&login).unwrap();

    let held = database.begin().await.unwrap();
    let mut refused = Vec::new();
    for change in ["NOLOGIN", "LOGIN PASSWORD NULL"] {
        test.administered(format!("ALTER ROLE {login} {change}"))
            .await
            .unwrap();
        refused.push(database.begin().await.err().unwrap());
    }
    drop(held);
    test.administered(format!("DROP ROLE {login}"))
        .await
        .unwrap();
    test.remove().await.unwrap();

    let codes: Vec<String> = refused.iter().map(TestDatabase::code).collect();
    let read: Vec<Reading> = refused.into_iter().map(Reading::from).collect();
    assert_eq!(codes, ["28000", "28P01"]);
    assert_eq!(read, [Reading::Lost, Reading::Lost]);
}

/// A connection that was refused since the database was opened is one log line, of its code or its case alone, where a store reads it as lost and drops why.
///
/// Scenario: a store reads five failures whose words name the user, the host or the database: a login refused as `28000` and as `28P01`, a database that is not there, a server whose certificate was refused, and one that declined to speak TLS; then a connection that broke, one that was not given in time, and a right to connect that the role lost, `42501`.
///
/// Expected behavior:
/// - each of the first five is lost, and is one line, in order: a warning that holds the event, the outcome and the code or the case, and nothing else, so no word of Postgres's or of the TLS library's, no host and no user's name;
/// - the other three are lost, busy and corrupt, and none of them is a line.
#[test]
fn a_refused_connection_is_one_line_of_its_code_or_its_case_alone() {
    let reported = |code: &str, words: &str| Failure::Reported {
        code: Some(code.to_owned()),
        words: words.to_owned(),
    };
    let refused = [
        reported("28000", "role \"keeper\" is not permitted to log in"),
        reported(
            "28P01",
            "password authentication failed for user \"keeper\"",
        ),
        reported("3D000", "database \"served\" does not exist"),
        Failure::Unbelieved {
            words: "certificate not valid for name \"db.example\"".to_owned(),
        },
        Failure::Declined {
            words: "received fatal alert: UnknownCA".to_owned(),
        },
    ];
    let others = [
        Failure::Lost,
        Failure::Busy,
        reported("42501", "permission denied for database \"served\""),
    ];
    let logged = logging();

    let read = refused.map(Reading::from);
    let read_others = others.map(Reading::from);
    let lines = lines_of(&logged, "");

    let line = |code: &str| {
        json!({
            "level": "WARN",
            "target": "firstorder_pg::failure",
            "event": "database.connection",
            "outcome": "failed",
            "code": code,
        })
    };
    assert_eq!(
        lines,
        ["28000", "28P01", "3D000", "unbelieved", "declined"].map(line)
    );
    assert!(read.iter().all(|read| *read == Reading::Lost), "{read:?}");
    assert_eq!(
        read_others,
        [
            Reading::Lost,
            Reading::Busy,
            Reading::Corrupt("Postgres failed with `42501`.".to_owned()),
        ]
    );
}

/// A row whose unique key is kept already fails as unique, under the constraint's name.
///
/// Scenario: a table whose one column is unique holds the row 1, and a transaction writes the row 1 again.
///
/// Expected behavior:
/// - the write fails as `Failure::Unique`, under `marks_n_key`, the name that Postgres gives the unique key of the column `n` of the table `marks`.
#[tokio::test]
async fn a_row_whose_unique_key_is_kept_fails_as_unique() {
    let test = fresh(Duration::from_secs(1), Duration::from_secs(1))
        .await
        .unwrap();
    let database = test.database();
    test.kept("CREATE TABLE marks (n integer UNIQUE); INSERT INTO marks VALUES (1)")
        .await
        .unwrap();

    let failure = failure_of(database, "INSERT INTO marks VALUES (1)").await;
    test.remove().await.unwrap();

    assert_eq!(
        failure,
        Some(Failure::Unique {
            constraint: Some("marks_n_key".to_owned())
        })
    );
}

/// Any other failure of the server is reported with its code and its words.
///
/// Scenario: a transaction reads a table that does not exist.
///
/// Expected behavior:
/// - the read fails as `Failure::Reported`, with Postgres's code for a table that does not exist, `42P01`, and its words, `relation "missing" does not exist`.
#[tokio::test]
async fn any_other_failure_is_reported_with_its_code_and_words() {
    let test = fresh(Duration::from_secs(1), Duration::from_secs(1))
        .await
        .unwrap();

    let failure = failure_of(test.database(), "SELECT n FROM missing").await;
    test.remove().await.unwrap();

    assert_eq!(
        failure,
        Some(Failure::Reported {
            code: Some("42P01".to_owned()),
            words: "relation \"missing\" does not exist".to_owned(),
        })
    );
}

/// No connection free in time is busy, and a connection that failed is lost.
///
/// Scenario: the driver's failure of a pool that gave no connection in time, and its failure of a connection that the other end reset, are read.
///
/// Expected behavior:
/// - the first is `Failure::Busy`;
/// - the second is `Failure::Lost`.
#[test]
fn no_connection_in_time_is_busy_and_a_failed_connection_is_lost() {
    let reset = sqlx::Error::Io(io::Error::from(io::ErrorKind::ConnectionReset));

    let read = [Failure::of(&sqlx::Error::PoolTimedOut), Failure::of(&reset)];

    assert_eq!(read, [Failure::Busy, Failure::Lost]);
}

/// Each alert of TLS by which a server says that it speaks no TLS with this program is a server that declined, and an alert of a connection that broke is a connection that was lost.
///
/// Scenario: the driver's failure of a connection that its server ended with an alert is read, for each alert that says that the two have no terms in common, that the server does not take the client's certificate, or lack of one, or that the client's hello lacks what the server must have; and for three that a connection may meet once and not again: a record that did not check, a cryptographic step of the handshake that failed, as a signature that did not verify, and a failure of the server's own.
///
/// Expected behavior:
/// - each of the first is `Failure::Declined`, whose words name the alert;
/// - each of the others is `Failure::Lost`.
#[test]
fn an_alert_that_a_new_try_meets_again_is_a_server_that_declined() {
    let ended = |alert| {
        let ended = io::Error::other(rustls::Error::AlertReceived(alert));
        Failure::of(&sqlx::Error::Io(ended))
    };
    let declined = [
        (AlertDescription::HandshakeFailure, "HandshakeFailure"),
        (AlertDescription::ProtocolVersion, "ProtocolVersion"),
        (
            AlertDescription::InsufficientSecurity,
            "InsufficientSecurity",
        ),
        (AlertDescription::UnrecognisedName, "UnrecognisedName"),
        (AlertDescription::CertificateRequired, "CertificateRequired"),
        (AlertDescription::UnknownCA, "UnknownCA"),
        (AlertDescription::BadCertificate, "BadCertificate"),
        (
            AlertDescription::UnsupportedCertificate,
            "UnsupportedCertificate",
        ),
        (AlertDescription::CertificateRevoked, "CertificateRevoked"),
        (AlertDescription::CertificateExpired, "CertificateExpired"),
        (AlertDescription::CertificateUnknown, "CertificateUnknown"),
        (AlertDescription::AccessDenied, "AccessDenied"),
        (AlertDescription::MissingExtension, "MissingExtension"),
    ];
    let broken = [
        AlertDescription::BadRecordMac,
        AlertDescription::DecryptError,
        AlertDescription::InternalError,
    ];

    for (alert, name) in declined {
        let words = format!("error communicating with database: received fatal alert: {name}");
        assert_eq!(ended(alert), Failure::Declined { words });
    }
    for alert in broken {
        assert_eq!(ended(alert), Failure::Lost, "{alert:?}");
    }
}

/// A reported failure's text gives its code, and never its words, which may quote a value.
///
/// Scenario: a failure that Postgres reported with its code for an input that does not parse, `22P02`, and words that quote the value that a statement was given, and one that the driver reported with no code, are written as text.
///
/// Expected behavior:
/// - the first is the sentence of a failure with its code, `22P02`, and holds no word of the value;
/// - the second is the sentence of a failure with no code.
#[test]
fn a_reported_failures_text_gives_its_code_and_never_its_words() {
    let quoting = Failure::Reported {
        code: Some("22P02".to_owned()),
        words: "invalid input syntax for type integer: \"a-kept-value\"".to_owned(),
    };
    let codeless = Failure::Reported {
        code: None,
        words: "no rows returned by a query that expected to return at least one row".to_owned(),
    };

    let texts = [quoting.to_string(), codeless.to_string()];

    assert_eq!(
        texts,
        [
            "Postgres failed with `22P02`.",
            "The driver failed, and Postgres gave no code."
        ]
    );
}

/// A store reads each failure as one of its four cases, with a sentence that never holds what Postgres said, and a history that does not fit as corrupt, naming its migration and its history.
///
/// Scenario: each case of a failure, a database that is not there, and a history whose migration 2 failed partway, are read as a store reads them.
///
/// Expected behavior:
/// - busy and lost are themselves; and a database that is not there, a server whose certificate was refused and a server that declined to speak TLS are lost, since none says anything of the store's rows;
/// - a step out of order, and a transaction bound again, are misused, each with its own sentence;
/// - a unique key and a reported code are corrupt, with the case and the code, and no word that Postgres said;
/// - the history is corrupt, naming the migration 2 of `tests_migrations`, which failed partway.
#[test]
fn a_store_reads_each_failure_as_one_of_its_four_cases() {
    let reported = |code: &str| Failure::Reported {
        code: Some(code.to_owned()),
        words: "a value that a statement was given".to_owned(),
    };
    let read = [
        Failure::Busy,
        Failure::Lost,
        reported("3D000"),
        Failure::Unbelieved {
            words: "certificate not valid for name \"db.example\"".to_owned(),
        },
        Failure::Declined {
            words: "received fatal alert: HandshakeFailure".to_owned(),
        },
        Failure::OutOfOrder,
        Failure::BoundAgain,
        Failure::Unique {
            constraint: Some("tokens_pkey".to_owned()),
        },
        reported("42P01"),
    ]
    .map(Reading::from);
    let unfit = Reading::from(Unmigrated::Unfit(Unfit {
        history: "tests_migrations",
        version: 2,
        misfit: Misfit::Partway,
    }));

    assert_eq!(
        read,
        [
            Reading::Busy,
            Reading::Lost,
            Reading::Lost,
            Reading::Lost,
            Reading::Lost,
            Reading::Misused("A step of the unit came before the last one that it took."),
            Reading::Misused("A unit bound to a key was bound again."),
            Reading::Corrupt(
                "A row of the unique key `tokens_pkey` is already kept. The store's rows break a bound of its own shape."
                    .to_owned()
            ),
            Reading::Corrupt("Postgres failed with `42P01`.".to_owned()),
        ]
    );
    assert_eq!(
        unfit,
        Reading::Corrupt(
            "A history of migrations does not fit them: migration 2 of the history `tests_migrations` failed partway."
                .to_owned()
        )
    );
}

/// A store whose callers can meet a unique key says what one means there in its own sentence, and every other failure reads as the common reading reads it.
///
/// Scenario: a unique key, one with no name, a database that is not there and a reported code are read with a store's own sentence for a unique key.
///
/// Expected behavior:
/// - each unique key is corrupt, with its case and the store's sentence in place of the common one;
/// - the database that is not there is lost, and the code corrupt, as the common reading reads them.
#[test]
fn a_store_says_its_own_sentence_for_a_unique_key() {
    let own = "Another row holds that id.";
    let read = [
        Failure::Unique {
            constraint: Some("actors_pkey".to_owned()),
        },
        Failure::Unique { constraint: None },
        Failure::Reported {
            code: Some("3D000".to_owned()),
            words: "a database that is not there".to_owned(),
        },
        Failure::Reported {
            code: Some("42P01".to_owned()),
            words: "a table that is not there".to_owned(),
        },
    ]
    .map(|failure| Reading::of(failure, own));

    assert_eq!(
        read,
        [
            Reading::Corrupt(
                "A row of the unique key `actors_pkey` is already kept. Another row holds that id."
                    .to_owned()
            ),
            Reading::Corrupt(
                "A row of a unique key is already kept. Another row holds that id.".to_owned()
            ),
            Reading::Lost,
            Reading::Corrupt("Postgres failed with `42P01`.".to_owned()),
        ]
    );
}
