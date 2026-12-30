// SPDX-License-Identifier: Apache-2.0
//! A database's address, read once from its text.

use std::fmt;
use std::net::{IpAddr, Ipv6Addr};
use std::path::Path;

use sqlx::ConnectOptions;
use sqlx::postgres::PgConnectOptions;
use url::Url;

use crate::tls;

/// A database's address, read once from its text: a URL of the scheme `postgres` or `postgresql`, with `//` after its scheme, which says what to connect to, and whether over TLS, to a server that is checked, or with none.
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
    /// [`Unread::NotAnAddress`] where `text` is no URL of the scheme `postgres` or `postgresql`, has no `//` after its scheme, is one that the driver does not read, or gives a host, a socket's folder or a database's name that holds what it may not, as a user and a password that slipped out of place do; and each other case of [`Unread`] but [`Unread::NoDatabase`], which [`Address::with_user`] alone gives, where the address, or `PGSSLMODE` for one that names no `sslmode`, asks for TLS and the server would not be checked by its name against an authority's certificate, or where the address names that certificate and no such check is asked for. It reads the file of the certificate that the address names, and no other. No case keeps anything of the text.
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
        let options = tls::settle(options, &url)?;
        let password =
            url.password().is_some() || url.query_pairs().any(|(key, _)| key == "password");
        Ok(Self { options, password })
    }

    /// Returns whether its text holds a password, as the driver reads one: in its user's part, or as its parameter `password`, whose name is read decoded, as `pass%77ord`, since the driver reads it so.
    #[must_use]
    pub const fn holds_password(&self) -> bool {
        self.password
    }

    /// Returns the same address with the user `user`, and nothing else of it changed: its host, its database, its parameters and any password stay, so that `user` logs in there as this address's own user does.
    ///
    /// # Errors
    ///
    /// [`Unread::NoDatabase`] where the address names no database, or gives it the empty name: Postgres takes the user's name for the database's there, so the same address with another user would reach another database. A name that the driver takes from `PGDATABASE`, where the address gives none, is one that it names.
    pub fn with_user(&self, user: &str) -> Result<Self, Unread> {
        if self.options.get_database().is_none_or(str::is_empty) {
            return Err(Unread::NoDatabase);
        }
        Ok(Self {
            options: self.options.clone().username(user),
            password: self.password,
        })
    }

    /// Returns what a connection to it logs in by but for a password: its host, an IPv6 one in its brackets, whether its text gave them or not, its port and its user, each as the driver uses it, wherever it came from.
    ///
    /// # Errors
    ///
    /// [`BySocket`] where the address, or `PGHOST` for one that names no host, leads through a socket's folder, which is no host.
    pub fn login(&self) -> Result<Login, BySocket> {
        let host = self.options.get_host();
        if self.options.get_socket().is_some() || host.starts_with('/') {
            return Err(BySocket);
        }
        Ok(Login {
            host: bracketed(host),
            port: self.options.get_port(),
            user: self.options.get_username().to_owned(),
        })
    }

    /// Returns what to connect to.
    pub(crate) const fn options(&self) -> &PgConnectOptions {
        &self.options
    }

    /// Returns whether each connection to it is made over TLS, to a server that is checked: whether it was read with `verify-full`, the one mode of TLS that is taken. That holds through a socket too, where the driver asks its server for TLS as it asks a host's.
    pub(crate) fn checks_its_server(&self) -> bool {
        matches!(
            self.options.get_ssl_mode(),
            sqlx::postgres::PgSslMode::VerifyFull
        )
    }
}

/// What a connection to an address logs in by but for its password, as [`Address::login`] gives it: what a password that is made for one login is made for. Its host is one that [`Address`] takes, and its user any text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Login {
    /// The server's host: a name of plain characters, or an address in numbers, an IPv6 one in its brackets.
    pub host: String,
    /// The port that the server listens on.
    pub port: u16,
    /// The user who logs in.
    pub user: String,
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

