// SPDX-License-Identifier: Apache-2.0
//! The span of a transaction, the crate's one call outward: opened before the transaction waits for its connection, and closed when it is finished or dropped.
//!
//! It holds what the program itself knows of the transaction, and nothing that a statement says: no statement, no value and no word of Postgres's. The beginning, the binding and the finishing run in it. Every other statement on the transaction's connection, a store's own or one of this crate's, as a migration's, has no span and tells it nothing: where one fails and the transaction is then let go, it is dropped.

use sqlx::error::DatabaseError;
use sqlx::postgres::PgConnectOptions;
use tracing::Span;

use crate::{Failure, Key};

/// The name of the span, and the system that it says was called: Postgres, as OpenTelemetry's semantic conventions name it. They would have a span named for its operation or its database, and `tracing` takes no name but a constant, so it is named by their last choice, the system.
const SYSTEM: &str = "postgresql";

/// The port that Postgres listens on where nothing says another, which the conventions leave out.
const PORT: u16 = 5432;

/// How a transaction ended, as its span says it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Outcome {
    /// It was finished, and all that it wrote is kept.
    Kept,
    /// It was dropped before it was finished, so nothing of it is kept: its caller had no more to do in it, or a statement of its caller's failed, which the caller tells.
    Dropped,
    /// It could not be begun, bound or finished, and nothing of it is kept.
    Failed,
    /// Its commit was asked and never answered, so that nobody knows whether it was kept.
    Unknown,
}

impl Outcome {
    /// Returns its word, the value of the span's field `outcome`.
    const fn word(self) -> &'static str {
        match self {
            Self::Kept => "kept",
            Self::Dropped => "dropped",
            Self::Failed => "failed",
            Self::Unknown => "unknown",
        }
    }
}

/// The span of one transaction, which its [`Transaction`](crate::Transaction) holds. It is told how the transaction goes, and writes the outcome once, when it is dropped.
pub(crate) struct TransactionSpan {
    /// The span.
    span: Span,
    /// How the transaction ended, or how it ends where nothing more is told of it.
    outcome: Outcome,
}

impl TransactionSpan {
    /// Opens the span of a transaction on the database that `options` name, bound to `key` where its caller binds it from its first statement.
    ///
    /// It is named, and its fields are named, as OpenTelemetry's semantic conventions name those of a client of Postgres. The user's name is no field, and neither is the socket's folder that stands for a server on the same machine, since either may name a person. The key (of a database) is the field `org`, under which the program's logger names an organisation: it is all that this crate knows of whose work a transaction is. It is opened at `debug`, since a call outward is detail that an operator asks for.
    pub(crate) fn open(options: &PgConnectOptions, key: Option<&Key>) -> Self {
        let (address, port) = server(options);
        let span = tracing::debug_span!(
            SYSTEM,
            "db.system.name" = SYSTEM,
            "db.namespace" = options.get_database(),
            "server.address" = address,
            "server.port" = port,
            org = key.map(Key::as_str),
            outcome = tracing::field::Empty,
            "error.type" = tracing::field::Empty,
            "db.response.status_code" = tracing::field::Empty,
        );
        Self {
            span,
            outcome: Outcome::Dropped,
        }
    }

    /// Returns the span, for the beginning, the binding and the finishing of the transaction to run in.
    pub(crate) fn span(&self) -> Span {
        self.span.clone()
    }

    /// Tells that the transaction is bound to `key` from now on.
    pub(crate) fn bound(&self, key: &Key) {
        self.span.record("org", key.as_str());
    }

    /// Tells that the commit is asked: until its answer is told, it is unknown whether the transaction is kept, also where its caller stops waiting for the answer.
    pub(crate) const fn committing(&mut self) {
        self.outcome = Outcome::Unknown;
    }

    /// Tells that the server kept the transaction.
    pub(crate) const fn kept(&mut self) {
        self.outcome = Outcome::Kept;
    }

    /// Tells that the beginning, the binding or the finishing of the transaction met `error`, and returns it as the crate's own failure. The span takes the server's code, where it gave one, as the failure's type and as the response's status, and else the case of the failure; never its words, which may quote a value. A connection that went once the commit was asked leaves it unknown whether the transaction was kept.
    pub(crate) fn failed(&mut self, error: &sqlx::Error) -> Failure {
        let failure = Failure::of(error);
        let code = error.as_database_error().and_then(DatabaseError::code);
        if let Some(code) = code.as_deref() {
            self.span.record("db.response.status_code", code);
        }
        let kind = code.as_deref().unwrap_or_else(|| uncoded(&failure));
        self.span.record("error.type", kind);
        if self.outcome != Outcome::Unknown || failure != Failure::Lost {
            self.outcome = Outcome::Failed;
        }
        failure
    }
}

impl Drop for TransactionSpan {
    fn drop(&mut self) {
        self.span.record("outcome", self.outcome.word());
    }
}

/// Returns the name of the server that `options` name, and its port where it is not Postgres's own; neither for a socket, which names no server.
fn server(options: &PgConnectOptions) -> (Option<&str>, Option<u16>) {
    let host = options.get_host();
    // The driver takes a host that begins with `/`, as `PGHOST` may give one, for a socket's folder.
    if options.get_socket().is_some() || host.starts_with('/') {
        return (None, None);
    }
    let port = options.get_port();
    (Some(host), (port != PORT).then_some(port))
}

/// Returns the type of a failure that the server gave no code for: `busy`, no connection was free in time; `lost`, the connection went, or none was made; `unbelieved`, the server's certificate was refused; `declined`, the server refused to speak TLS with this program; and `driver`, any other failure of the driver's own.
const fn uncoded(failure: &Failure) -> &'static str {
    match failure {
        Failure::Busy => "busy",
        Failure::Lost => "lost",
        Failure::Unbelieved { words: _ } => "unbelieved",
        Failure::Declined { words: _ } => "declined",
        Failure::Unique { constraint: _ }
        | Failure::OutOfOrder
        | Failure::BoundAgain
        | Failure::Reported { code: _, words: _ } => "driver",
    }
}

#[cfg(test)]
mod tests;
