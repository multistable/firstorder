// SPDX-License-Identifier: Apache-2.0
//! A database's address, read once from its text.

use std::fmt;

use sqlx::ConnectOptions;
use sqlx::postgres::PgConnectOptions;
use url::Url;

/// A database's address, read once from its text: a URL of the scheme `postgres` or `postgresql`, with `//` after its scheme, which says what to connect to.
///
/// It is written as its host, or its socket's folder, then `/` and its database's name where it names one, and never as more, so that no line that writes it holds a user or a password: its `Display` and its `Debug` alike. A password that the text does not hold may come from `PGPASSWORD` or a `.pgpass` file, as the driver reads them.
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
    /// [`NotAnAddress`] where `text` is no URL of the scheme `postgres` or `postgresql`, has no `//` after its scheme, names a database whose name holds `@`, `:` or `/`, as a user and a password that slipped out of place do, or is one that the driver does not read; it keeps nothing of the text.
    pub fn read(text: &str) -> Result<Self, NotAnAddress> {
        let url = Url::parse(text).map_err(|_| NotAnAddress)?;
        if !matches!(url.scheme(), "postgres" | "postgresql") || !url.has_authority() {
            return Err(NotAnAddress);
        }
        let options = PgConnectOptions::from_url(&url).map_err(|_| NotAnAddress)?;
        if options
            .get_database()
            .is_some_and(|database| database.contains(['@', ':', '/']))
        {
            return Err(NotAnAddress);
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

impl fmt::Display for Address {
    /// Writes the host, or the socket's folder, then `/` and the database's name where the address names one; where it names none, the host or the folder alone, never the user's name, which Postgres takes in its place.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let options = &self.options;
        match options.get_socket() {
            Some(folder) => write!(formatter, "{}", folder.display())?,
            None => formatter.write_str(options.get_host())?,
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

/// Why a text is not read as a database's address: it is no URL of the scheme `postgres` or `postgresql`, has no `//` after its scheme, names a database whose name holds `@`, `:` or `/`, or is one that the driver does not read. It keeps nothing of the text, which may hold a password.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotAnAddress;

impl fmt::Display for NotAnAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(
            "The text is no Postgres address: a URL of the scheme `postgres` or `postgresql`, with `//` after it, as `postgresql://<user>@<host>:<port>/<database>`, whose database's name holds no `@`, `:` or `/`.",
        )
    }
}

impl std::error::Error for NotAnAddress {}
