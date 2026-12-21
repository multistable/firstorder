// SPDX-License-Identifier: Apache-2.0
//! The tests' server, as the check of the descriptions reaches it: its address, read in parts, and Postgres's own `psql`, inside the server's container or on the `PATH`.

use std::path::Path;
use std::process::{Command, Stdio};

use crate::finding::Failure;
use crate::tool::inside;

/// The variable that names the tests' server: its maintenance database, as a user who may make databases.
pub(crate) const VARIABLE: &str = "FIRSTORDER_TEST_POSTGRES_URL";

/// The variable that names the server's container, where `verify` started the server.
pub(crate) const CONTAINER: &str = "FIRSTORDER_TEST_POSTGRES_CONTAINER";

/// A database of the tests' server, by the parts of its address, `<scheme>://[<user>[:<password>]@]<host>/<database>[?<options>]`, each as the address writes it, and the server's container, where `verify` started it.
#[derive(Clone)]
pub(super) struct Server {
    /// The scheme, such as `postgresql`.
    scheme: String,
    /// The user, where the address names one.
    user: Option<String>,
    /// The password, where the address holds one, which no line that this check prints holds.
    word: Option<String>,
    /// The host, and its port where the address names one.
    host: String,
    /// The database.
    database: String,
    /// What follows `?`, with it, or nothing.
    options: String,
    /// The container of the server, where `verify` started it.
    container: Option<String>,
}

impl Server {
    /// Reads the server from [`VARIABLE`], and its container from [`CONTAINER`].
    pub(super) fn read() -> Result<Self, Failure> {
        let unset = || {
            let what = format!("no Postgres is named: `{VARIABLE}` is not set");
            let fix = format!(
                "run `cargo xtask verify`, which starts one, or set `{VARIABLE}` to the address of a Postgres 16 whose user may make databases"
            );
            Failure::new("xtask", &what, &fix)
        };
        let named = |variable| std::env::var(variable).ok().filter(|set| !set.is_empty());
        let url = named(VARIABLE).ok_or_else(unset)?;
        Self::parsed(&url, named(CONTAINER)).ok_or_else(|| {
            let what = format!(
                "`{VARIABLE}` holds no address of the form `postgresql://<user>:<password>@<host>:<port>/<database>`"
            );
            Failure::new("xtask", &what, &format!("set `{VARIABLE}` to one"))
        })
    }

    /// Returns the server of `url`, whose container is `container`, or none where `url` is no address.
    fn parsed(url: &str, container: Option<String>) -> Option<Self> {
        let (scheme, rest) = url.split_once("://")?;
        let (rest, options) = rest
            .split_once('?')
            .map_or((rest, String::new()), |(rest, options)| {
                (rest, format!("?{options}"))
            });
        let (authority, database) = rest.split_once('/').unwrap_or((rest, ""));
        let (user, host) = authority
            .rsplit_once('@')
            .map_or((None, authority), |(user, host)| (Some(user), host));
        let (user, word) = user.map_or((None, None), |user| {
            user.split_once(':')
                .map_or((Some(user), None), |(user, word)| (Some(user), Some(word)))
        });
        Some(Self {
            scheme: scheme.to_owned(),
            user: user.map(str::to_owned),
            word: word.map(str::to_owned),
            host: host.to_owned(),
            database: database.to_owned(),
            options,
            container,
        })
    }

    /// Returns the server's database `database`.
    pub(super) fn on(&self, database: &str) -> Self {
        Self {
            database: database.to_owned(),
            ..self.clone()
        }
    }

    /// Returns the address of the server's database `database`, with its password: for a program that takes it in its variables alone.
    pub(super) fn address(&self, database: &str) -> String {
        self.written(database, self.word.as_deref())
    }

    /// Returns the address of `database`, with the password `word` where it is given.
    fn written(&self, database: &str, word: Option<&str>) -> String {
        let user = match (&self.user, word) {
            (Some(user), Some(word)) => format!("{user}:{word}@"),
            (Some(user), None) => format!("{user}@"),
            (None, _) => String::new(),
        };
        let (scheme, host, options) = (&self.scheme, &self.host, &self.options);
        format!("{scheme}://{user}{host}/{database}{options}")
    }

    /// Runs `sql` in the database by `psql`, and returns, where it fails, the failure of `what`, the step that it was asked.
    pub(super) fn ask(&self, root: &Path, what: &str, sql: &str) -> Result<(), Failure> {
        let (program, mut psql) = self.psql();
        inside(&mut psql, root);
        let said = psql
            .args(["--no-psqlrc", "--quiet", "--set", "ON_ERROR_STOP=1"])
            .args(["--command", sql])
            .current_dir(root)
            .stdin(Stdio::null())
            .output();
        let fix = format!(
            "Correct what `psql` says; where it cannot be run, install it, or leave `{VARIABLE}` unset, so that `verify` starts a server in Docker and runs its own"
        );
        let said = said.map_err(|error| {
            let what = format!("`{program}` cannot be run to {what}: {error}");
            Failure::new(program, &what, &fix)
        })?;
        if said.status.success() {
            return Ok(());
        }
        let printed = String::from_utf8_lossy(&said.stderr);
        let what = format!("`psql` could not {what}: {}", printed.trim());
        Err(Failure::new("psql", &what, &fix))
    }

    /// Returns `psql`, by the program that runs it, to be given its words: inside the server's container, where the socket signs the user in with no password; or on the `PATH`, by the database's address, with the password in its variables.
    fn psql(&self) -> (&'static str, Command) {
        let Some(container) = &self.container else {
            let mut psql = Command::new("psql");
            psql.args(["--dbname", &self.written(&self.database, None)]);
            if let Some(word) = self.word.as_deref().and_then(decoded) {
                psql.env("PGPASSWORD", word);
            }
            return ("psql", psql);
        };
        let mut docker = Command::new("docker");
        docker.args(["exec", container, "psql"]);
        if let Some(user) = self.user.as_deref().and_then(decoded) {
            docker.args(["--username", &user]);
        }
        if let Some(database) = decoded(&self.database).filter(|name| !name.is_empty()) {
            docker.args(["--dbname", &database]);
        }
        ("docker", docker)
    }
}

/// Returns `text` with each `%` and the two hexadecimal digits after it read as the byte that they write, as an address writes a character that it may not hold; none where they do not write text.
fn decoded(text: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.bytes();
    while let Some(byte) = rest.next() {
        if byte == b'%' {
            let pair = [rest.next()?, rest.next()?];
            let digits = std::str::from_utf8(&pair).ok()?;
            bytes.push(u8::from_str_radix(digits, 16).ok()?);
        } else {
            bytes.push(byte);
        }
    }
    String::from_utf8(bytes).ok()
}
