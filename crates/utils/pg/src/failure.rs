// SPDX-License-Identifier: Apache-2.0
//! Why Postgres did not do what it was asked, why a connection refused its server, or why a transaction refused a step or a second key, as a caller tells it apart.

use std::error::Error;
use std::fmt;
use std::io;

/// The code of a lock that was not given within the connection's wait.
const LOCK_NOT_AVAILABLE: &str = "55P03";

/// The codes by which Postgres says that a connection is gone, or that none was made, from its own table of codes (appendix A of its documentation), each with why:
/// - `08000`, connection exception: the connection failed;
/// - `08003`, connection does not exist: there is none to use;
/// - `08006`, connection failure: the connection failed while in use;
/// - `08001`, unable to establish a connection: none was made; one that an extension raises for its own connection to another server, as `dblink` does, is read as the session's own, though the session stands;
/// - `08004`, the server rejected the connection: none was made;
/// - `08007`, transaction resolution unknown: the connection went during a commit;
/// - `25P03`, idle in transaction session timeout: the server ended the session, since its transaction sat idle for longer than the connection allows;
/// - `25P04`, transaction timeout: the server ended the session, since its transaction ran for longer than the connection allows;
/// - `57P01`, admin shutdown: the server ended the session, as an administrator or its own shutdown asked;
/// - `57P02`, crash shutdown: the server ended the session, since another of its processes crashed;
/// - `57P03`, cannot connect now: the server is starting or stopping, and made no connection; through `begin` the pool tries it again until its wait ends as `Busy`, so it reads as `Lost` only on a connection made off the pool, as a test database's own is;
/// - `57P04`, database dropped: the session's database was dropped;
/// - `57P05`, idle session timeout: the server ended a session that sat idle.
///
/// Left out, since the connection may still stand after either: `08P01`, a message out of the protocol's order, and `57014`, a statement that was cancelled.
const GONE: [&str; 13] = [
    "08000", "08003", "08006", "08001", "08004", "08007", "25P03", "25P04", "57P01", "57P02",
    "57P03", "57P04", "57P05",
];

/// The code by which Postgres says that the database named is not there (`3D000`, invalid catalog name): no connection to it was made.
const NO_DATABASE: &str = "3D000";

/// The code of a row whose unique key is already kept.
const UNIQUE_VIOLATION: &str = "23505";

/// Why Postgres did not do what it was asked, why a connection refused its server, or why a transaction refused a step out of order or a second key, from a closed set: each case is one thing that a caller does otherwise. A code is told apart only where a port names it, as the board's store's failure does (`crates/contexts/board/ports/src/failure.rs`); every other failure of Postgres's or the driver's is [`Failure::Reported`], with the server's code where it gave one. No text of it holds the database's address, but that the words of a refused certificate name its host. Its `Display` gives the case and the code, never the words that a failure keeps, so that a log of it writes no value by chance; its derived `Debug` prints them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// A lock was not given within the connection's wait (`55P03`), or no connection was free in time. The transaction is over and keeps nothing, unless the statement ran inside a savepoint of the caller's own that the caller then rolled back to; a try is a new transaction, which may succeed.
    Busy,
    /// The connection went, or none was made: it failed, or the server ended it, as one of the codes by which Postgres says so tells (`57P01`, where the server shuts down or an administrator ends the session; `25P03`, where its transaction sat idle for longer than the connection allows; `25P04`, where its transaction ran for longer than that). Before a transaction's [`finish`](crate::Transaction::finish), nothing of it was kept; during it, whether it was kept is unknown.
    Lost,
    /// A row whose unique key is already kept (`23505`), under the constraint that the server named. The transaction is over and keeps nothing, unless the statement ran inside a savepoint of the caller's own that the caller then rolled back to: a caller that reads it as already kept goes on in a new transaction.
    Unique {
        /// The constraint, where the server named one.
        constraint: Option<String>,
    },
    /// A step that a caller took in a [`Transaction`](crate::Transaction) came before the last one taken: a lower rank, or the same rank and a lower key (of a step). Postgres was asked nothing, and the transaction is as it was: the caller broke its own order.
    OutOfOrder,
    /// A [`Transaction`](crate::Transaction) bound to a key already, by its first statement or by an earlier [`bind_to`](crate::Transaction::bind_to), was asked to be bound again. Postgres was asked nothing, and the transaction, which the ask took, was dropped and keeps nothing: the caller broke the bound of a transaction to one key.
    BoundAgain,
    /// A connection over TLS refused the server's certificate, as one that names another host, that no believed authority signed or that is out of date: a server was reached, it was not believed, and no connection was made. A connection that breaks in any other way, as by a record of TLS that does not decrypt, is [`Failure::Lost`].
    Unbelieved {
        /// What the TLS library said of the certificate, for a person who asks why it was refused: it names the address's host, and may name those of the certificate. A log takes the case alone, as `Display` gives it.
        words: String,
    },
    /// Any other failure, with the code that the server reported, where it reported one. With a code, Postgres failed the statement, and the transaction is over as for the cases above; with none, the failure is the driver's own, such as no row where one was asked, and the transaction stands.
    Reported {
        /// The server's code for it, where the server reported it.
        code: Option<String>,
        /// What the server or the driver said of it, for a person who asks why it failed. It may quote a value that a statement was given, so a log takes the case and the code alone, as `Display` gives them, and a caller decides on them alone.
        words: String,
    },
}