/// Returns `host` as it is, but an IPv6 address whose text gave no brackets in them.
fn bracketed(host: &str) -> String {
    if host.parse::<Ipv6Addr>().is_ok() {
        format!("[{host}]")
    } else {
        host.to_owned()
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
            None => formatter.write_str(&bracketed(options.get_host()))?,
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

/// Why a text is not read as a database's address, or an address is not given another user, from a closed set. None keeps anything of the text, which may hold a password.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unread {
    /// It is no URL of the scheme `postgres` or `postgresql`, has no `//` after its scheme, is one that the driver does not read, or gives a host, a socket's folder or a database's name that holds what it may not.
    NotAnAddress,
    /// TLS is asked for, where the asker says, in a mode that does not check that the server is the one that the address names: `require`, which checks nothing, or `verify-ca`, which does not check the host's name.
    Unchecked(Asker),
    /// A server that is checked is asked for, by `verify-full` where the asker says, and the address names no authority's certificate to check it against.
    NoAuthority(Asker),
    /// The file that the address's `sslrootcert` names cannot be read, holds no certificate in PEM, or holds one that does not read.
    AuthorityUnread,
    /// The address names an authority's certificate, and no mode that checks the server against it is asked for, so that the connection would be plain.
    AuthorityUnasked,
    /// The address names no database, and another user was asked for: Postgres takes the user's name for the database's, so that the other user would reach another database. An address that names none is read all the same, and [`Address::with_user`] alone gives this.
    NoDatabase,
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
    /// Returns what to do about it where it is its own, and none where its caller's fix for an address that does not read is the one: the fix of what is missing for a server that is checked, which says where to give it, or where to stop asking for TLS.
    #[must_use]
    pub const fn fix(self) -> Option<&'static str> {
        match self {
            Self::NotAnAddress => None,
            Self::Unchecked(Asker::Address) => Some(
                "Set `sslmode` to `verify-full` in the database's address, and give its `sslrootcert` the path of the certificate, in PEM, of the authority that signs the server's; or leave `sslmode` out for a connection with no TLS.",
            ),
            Self::Unchecked(Asker::Environment) => Some(
                "Set `sslmode` to `verify-full` in the database's address, and give its `sslrootcert` the path of the certificate, in PEM, of the authority that signs the server's; or unset `PGSSLMODE` in the environment that runs the program for a connection with no TLS.",
            ),
            Self::NoAuthority(Asker::Address) => Some(
                "Give the database's address `sslrootcert`, the path of the certificate, in PEM, of the authority that signs the server's; or leave `sslmode` out for a connection with no TLS.",
            ),
            Self::NoAuthority(Asker::Environment) => Some(
                "Give the database's address `sslrootcert`, the path of the certificate, in PEM, of the authority that signs the server's; or unset `PGSSLMODE` in the environment that runs the program for a connection with no TLS.",
            ),
            Self::AuthorityUnread => Some(
                "See that the file that `sslrootcert` names is there, that the program may read it, and that it holds the authority's certificate in PEM.",
            ),
            Self::AuthorityUnasked => Some(
                "Set `sslmode` to `verify-full` in the database's address; or leave `sslrootcert` out for a connection with no TLS.",
            ),
            Self::NoDatabase => Some(
                "Name the database in the database's address, after its host, as `postgresql://<user>@<host>:<port>/<database>` does.",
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
            Self::Unchecked(Asker::Address) => {
                "The address asks for TLS, by its `sslmode`, in a mode that does not check that the server is the one that it names: the program speaks TLS to its database by `verify-full` alone."
            }
            Self::Unchecked(Asker::Environment) => {
                "The environment asks for TLS, by `PGSSLMODE`, which the driver reads where the address names no `sslmode`, in a mode that does not check that the server is the one that the address names: the program speaks TLS to its database by `verify-full` alone."
            }
            Self::NoAuthority(Asker::Address) => {
                "The address asks for a server that is checked, by its `sslmode`, and names no authority's certificate to check it against."
            }
            Self::NoAuthority(Asker::Environment) => {
                "The environment asks for a server that is checked, by `PGSSLMODE`, which the driver reads where the address names no `sslmode`, and the address names no authority's certificate to check it against."
            }
            Self::AuthorityUnread => {
                "The address's `sslrootcert` names no authority's certificate that reads: its file is not there, may not be read, or does not hold certificates in PEM."
            }
            Self::AuthorityUnasked => {
                "The address names an authority's certificate, by its `sslrootcert`, and does not ask for the server to be checked against it."
            }
            Self::NoDatabase => {
                "The address names no database, so Postgres takes the user's name for the database's, and the same address with another user would reach another database."
            }
        })
    }
}

impl std::error::Error for Unread {}

/// Why an address gives no login: it leads to its server through a socket's folder, and a login names a host and its port. An address through one is read all the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BySocket;

impl BySocket {
    /// Returns what to do about it.
    #[must_use]
    pub const fn fix(self) -> &'static str {
        "Name the server's host and its port in the database's address, as `postgresql://<user>@<host>:<port>/<database>` does, and no socket's folder."
    }
}

impl fmt::Display for BySocket {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("The address leads to its server through a socket's folder, by its own host or by `PGHOST`, which the driver reads where the address names none, and names no host and port to log in at.")
    }
}

impl std::error::Error for BySocket {}
