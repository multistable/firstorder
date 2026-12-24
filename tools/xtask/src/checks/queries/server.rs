// SPDX-License-Identifier: Apache-2.0
//! The tests' server, as the check of the descriptions reaches it: its address, read as sqlx reads it, and Postgres's own `psql`, inside the server's container or on the `PATH`.

use std::borrow::Cow;
use std::path::Path;
use std::process::{Command, Stdio};

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};
use url::Url;

use crate::finding::Failure;
use crate::tool::inside;

/// The variable that names the tests' server: its maintenance database, as a user who may make databases.
pub(crate) const VARIABLE: &str = "FIRSTORDER_TEST_POSTGRES_URL";

/// The variable that names the server's container, where `verify` started the server.
pub(crate) const CONTAINER: &str = "FIRSTORDER_TEST_POSTGRES_CONTAINER";

/// What mends a step that `psql` refuses, where the step is the check's own, such as making or removing a database.
pub(super) const CORRECTED: &str = "Correct what `psql` says";

/// The options of an address that name its password and its database, which libpq and sqlx take beside the address's own parts.
const PASSWORD: &str = "password";

/// The option of an address that names its database.
const DATABASE: &str = "dbname";

/// The option of an address that names its user.
const USER: &str = "user";

/// What an option's name or value holds as itself where the address writes it again: letters, digits, `-`, `.`, `_` and `~`, which no reader decodes otherwise; every other character is percent-encoded.
const WRITTEN: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// A database of the tests' server: its address, and the user, the password and the database that it names, in its own parts or in its options, and the server's container, where `verify` started it.
#[derive(Clone)]
pub(super) struct Server {
    /// The address, as it was given, password and all.
    given: Url,
    /// The user, where the address names one.
    user: Option<String>,
    /// The password, where the address holds one, which no argument of a program and no line that this check prints holds.
    word: Option<String>,
    /// The database.
    database: String,
    /// The container of the server, where `verify` started it.
    container: Option<String>,
}

impl Server {
    /// Reads the server from [`VARIABLE`], and its container from [`CONTAINER`].
    pub(super) fn read() -> Result<Self, Failure> {
        let unset = || {
            let what = format!("no Postgres is named: `{VARIABLE}` is not set");
            let fix = format!(
                "run `cargo xtask verify`, which starts one, or set `{VARIABLE}` to the address of a Postgres of the major release that `tools/xtask/tools.toml` pins, whose user is a superuser"
            );
            Failure::new("xtask", &what, &fix)
        };
        let named = |variable| std::env::var(variable).ok().filter(|set| !set.is_empty());
        let address = named(VARIABLE).ok_or_else(unset)?;
        Self::parsed(&address, named(CONTAINER)).ok_or_else(|| {
            let what = format!(
                "`{VARIABLE}` holds no address of the form `postgresql://<user>:<password>@<host>:<port>/<database>`"
            );
            Failure::new("xtask", &what, &format!("set `{VARIABLE}` to one"))
        })
    }

    /// Returns the server of `address`, whose container is `container`, or none where `address` is no address of Postgres. An option names the user, the password or the database in place of the address's own part, as it does for libpq and sqlx.
    fn parsed(address: &str, container: Option<String>) -> Option<Self> {
        let given = Url::parse(address).ok()?;
        if !matches!(given.scheme(), "postgres" | "postgresql") || given.cannot_be_a_base() {
            return None;
        }
        let read = |part: &str| {
            percent_decode_str(part)
                .decode_utf8()
                .ok()
                .map(Cow::into_owned)
        };
        let mut user = Some(given.username())
            .filter(|user| !user.is_empty())
            .and_then(read);
        let mut word = given.password().and_then(read);
        let mut database = read(given.path().trim_start_matches('/'))?;
        for (key, value) in given.query_pairs() {
            match key.as_ref() {
                USER => user = Some(value.into_owned()),
                PASSWORD => word = Some(value.into_owned()),
                DATABASE => database = value.into_owned(),
                _ => {}
            }
        }
        Some(Self {
            given,
            user,
            word,
            database,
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
        written(self.given.clone(), database, &[DATABASE]).into()
    }

    /// Runs `sql` in the database by `psql`, and returns, where it fails, the failure of `what`, the step that it was asked, whose fix opens with `correct`, what mends the step where `psql` refuses it, such as [`CORRECTED`].
    pub(super) fn ask(
        &self,
        root: &Path,
        (what, correct): (&str, &str),
        sql: &str,
    ) -> Result<(), Failure> {
        let (program, mut psql) = self.psql();
        inside(&mut psql, root);
        let said = psql
            .args(["--no-psqlrc", "--quiet", "--set", "ON_ERROR_STOP=1"])
            .args(["--command", sql])
            .current_dir(root)
            .stdin(Stdio::null())
            .output();
        let fix = format!(
            "{correct}; where `psql` cannot be run, install it, or leave `{VARIABLE}` unset, so that `verify` starts a server in Docker and runs its own"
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

    /// Returns `psql`, by the program that runs it, to be given its words: inside the server's container, where the socket signs the user in with no password; or on the `PATH`, by the database's address without the password, which it is given in its variables.
    fn psql(&self) -> (&'static str, Command) {
        let Some(container) = &self.container else {
            let mut bare = self.given.clone();
            // An address with no host has no password in its own parts, and cannot be given one.
            let _ = bare.set_password(None);
            let bare = written(bare, &self.database, &[DATABASE, PASSWORD]);
            let mut psql = Command::new("psql");
            psql.args(["--dbname", bare.as_str()]);
            if let Some(word) = &self.word {
                psql.env("PGPASSWORD", word);
            }
            return ("psql", psql);
        };
        let mut docker = Command::new("docker");
        docker.args(["exec", container, "psql"]);
        if let Some(user) = &self.user {
            docker.args(["--username", user]);
        }
        if !self.database.is_empty() {
            docker.args(["--dbname", &self.database]);
        }
        ("docker", docker)
    }
}

/// Returns `address` with `database` as its database, and without the options `left`. Each option that it keeps is written again from the value that sqlx reads, which reads the address's options as a form does, a `+` as a space; percent-encoded, so that libpq, which reads a `+` as itself, reads that value too.
fn written(mut address: Url, database: &str, left: &[&str]) -> Url {
    address.set_path(database);
    let kept: Vec<String> = address
        .query_pairs()
        .filter(|(key, _)| !left.contains(&key.as_ref()))
        .map(|(key, value)| {
            let [key, value] = [&key, &value].map(|text| utf8_percent_encode(text, WRITTEN));
            format!("{key}={value}")
        })
        .collect();
    let query = kept.join("&");
    address.set_query((!query.is_empty()).then_some(query.as_str()));
    address
}