impl Failure {
    /// Returns the case of the driver's `error`, the other type of the driver that this crate hands on.
    #[must_use]
    pub fn of(error: &sqlx::Error) -> Self {
        if let sqlx::Error::Database(database) = error {
            let code = database.code();
            return match code.as_deref() {
                Some(LOCK_NOT_AVAILABLE) => Self::Busy,
                Some(code) if GONE.contains(&code) => Self::Lost,
                Some(UNIQUE_VIOLATION) => Self::Unique {
                    constraint: database.constraint().map(str::to_owned),
                },
                code => Self::Reported {
                    code: code.map(str::to_owned),
                    words: database.message().to_owned(),
                },
            };
        }
        if matches!(error, sqlx::Error::PoolTimedOut) {
            Self::Busy
        } else if let sqlx::Error::Io(broken) = error {
            if refuses_a_certificate(broken) {
                Self::Unbelieved {
                    words: error.to_string(),
                }
            } else {
                Self::Lost
            }
        } else {
            Self::Reported {
                code: None,
                words: error.to_string(),
            }
        }
    }
}

/// Returns whether `broken` is a connection's refusal of its server's certificate, read by the type of the failure that it holds. Its kind does not say: the driver hands on each failure of the TLS library as data that is not valid, a record that does not decrypt and the other side's alert among them, and those are a connection that broke.
fn refuses_a_certificate(broken: &io::Error) -> bool {
    let failure = broken
        .get_ref()
        .and_then(|failure| failure.downcast_ref::<rustls::Error>());
    matches!(failure, Some(rustls::Error::InvalidCertificate(_)))
}

impl Failure {
    /// Returns the failure as a caller reads it on a database that it opened before: one that is not there now (`3D000`) was there when it was opened, so it was dropped since, and is [`Failure::Lost`]; every other failure is itself. A caller that opens a database reads `3D000` as it came, an address that names no database.
    #[must_use]
    pub fn since_opened(self) -> Self {
        match self {
            Self::Reported {
                code: Some(code),
                words: _,
            } if code == NO_DATABASE => Self::Lost,
            failure @ (Self::Busy
            | Self::Lost
            | Self::Unique { constraint: _ }
            | Self::OutOfOrder
            | Self::BoundAgain
            | Self::Unbelieved { words: _ }
            | Self::Reported { code: _, words: _ }) => failure,
        }
    }
}

/// A failure of Postgres as a store reads it, read once here for every store: each store's own failure has these four cases, and a store that tells a race on a unique key apart reads that key before it reads the rest so.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    /// A lock or a connection was not given in time: [`Failure::Busy`].
    Busy,
    /// The connection went, or the database was dropped since the store opened it: [`Failure::Lost`], and a database that is not there, as [`Failure::since_opened`] reads it.
    Lost,
    /// The caller took a step of a transaction before the last one that it took: [`Failure::OutOfOrder`], said as the step that it is; or bound a transaction that was bound already: [`Failure::BoundAgain`]. A store's call reads a step out of order with its own sentence before any query, so this is the sentence of one that it did not.
    Misused(&'static str),
    /// Every other failure, with a sentence that gives its case, and its code where Postgres gave one, and never the words that Postgres said: a row of a unique key already kept, said as [`Reading::UNIQUE`] says, or as the store says where its callers can meet one ([`Reading::of`]); a server whose certificate was refused; every other code that Postgres reports; and a failure with no code, the driver's own, as a value that it cannot read as the type that its query was described with.
    Corrupt(String),
}

impl Reading {
    /// What a row of a unique key already kept means to a store whose callers cannot meet one, since it writes each key under a lock or from ids that it draws itself: the store's rows break its own bounds.
    pub const UNIQUE: &'static str = "The store's rows break a bound of its own shape.";

    /// Reads `failure` as [`Reading::from`] does, but says a row of a unique key already kept with `unique`, the store's own sentence of what it means there, in place of [`Reading::UNIQUE`]: for a store whose callers can meet one while its rows are sound, as one that gives an id again.
    #[must_use]
    pub fn of(failure: Failure, unique: &str) -> Self {
        let failure = failure.since_opened();
        let said = failure.to_string();
        match failure {
            Failure::Busy => Self::Busy,
            Failure::Lost => Self::Lost,
            Failure::OutOfOrder => {
                Self::Misused("A step of the unit came before the last one that it took.")
            }
            Failure::BoundAgain => Self::Misused("A unit bound to a key was bound again."),
            Failure::Unique { constraint: _ } => Self::Corrupt(format!("{said} {unique}")),
            Failure::Unbelieved { words: _ } | Failure::Reported { code: _, words: _ } => {
                Self::Corrupt(said)
            }
        }
    }
}

impl From<Failure> for Reading {
    fn from(failure: Failure) -> Self {
        Self::of(failure, Self::UNIQUE)
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Busy => formatter.write_str("Postgres gave no lock, or no connection, in time."),
            Self::Lost => formatter.write_str("The connection to Postgres went."),
            Self::OutOfOrder => {
                formatter.write_str("A step of a transaction came before the last one taken.")
            }
            Self::BoundAgain => {
                formatter.write_str("A transaction bound to a key was bound again.")
            }
            Self::Unique {
                constraint: Some(constraint),
            } => write!(
                formatter,
                "A row of the unique key `{constraint}` is already kept."
            ),
            Self::Unique { constraint: None } => {
                formatter.write_str("A row of a unique key is already kept.")
            }
            Self::Unbelieved { words: _ } => formatter
                .write_str("The server's certificate was refused, so no connection was made."),
            Self::Reported {
                code: Some(code),
                words: _,
            } => write!(formatter, "Postgres failed with `{code}`."),
            Self::Reported {
                code: None,
                words: _,
            } => formatter.write_str("The driver failed, and Postgres gave no code."),
        }
    }
}

impl Error for Failure {}
