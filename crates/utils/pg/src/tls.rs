// SPDX-License-Identifier: Apache-2.0
//! Whether a connection is made over TLS, and whom it then believes to be the database: a server that shows a certificate for the address's own host, signed by an authority that is believed, or no server at all.
//!
//! One mode of TLS is taken, `verify-full`, with the authority's certificate named by `sslrootcert`. A mode that encrypts and checks nothing, `require`, proves no server, and one that checks the certificate and not the host's name, `verify-ca`, lets any server pass that any believed authority signed for. Both are refused, and so is an address that names an authority and asks for no check, whose connection would be plain.
//!
//! The authority's certificate is not the only root that is believed: the driver starts from the roots of the system that the program runs on and adds the authority's to them, and the version of it that is taken here has no setting that leaves the system's out. So a server is refused whose certificate is signed by neither, or names another host; and one passes whose certificate for the address's own host was signed by any root that the system believes, a public authority's or one that was added to the system. A version of the driver that leaves the system's roots out is taken with a test that a certificate of another root is refused.
//!
//! The environment can put other roots in the system's place: where `SSL_CERT_FILE` names a file, or `SSL_CERT_DIR` a folder, the library by which the driver finds the system's roots, `rustls-native-certs`, reads those certificates and none of the system's. Each then counts beside the authority's, as a root of the system would; where the file holds none, or is not there, the authority's alone counts. Either variable holds for the whole process, so every other connection over TLS whose client finds its roots by that library would believe the same ones and no root of the system's. So the program sets neither, and nothing here reads them.

use std::fs;

use rustls::RootCertStore;
use rustls::pki_types::CertificateDer;
use rustls::pki_types::pem::PemObject;
use sqlx::postgres::{PgConnectOptions, PgSslMode};
use url::Url;

use crate::{Asker, Unread};

/// The names by which the driver reads an address's mode of TLS.
const MODE: [&str; 2] = ["sslmode", "ssl-mode"];

/// The names by which the driver reads where an authority's certificate is.
const AUTHORITY: [&str; 3] = ["sslrootcert", "ssl-root-cert", "ssl-ca"];

/// Returns `options`, which the driver read from `address`, set to connect with no TLS where none is asked for, or over TLS to a server that is checked, by its name, against the authority's certificate that `address` names and the system's roots.
///
/// An address that asks for no TLS is set to `disable`, and not left at the driver's own `prefer`, which would encrypt to a server that offers TLS and check nothing. The authority's file is read here, once, so that one that is not there is told as the address is read, and not as a connection that was lost. Of the names by which the driver takes an authority's certificate, only those of `address` count: `PGSSLROOTCERT` counts for nothing. What the environment can put in the place of the system's roots is said at the head of this file.
///
/// # Errors
///
/// Each case of [`Unread`] but [`Unread::NotAnAddress`] and [`Unread::NoDatabase`], as it says.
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

/// Returns the text of the file at `path`, which holds at least one certificate in PEM and none that does not read: each is judged as the driver will judge it, by the TLS library's own taking of a root, so that a text whose PEM is whole and whose content is no certificate is told here, and not as a server that was refused. The driver takes a file that holds none in silence, and believes the system's roots alone.
fn certificates(path: &str) -> Result<Vec<u8>, Unread> {
    let text = fs::read(path).map_err(|_| Unread::AuthorityUnread)?;
    let mut roots = RootCertStore::empty();
    for certificate in CertificateDer::pem_slice_iter(&text) {
        let certificate = certificate.map_err(|_| Unread::AuthorityUnread)?;
        roots
            .add(certificate)
            .map_err(|_| Unread::AuthorityUnread)?;
    }
    if roots.is_empty() {
        Err(Unread::AuthorityUnread)
    } else {
        Ok(text)
    }
}
