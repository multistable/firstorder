// SPDX-License-Identifier: Apache-2.0
//! A database's address, read once from its text.

use std::fmt;

use sqlx::ConnectOptions;
use sqlx::postgres::PgConnectOptions;
use url::Url;

/// A database's address, read once from its text: a URL of the scheme `postgres` or `postgresql`, which says what to connect to.
///
/// It is written as its host, or its socket's folder, then `/` and its database's name, and never as more, so that no line that writes it holds a user or a password: its `Display` and its `Debug` alike. A password that the text does not hold may come from `PGPASSWORD` or a `.pgpass` file, as the driver reads them.
#[derive(Clone)]
pub struct Address {
    /// What to connect to.
    options: PgConnectOptions,
}

impl Address {
    /// Reads `text` as a database's address.
    ///
    /// # Errors
    ///
    /// [`NotAnAddress`] where `text` is no URL of the scheme `postgres` or `postgresql`, or one that the driver does not read; it keeps nothing of the text.
    pub fn read(text: &str) -> Result<Self, NotAnAddress> {
        let url = Url::parse(text).map_err(|_| NotAnAddress)?;
        if !matches!(url.scheme(), "postgres" | "postgresql") {
            return Err(NotAnAddress);
        }
        let options = PgConnectOptions::from_url(&url).map_err(|_| NotAnAddress)?;
        Ok(Self { options })
    }

    /// Returns what to connect to.
    pub(crate) const fn options(&self) -> &PgConnectOptions {
        &self.options
    }
}

impl fmt::Display for Address {
    /// Writes the host, or the socket's folder, `/` and the database's name, which is the user's where the address names none, as Postgres takes it.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let options = &self.options;
        let database = options
            .get_database()
            .unwrap_or_else(|| options.get_username());
        match options.get_socket() {
            Some(folder) => write!(formatter, "{}/{database}", folder.display()),
            None => write!(formatter, "{}/{database}", options.get_host()),
        }
    }
}

impl fmt::Debug for Address {
    /// Writes what `Display` writes, and no more.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Address({self})")
    }
}

/// Why a text is not read as a database's address: it is no URL of the scheme `postgres` or `postgresql`, or one that the driver does not read. It keeps nothing of the text, which may hold a password.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotAnAddress;

impl fmt::Display for NotAnAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(
            "The text is no Postgres address: a URL of the scheme `postgres` or `postgresql`, as `postgresql://<user>@<host>:<port>/<database>`.",
        )
    }
}

impl std::error::Error for NotAnAddress {}
