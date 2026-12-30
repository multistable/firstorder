// SPDX-License-Identifier: Apache-2.0
//! Why Postgres did not do what it was asked, why a connection refused its server, or why a transaction refused a step or a second key, as a caller tells it apart.

use std::error::Error;
use std::fmt;
use std::io;

use rustls::AlertDescription;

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

/// The codes by which Postgres refuses a new connection, so that none was made, though the program was let in when it opened the database, each with why:
/// - `28000`, invalid authorization specification: the login is refused, as of a role that may not log in;
/// - `28P01`, invalid password: the login is refused, as with a password that has ended;
/// - `3D000`, invalid catalog name: the database is not there.
///
/// Left out, since a statement meets it too: `42501`, insufficient privilege, as of a role that lost its right to connect.
const REFUSED: [&str; 3] = ["28000", "28P01", "3D000"];

/// The code of a row whose unique key is already kept.
const UNIQUE_VIOLATION: &str = "23505";

/// The alerts of TLS by which a server says that it speaks no TLS with this client, which the same client meets again however often it tries (RFC 8446, section 6.2), each with why:
/// - `handshake_failure`: the two have no terms in common;
/// - `protocol_version`: the server speaks none of the client's versions;
/// - `insufficient_security`: the server asks for stronger ciphers than the client's;
/// - `unrecognized_name`: the server serves no host of the name that the address gives;
/// - `certificate_required`: the server asks its clients for a certificate, and was given none, as where neither `PGSSLCERT` nor the address's `sslcert` names one for the driver to present;
/// - `unknown_ca`: no authority that the server knows signed the client's certificate;
/// - `bad_certificate`: the client's certificate is corrupt, or a signature of it does not verify;
/// - `unsupported_certificate`: it is of a type that the server does not take;
/// - `certificate_revoked`: its signer revoked it;
/// - `certificate_expired`: it is out of date, or not in force yet;
/// - `certificate_unknown`: the server does not take it, for a reason that it does not say;
/// - `access_denied`: the server's own access control goes no further, though the client's certificate is sound; some servers send it where they hold no certificate for the host that the address names;
/// - `missing_extension`: the client's hello lacks an extension that the server must have, as the server's name, which the TLS library sends for no host that the address gives in numbers.
///
/// Every other alert is read as a connection that broke.
const DECLINES: [AlertDescription; 13] = [
    AlertDescription::HandshakeFailure,
    AlertDescription::ProtocolVersion,
    AlertDescription::InsufficientSecurity,
    AlertDescription::UnrecognisedName,
    AlertDescription::CertificateRequired,
    AlertDescription::UnknownCA,
    AlertDescription::BadCertificate,
    AlertDescription::UnsupportedCertificate,
    AlertDescription::CertificateRevoked,
    AlertDescription::CertificateExpired,
    AlertDescription::CertificateUnknown,
    AlertDescription::AccessDenied,
    AlertDescription::MissingExtension,
];

/// Why Postgres did not do what it was asked, why a connection refused its server, or why a transaction refused a step out of order or a second key, from a closed set: each case is one thing that a caller does otherwise. A code is told apart only where a port names it, as the board's store's failure does (`crates/contexts/board/ports/src/failure.rs`); every other failure of Postgres's or the driver's is [`Failure::Reported`], with the server's code where it gave one. No text of it holds the database's address, but that the words of a refused certificate may name its host. Its `Display` gives the case and the code, never the words that a failure keeps, so that a log of it writes no value by chance; its derived `Debug` prints them.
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
    /// A connection over TLS refused the server's certificate, as one that names another host, that no believed authority signed or that is out of date: a server was reached, it was not believed, and no connection was made. A connection that breaks once its server was believed, as by a record of TLS that does not decrypt, is [`Failure::Lost`].
    Unbelieved {
        /// What the TLS library said of the certificate, for a person who asks why it was refused: where the certificate names another host, it names the address's and the certificate's. A log takes the case alone, as `Display` gives it.
        words: String,
    },
    /// The server refused to speak TLS with this program, by an alert that a new try meets again: a server was reached, and no connection was made. One that says that it speaks no TLS at all is [`Failure::Reported`], as the driver tells it.
    Declined {
        /// What the TLS library said of the alert, which it names, for a person who asks why.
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
            let words = error.to_string();
            match of_tls(broken) {
                Some(rustls::Error::InvalidCertificate(_)) => Self::Unbelieved { words },
                Some(rustls::Error::AlertReceived(alert)) if DECLINES.contains(alert) => {
                    Self::Declined { words }
                }
                _ => Self::Lost,
            }
        } else {
            Self::Reported {
                code: None,
                words: error.to_string(),
            }
        }
    }
}

/// Returns the TLS library's own failure, where `broken` holds one. Its kind does not say which: the driver hands on each of them as data that is not valid, a refused certificate, the other side's alert and a record that does not decrypt alike.
fn of_tls(broken: &io::Error) -> Option<&rustls::Error> {
    broken.get_ref()?.downcast_ref()
}

