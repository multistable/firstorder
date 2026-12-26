// SPDX-License-Identifier: Apache-2.0
//! Whether a connection is made over TLS, and whom it then believes to be the database: a server that shows a certificate for the address's own host, signed by an authority that is believed, or no server at all.
//!
//! One mode of TLS is taken, `verify-full`, with the authority's certificate named by `sslrootcert`. A mode that encrypts and checks nothing, `require`, proves no server, and one that checks the certificate and not the host's name, `verify-ca`, lets any server pass that any believed authority signed for. Both are refused, and so is an address that names an authority and asks for no check, whose connection would be plain.
//!
//! The authority's certificate is not the only root that is believed: the driver starts from the roots of the system that the program runs on and adds the authority's to them, and the version of it that is taken here has no way to leave the system's out. So a server is refused whose certificate is signed by neither, or names another host; and one passes whose certificate for the address's own host was signed by a public authority that the system believes. A version of the driver that leaves the system's roots out is taken with a test that a certificate of another root is refused.

use std::fs;

use rustls_pki_types::CertificateDer;
use rustls_pki_types::pem::PemObject;
use sqlx::postgres::{PgConnectOptions, PgSslMode};
use url::Url;

use crate::{Asker, Unread};

/// The names by which the driver reads an address's mode of TLS.
const MODE: [&str; 2] = ["sslmode", "ssl-mode"];

/// The names by which the driver reads where an authority's certificate is.
const AUTHORITY: [&str; 3] = ["sslrootcert", "ssl-root-cert", "ssl-ca"];

/// Returns `options`, which the driver read from `address`, set to connect with no TLS where none is asked for, or over TLS to a server that is checked, by its name, against the authority's certificate that `address` names and the system's roots.
///
/// An address that asks for no TLS is set to `disable`, and not left at the driver's own `prefer`, which would encrypt to a server that offers TLS and check nothing. The authority's file is read here, once, so that one that is not there is told as the address is read, and not as a connection that was lost. Only `address` names an authority: `PGSSLROOTCERT` counts for nothing.
///
/// # Errors
///
/// Each case of [`Unread`] but [`Unread::NotAnAddress`], as it says.
pub(crate) fn settle(options: PgConnectOptions, address: &Url) -> Result<PgConnectOptions, Unread> {
    let authority = last(address, &AUTHORITY);
    let asker = match last(address, &MODE) {
        Some(_) => Asker::Address,
        None => Asker::Environment,
    };
    match options.get_ssl_mode() {
        PgSslMode::Disable | PgSslMode::Allow | PgSslMode::Prefer => match authority {
            Some(_) => Err(Unread::AuthorityUnasked),
            None => Ok(options.ssl_mode(PgSslMode::Disable)),
        },
        PgSslMode::Require | PgSslMode::VerifyCa => Err(Unread::Unchecked(asker)),
        PgSslMode::VerifyFull => {
            let path = authority.ok_or(Unread::NoAuthority(asker))?;
            Ok(options.ssl_root_cert_from_pem(certificates(&path)?))
        }
    }
}

/// Returns the value of the last parameter of `address` whose name, read decoded, is one of `names`, as the driver takes the last.
fn last(address: &Url, names: &[&str]) -> Option<String> {
    address
        .query_pairs()
        .filter(|(key, _)| names.contains(&key.as_ref()))
        .last()
        .map(|(_, value)| value.into_owned())
}

/// Returns the text of the file at `path`, which holds at least one certificate in PEM and none that does not read: the driver takes a file that holds none in silence, and believes the system's roots alone.
fn certificates(path: &str) -> Result<Vec<u8>, Unread> {
    let text = fs::read(path).map_err(|_| Unread::AuthorityUnread)?;
    let read: Result<Vec<_>, _> = CertificateDer::pem_slice_iter(&text).collect();
    match read {
        Ok(certificates) if !certificates.is_empty() => Ok(text),
        Ok(_) | Err(_) => Err(Unread::AuthorityUnread),
    }
}
