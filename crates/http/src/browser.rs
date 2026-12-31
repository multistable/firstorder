// SPDX-License-Identifier: Apache-2.0
//! A person's browser, as the program meets it over HTTP: the one address at which it reaches the program.

use axum::http::Uri;
use axum::http::uri::Scheme;

/// The address at which people's browsers reach the program: a scheme and a host, with its port where that is not the scheme's own, and no path, as a browser writes the address that a page is from. It is no address that the program listens on, since what ends TLS for it, or passes a request on to it, stands before it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublicAddress(String);

impl PublicAddress {
    /// Reads the public address from `address`, of `https`, or of `http` for a machine that tries the program alone: its host in lower case, as a browser writes it; none where it names a user, a path, a query or a port that is no port, since a browser sends back none of the first three, and what stands at each of the program's own paths would be asked elsewhere. A fragment is its reader's to refuse, since `address` no longer holds one.
    #[must_use]
    pub fn read(address: &Uri) -> Option<Self> {
        let authority = address.authority()?;
        if address.path() != "/" || address.query().is_some() {
            return None;
        }
        let scheme = address.scheme()?;
        let own = if *scheme == Scheme::HTTPS {
            443
        } else if *scheme == Scheme::HTTP {
            80
        } else {
            return None;
        };
        // What stands before the host is a user, and what stands after it is a port.
        let host = authority.host();
        let port = match authority.as_str().strip_prefix(host)? {
            "" => own,
            port => port.strip_prefix(':')?.parse::<u16>().ok()?,
        };
        let host = host.to_ascii_lowercase();
        Some(Self(if port == own {
            format!("{scheme}://{host}")
        } else {
            format!("{scheme}://{host}:{port}")
        }))
    }

    /// Returns the address of `path`, one of the program's own paths, which opens with `/`, as a browser reaches it.
    #[must_use]
    pub fn of(&self, path: &str) -> String {
        format!("{}{path}", self.0)
    }
}