impl Failure {
    /// Returns the failure as a caller reads it on a database that it opened before, where a new connection is refused what an earlier one was given: a database that is not there now (`3D000`) was dropped since, and a login that is refused now (`28P01`, `28000`) was let in then, as with a password that has ended and that the next ask of its source replaces. Each is [`Failure::Lost`], and every other failure is itself. A caller that opens a database reads each as it came: an address that names no database, or a login that the server does not take.
    #[must_use]
    pub fn since_opened(self) -> Self {
        match self {
            Self::Reported {
                code: Some(code),
                words: _,
            } if REFUSED.contains(&code.as_str()) => Self::Lost,
            failure @ (Self::Busy
            | Self::Lost
            | Self::Unique { constraint: _ }
            | Self::OutOfOrder
            | Self::BoundAgain
            | Self::Unbelieved { words: _ }
            | Self::Declined { words: _ }
            | Self::Reported { code: _, words: _ }) => failure,
        }
    }

    /// Returns what a log line calls a connection that was refused, where a caller that opened its database before meets this failure: Postgres's code, one of [`REFUSED`], or, where TLS was refused and there is none, the word of the case. It is none for every other failure, a connection that broke among them.
    fn refused(&self) -> Option<&str> {
        match self {
            Self::Reported {
                code: Some(code),
                words: _,
            } if REFUSED.contains(&code.as_str()) => Some(code),
            Self::Unbelieved { words: _ } | Self::Declined { words: _ } => Some(self.uncoded()),
            Self::Busy
            | Self::Lost
            | Self::Unique { constraint: _ }
            | Self::OutOfOrder
            | Self::BoundAgain
            | Self::Reported { code: _, words: _ } => None,
        }
    }

    /// Returns the word for a failure that the server gave no code for: `busy`, no connection was free in time; `lost`, the connection went, or none was made; `unbelieved`, the server's certificate was refused; `declined`, the server refused to speak TLS with this program; and `driver`, any other failure of the driver's own.
    pub(crate) const fn uncoded(&self) -> &'static str {
        match self {
            Self::Busy => "busy",
            Self::Lost => "lost",
            Self::Unbelieved { words: _ } => "unbelieved",
            Self::Declined { words: _ } => "declined",
            Self::Unique { constraint: _ }
            | Self::OutOfOrder
            | Self::BoundAgain
            | Self::Reported { code: _, words: _ } => "driver",
        }
    }
}

/// A failure of Postgres as a store reads it, read once here for every store: each store's own failure has these four cases, and a store that tells a race on a unique key apart reads that key before it reads the rest so.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    /// A lock or a connection was not given in time: [`Failure::Busy`].
    Busy,
    /// The connection went, or none was made, which says nothing of the store's rows: [`Failure::Lost`]; a database that was dropped, or a login that is refused, since the store opened it, as [`Failure::since_opened`] reads each; and a server that the store's connections believed as it was opened and now refuse, [`Failure::Unbelieved`], or that now refuses them, [`Failure::Declined`], as while its certificate is renewed. It holds no code: why a connection was refused is said by the one log line of [`Reading::of`].
    Lost,
    /// The caller took a step of a transaction before the last one that it took: [`Failure::OutOfOrder`], said as the step that it is; or bound a transaction that was bound already: [`Failure::BoundAgain`]. A store's call reads a step out of order with its own sentence before any query, so this is the sentence of one that it did not.
    Misused(&'static str),
    /// Every other failure, with a sentence that gives its case, and its code where Postgres gave one, and never the words that Postgres said: a row of a unique key already kept, said as [`Reading::UNIQUE`] says, or as the store says where its callers can meet one ([`Reading::of`]); every other code that Postgres reports; and a failure with no code, the driver's own, as a value that it cannot read as the type that its query was described with.
    Corrupt(String),
}

impl Reading {
    /// What a row of a unique key already kept means to a store whose callers cannot meet one, since it writes each key under a lock or from ids that it draws itself: the store's rows break its own bounds.
    pub const UNIQUE: &'static str = "The store's rows break a bound of its own shape.";

    /// Reads `failure` as [`Reading::from`] does, but says a row of a unique key already kept with `unique`, the store's own sentence of what it means there, in place of [`Reading::UNIQUE`]: for a store whose callers can meet one while its rows are sound, as one that gives an id again.
    ///
    /// Each connection that was refused is one log line here, at `warn`, where its cause is dropped, since the store's caller is told no more than that it was lost: with Postgres's code, or, where TLS was refused, the word of the case; and with no word of Postgres's, no address and no user's name. One that broke is none.
    #[must_use]
    pub fn of(failure: Failure, unique: &str) -> Self {
        if let Some(code) = failure.refused() {
            tracing::warn!(event = "database.connection", outcome = "failed", code);
        }
        let failure = failure.since_opened();
        let said = failure.to_string();
        match failure {
            Failure::Busy => Self::Busy,
            Failure::Lost | Failure::Unbelieved { words: _ } | Failure::Declined { words: _ } => {
                Self::Lost
            }
            Failure::OutOfOrder => {
                Self::Misused("A step of the unit came before the last one that it took.")
            }
            Failure::BoundAgain => Self::Misused("A unit bound to a key was bound again."),
            Failure::Unique { constraint: _ } => Self::Corrupt(format!("{said} {unique}")),
            Failure::Reported { code: _, words: _ } => Self::Corrupt(said),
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
            Self::Declined { words: _ } => formatter.write_str(
                "The server refused to speak TLS with this program, so no connection was made.",
            ),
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
