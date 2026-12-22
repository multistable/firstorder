// SPDX-License-Identifier: Apache-2.0
//! A database's address, read once from its text.

use std::fmt;
use std::net::{IpAddr, Ipv6Addr};
use std::path::Path;

use sqlx::ConnectOptions;
use sqlx::postgres::{PgConnectOptions, PgSslMode};
use url::Url;

/// A database's address, read once from its text: a URL of the scheme `postgres` or `postgresql`, with `//` after its scheme, which says what to connect to.
///
/// It is written as its host, or its socket's folder, then `/` and its database's name where it names one, and never as more: its `Display` and its `Debug` alike. Each of the three is judged as the driver will use it, wherever it came from: the URL, its parameters `host` and `dbname`, or Postgres's own variables, as `PGHOST`, which the driver reads for what the address leaves out. A host is a name of letters, digits, `.`, `-` and `_`, or an address in numbers, an IPv6 one written in its brackets; a socket's folder, a path of those and `/`; a database's name, as the driver reads it, decoded, of letters, digits, `.`, `-` and `_` alone, so that a separator encoded twice is no `%` that a line writes. So no line that writes an address holds what it gives as its password or its user's part. A password that the text does not hold may come from `PGPASSWORD` or a `.pgpass` file, as the driver reads them.
#[derive(Clone)]
pub struct Address {
    /// What to connect to.
    options: PgConnectOptions,
    /// Whether its text holds a password, as the driver reads one.
    password: bool,
}

impl Address {
    /// Reads `text` as a database's address.
    ///
    /// # Errors
    ///
    /// [`Unread::NotAnAddress`] where `text` is no URL of the scheme `postgres` or `postgresql`, has no `//` after its scheme, is one that the driver does not read, or gives a host, a socket's folder or a database's name that holds what it may not, as a user and a password that slipped out of place do; [`Unread::Tls`] where TLS is asked for, by `sslmode` of `require` or stronger, in the address or in `PGSSLMODE`, which this build does not speak to its database. Either keeps nothing of the text.
    pub fn read(text: &str) -> Result<Self, Unread> {
        let url = Url::parse(text).map_err(|_| Unread::NotAnAddress)?;
        if !matches!(url.scheme(), "postgres" | "postgresql") || !url.has_authority() {
            return Err(Unread::NotAnAddress);
        }
        let options = PgConnectOptions::from_url(&url).map_err(|_| Unread::NotAnAddress)?;
        let place = match options.get_socket() {
            Some(socket) => folder(socket),
            None => host(options.get_host()),
        };
        let database = options
            .get_database()
            .is_none_or(|database| database.chars().all(plain));
        if !(place && database) {
            return Err(Unread::NotAnAddress);
        }
        match options.get_ssl_mode() {
            PgSslMode::Require | PgSslMode::VerifyCa | PgSslMode::VerifyFull => {
                let address = url
                    .query_pairs()
                    .any(|(key, _)| key == "sslmode" || key == "ssl-mode");
                return Err(Unread::Tls(if address {
                    Asker::Address
                } else {
                    Asker::Environment
                }));
            }
            PgSslMode::Disable | PgSslMode::Allow | PgSslMode::Prefer => {}
        }
        let password =
            url.password().is_some() || url.query_pairs().any(|(key, _)| key == "password");
        Ok(Self { options, password })
    }

    /// Returns whether its text holds a password, as the driver reads one: in its user's part, or as its parameter `password`, whose name is read decoded, as `pass%77ord`, since the driver reads it so.
    #[must_use]
    pub const fn holds_password(&self) -> bool {
        self.password
    }

    /// Returns what to connect to.
    pub(crate) const fn options(&self) -> &PgConnectOptions {
        &self.options
    }
}

/// Returns whether `character` is one that a host's name, a socket's folder or a database's name may hold: a letter or a digit of ASCII, `.`, `-` or `_`.
const fn plain(character: char) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_')
}

