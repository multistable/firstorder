// SPDX-License-Identifier: Apache-2.0
//! A login to a database: what a token is signed for.

use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::net::Ipv6Addr;

use url::Host;

use crate::region::Region;

/// A login to a database: its host, its port, the user who logs in, and the region that it stands in, which a token is signed for. It holds no secret, and its `Debug` writes each.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Login {
    /// The database's host, as it was given.
    host: String,
    /// The port that the database listens on.
    port: u16,
    /// The user who logs in, any text.
    user: String,
    /// The region that the database stands in.
    region: Region,
}

impl Login {
    /// Returns the login to `host` and `port` as `user`, in `region`.
    ///
    /// # Errors
    ///
    /// [`NoHost`] where `host` is not a host and nothing else: a name of letters and digits of ASCII, `.`, `-` and `_`, or an address in numbers, an IPv6 one in its brackets; and where a link could not hold it, as a name that ends in a number that is no IPv4 address. It is written into the link that is signed, so a port, a path or a user's part there would change what is signed.
    pub fn new(host: &str, port: u16, user: &str, region: Region) -> Result<Self, NoHost> {
        if !is_host(host) {
            return Err(NoHost);
        }
        Ok(Self {
            host: host.to_owned(),
            port,
            user: user.to_owned(),
            region,
        })
    }

    /// Returns the database's host, as it was given.
    pub(crate) fn host(&self) -> &str {
        &self.host
    }

    /// Returns the port that the database listens on.
    pub(crate) const fn port(&self) -> u16 {
        self.port
    }

    /// Returns the user who logs in.
    pub(crate) fn user(&self) -> &str {
        &self.user
    }

    /// Returns the region that the database stands in.
    pub(crate) const fn region(&self) -> &Region {
        &self.region
    }
}

/// Returns whether `host` is a name of plain characters or an IPv6 address in its brackets, and is read as a host of a link, as the database service's own generator of tokens judges one (`aws-sdk-rds` 1.169.0, `src/auth_token.rs`).
fn is_host(host: &str) -> bool {
    let name_or_address = host
        .strip_prefix('[')
        .and_then(|inner| inner.strip_suffix(']'))
        .map_or_else(
            || {
                !host.is_empty()
                    && host.bytes().all(|byte| {
                        byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_')
                    })
            },
            |inner| inner.parse::<Ipv6Addr>().is_ok(),
        );
    name_or_address && Host::parse(host).is_ok()
}

/// Why a text is no host of a login. It keeps nothing of the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoHost;

impl Display for NoHost {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(
            "A database's host is a name of letters, digits, `.`, `-` and `_`, or an address in numbers, an IPv6 one in its brackets as `[::1]`, with no port, and this text is none.",
        )
    }
}

impl Error for NoHost {}
