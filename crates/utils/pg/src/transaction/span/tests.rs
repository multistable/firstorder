// SPDX-License-Identifier: Apache-2.0
//! What a transaction's span says of its server and of a failure with no code, held here since no caller can show it: no test chooses where the tests' server listens, waits out the pool's 30 s or is given each failure of the driver's.

use std::io;

use sqlx::postgres::PgConnectOptions;

use super::{server, uncoded};
use crate::Failure;

/// Returns the options of the host `host` and the port `port`.
fn at(host: &str, port: u16) -> PgConnectOptions {
    PgConnectOptions::new_without_pgpass().host(host).port(port)
}

/// A server is named by its host, and by its port where that is not Postgres's own; a socket names no server.
///
/// Scenario: the server is read of options that name a host at the port 5432, and at the ports on either side of it; and of options that name a socket's folder, as a socket and as a host that begins with `/`, at another port.
///
/// Expected behavior:
/// - the host is given each time, with no port at 5432, and with 5431 and 5433;
/// - neither the host nor the port is given for either socket.
#[test]
fn a_server_is_named_by_its_host_and_a_port_that_is_not_postgress_own() {
    let own = at("db.example", 5432);
    let below = at("db.example", 5431);
    let above = at("db.example", 5433);
    let socket = at("db.example", 5433).socket("/home/ada/postgres");
    let folder = at("/home/ada/postgres", 5433);

    let named = [&own, &below, &above, &socket, &folder].map(server);

    assert_eq!(
        named,
        [
            (Some("db.example"), None),
            (Some("db.example"), Some(5431)),
            (Some("db.example"), Some(5433)),
            (None, None),
            (None, None),
        ]
    );
}

/// A failure with no code of the server's is told by its case.
///
/// Scenario: the driver's failures of a pool that gave no connection in time, of a connection that the other end reset, of a server's certificate that nobody known signed, of a server that ended the handshake with an alert, and of no row where one was asked, are each read as a failure, and its type is asked.
///
/// Expected behavior:
/// - they are `busy`, `lost`, `unbelieved`, `declined` and `driver`.
#[test]
fn a_failure_with_no_code_is_told_by_its_case() {
    let reset = io::Error::from(io::ErrorKind::ConnectionReset);
    let refused = rustls::Error::InvalidCertificate(rustls::CertificateError::UnknownIssuer);
    let alert = rustls::Error::AlertReceived(rustls::AlertDescription::HandshakeFailure);
    let errors = [
        sqlx::Error::PoolTimedOut,
        sqlx::Error::Io(reset),
        sqlx::Error::Io(io::Error::other(refused)),
        sqlx::Error::Io(io::Error::other(alert)),
        sqlx::Error::RowNotFound,
    ];

    let kinds = errors.map(|error| uncoded(&Failure::of(&error)));

    assert_eq!(kinds, ["busy", "lost", "unbelieved", "declined", "driver"]);
}