/// Returns whether `host` is one that the driver connects to and a line may write: a name of plain characters, an address in numbers (an IPv6 one in its brackets or without them, as its parameter `host` and `PGHOST` may give one, since the driver connects to both alike), or a socket's folder where it begins with `/`, as `PGHOST` may give one.
fn host(host: &str) -> bool {
    if host.starts_with('/') {
        return folder(Path::new(host));
    }
    let numbers = host
        .strip_prefix('[')
        .and_then(|inner| inner.strip_suffix(']'))
        .map_or_else(
            || host.parse::<IpAddr>().is_ok(),
            |inner| inner.parse::<Ipv6Addr>().is_ok(),
        );
    numbers || (!host.is_empty() && host.chars().all(plain))
}

/// Writes `host` as it is, but an IPv6 address whose text gave no brackets in them.
fn bracketed(host: &str, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    if host.parse::<Ipv6Addr>().is_ok() {
        write!(formatter, "[{host}]")
    } else {
        formatter.write_str(host)
    }
}

/// Returns whether `folder` is a socket's folder that a line may write: a path that begins with `/`, of plain characters and `/`.
fn folder(folder: &Path) -> bool {
    folder.to_str().is_some_and(|folder| {
        folder.starts_with('/')
            && folder
                .chars()
                .all(|character| character == '/' || plain(character))
    })
}

impl fmt::Display for Address {
    /// Writes the host, or the socket's folder, then `/` and the database's name where the address names one; where it names none, the host or the folder alone, never the user's name, which Postgres takes in its place. An IPv6 host is written in its brackets, whether its text gave them or not.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let options = &self.options;
        match options.get_socket() {
            Some(folder) => write!(formatter, "{}", folder.display())?,
            None => bracketed(options.get_host(), formatter)?,
        }
        match options.get_database() {
            Some(database) => write!(formatter, "/{database}"),
            None => Ok(()),
        }
    }
}

impl fmt::Debug for Address {
    /// Writes what `Display` writes, and no more.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Address({self})")
    }
}

/// Why a text is not read as a database's address, from a closed set. None keeps anything of the text, which may hold a password.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unread {
    /// It is no URL of the scheme `postgres` or `postgresql`, has no `//` after its scheme, is one that the driver does not read, or gives a host, a socket's folder or a database's name that holds what it may not.
    NotAnAddress,
    /// TLS is asked for, by `sslmode` of `require`, `verify-ca` or `verify-full`, where the asker says, and this build speaks no TLS to its database.
    Tls(Asker),
}

/// What asked for TLS: the address, or the environment, which the driver reads where the address does not say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asker {
    /// The address's parameter `sslmode`.
    Address,
    /// The environment's `PGSSLMODE`, which the driver reads where the address names no `sslmode`.
    Environment,
}

impl Unread {
    /// Returns what to do about it where it is its own, and none where its caller's fix for an address that does not read is the one: the fix of TLS asked for, which says where to stop asking for it.
    #[must_use]
    pub const fn fix(self) -> Option<&'static str> {
        match self {
            Self::NotAnAddress => None,
            Self::Tls(Asker::Address) => Some(
                "Leave `sslmode` out of the database's address, or set it to `disable` or `prefer` there.",
            ),
            Self::Tls(Asker::Environment) => Some(
                "Unset `PGSSLMODE`, or set it to `disable` or `prefer`, in the environment that runs the program.",
            ),
        }
    }
}

impl fmt::Display for Unread {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NotAnAddress => {
                "The text is no Postgres address: a URL of the scheme `postgres` or `postgresql`, with `//` after it, as `postgresql://<user>@<host>:<port>/<database>`, whose host is a name of letters, digits, `.`, `-` and `_`, or an address in numbers, whose socket's folder is a path of those and `/`, and whose database's name is of letters, digits, `.`, `-` and `_` alone, as the driver takes each from the address or from Postgres's own variables."
            }
            Self::Tls(Asker::Address) => {
                "The address asks for TLS, by its `sslmode`, and this build of the program speaks no TLS to its database."
            }
            Self::Tls(Asker::Environment) => {
                "The environment asks for TLS, by `PGSSLMODE`, which the driver reads where the address names no `sslmode`, and this build of the program speaks no TLS to its database."
            }
        })
    }
}

impl std::error::Error for Unread {}
