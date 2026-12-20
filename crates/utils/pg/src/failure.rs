// SPDX-License-Identifier: Apache-2.0
//! Why Postgres did not do what it was asked, as a caller tells it apart.

use std::error::Error;
use std::fmt;

/// The code of a lock that was not given within the connection's wait.
const LOCK_NOT_AVAILABLE: &str = "55P03";

/// The code of a session that the server ended, since its transaction sat idle for longer than the connection allows.
const IDLE_IN_TRANSACTION: &str = "25P03";

/// The code of a row whose unique key is already kept.
const UNIQUE_VIOLATION: &str = "23505";

/// Why Postgres did not do what it was asked, from a closed set: each case is one thing that a caller does otherwise. A code is told apart only where a caller reads it; every other failure is [`Failure::Reported`], with the server's code where it gave one. Its words never hold the database's address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// A lock was not given within the connection's wait (`55P03`), or no connection was free in time. The transaction is over and keeps nothing; a try is a new transaction, which may succeed.
    Busy,
    /// The connection went: it failed, or the server ended it since its transaction sat idle for longer than the connection allows (`25P03`). Before a transaction's [`finish`](crate::Transaction::finish), nothing of it was kept; during it, whether it was kept is unknown.
    Lost,
    /// A row whose unique key is already kept (`23505`), under the constraint that the server named. The transaction is over and keeps nothing: a caller that reads it as already kept goes on in a new transaction.
    Unique {
        /// The constraint, where the server named one.
        constraint: Option<String>,
    },
    /// Any other failure, with the code that the server reported, where it reported one.
    Reported {
        /// The server's code for it, where the server reported it.
        code: Option<String>,
        /// What the server or the driver said of it, for a person who reads why it failed: a caller decides on the case and the code alone.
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
                Some(IDLE_IN_TRANSACTION) => Self::Lost,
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
        } else if matches!(error, sqlx::Error::Io(_)) {
            Self::Lost
        } else {
            Self::Reported {
                code: None,
                words: error.to_string(),
            }
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Busy => formatter.write_str("Postgres gave no lock, or no connection, in time."),
            Self::Lost => formatter.write_str("The connection to Postgres went."),
            Self::Unique {
                constraint: Some(constraint),
            } => write!(
                formatter,
                "A row of the unique key `{constraint}` is already kept."
            ),
            Self::Unique { constraint: None } => {
                formatter.write_str("A row of a unique key is already kept.")
            }
            Self::Reported {
                code: Some(code),
                words,
            } => write!(formatter, "Postgres failed with `{code}`: {words}."),
            Self::Reported { code: None, words } => write!(formatter, "Postgres failed: {words}."),
        }
    }
}

impl Error for Failure {}
