// SPDX-License-Identifier: Apache-2.0
//! The stored descriptions of the crates' queries, held to what sqlx's macros write now. A crate builds each of its checked queries against its description in its folder's `.sqlx/`, and never against a database (`.cargo/config.toml`), so a description that a migration has outdated builds as well as one that it has not. For each crate of the workspace whose folder holds `.sqlx/`, this makes a database of its own on the tests' server, runs in it the crate's migrations, those of its folder `migrations/`, builds the crate again with the macros describing each query against that database into a folder of the run's own, removes the database, and compares, file by file and byte for byte, what they wrote with what `.sqlx/` holds. It is what `cargo sqlx prepare --check` does, with no program of sqlx's but its macros; and a description that no query has, which that command lets pass, is a finding here.
//!
//! A crate whose migrations read settings that a run of them is told says so in its manifest, once, as the keys of `told` under `[package.metadata.migrations]`; each migration is then told, as the setting `firstorder.` and the key, the name of the role that its own session runs as, which may grant to itself, as `pg::migrate` tells a run the names that its caller gives. No SQL is read to find them, and a migration that reads a setting that its crate does not declare fails the run in its own words; the fix of every failed migration names both mends, the migration and the manifest's `told`.
//!
//! The server is the one that [`VARIABLE`] names, which `verify` gives the test checks of its member. Postgres's own `psql` makes the database and runs each migration: inside the server's container, by its socket, with no password, where `verify` started the server and names its container in [`CONTAINER`]; and else on the `PATH`, by the server's address, with its password in `psql`'s variables and never in its arguments.

mod server;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

use crate::checks::tree::there;
use crate::checks::workspace::{self, Crate};
use crate::finding::{Failure, Finding};
use crate::tool::{Scratch, inside, unheld, unreadable};

use server::{CORRECTED, Server};

pub(crate) use server::{CONTAINER, VARIABLE};

/// The folder of a crate that holds the descriptions of its queries.
const STORED: &str = ".sqlx";

/// The folder of a crate that holds its migrations, as `sqlx::migrate!` reads it.
const MIGRATIONS: &str = "migrations";

/// What each database that the check makes is named after, beside the run's process and the crate's place in the list.
const PREFIX: &str = "firstorder_described";

/// What a setting that a run of migrations is told opens with, before its key: pg's `TOLD`, for the run that this check makes by hand.
const TOLD: &str = "firstorder.";

/// The name of the findings.
const RULE: &str = "queries";

/// What a finding says of a description that the macros write otherwise.
const STALE: &str = "The description is not what sqlx's macros write of its query against the crate's migrations now.";

/// What a finding says of a description that the macros do not write.
const LEFT: &str = "No query of the crate is described by it.";

/// What a finding says of a description that the macros write and the crate lacks, before its name.
const LACKING: &str = "A query of the crate has no description here: sqlx's macros write";

/// What to do about a finding.
const FIX: &str = "Write the crate's descriptions again from a database that its migrations made, as `cargo xtask explain queries` says, and commit them.";

/// Returns a finding for each description of a crate's queries that is not what sqlx's macros write now.
pub(crate) fn check(root: &Path) -> Result<Vec<Finding>, Failure> {
    let crates = workspace::crates(root)?;
    let mut holding = Vec::new();
    for one in &crates {
        if is_folder(root, &format!("{}/{STORED}", one.folder))? {
            holding.push(one);
        }
    }
    if holding.is_empty() {
        return Ok(Vec::new());
    }
    let server = Server::read()?;
    let scratch = Scratch::new(root, RULE)
        .map_err(|error| unheld("a folder for the descriptions", &error))?;
    let mut findings = Vec::new();
    for (number, one) in (0_u32..).zip(holding) {
        let written = scratch.path().join(&one.name);
        let database = format!("{PREFIX}_{}_{number}", std::process::id());
        let described = described(root, &server, (one, &database), &written);
        // The database goes whether or not the crate could be described in it.
        let sql = format!("DROP DATABASE IF EXISTS {database}");
        let what = format!("remove the database `{database}`");
        let removed = server.ask(root, (&what, CORRECTED), &sql);
        described?;
        removed?;
        findings.extend(compared(root, one, &written)?);
    }
    Ok(findings)
}

/// Makes `database` on `server`, runs the migrations of `one` in it, and builds `one` again with sqlx's macros describing each of its queries against it into `written`.
fn described(
    root: &Path,
    server: &Server,
    (one, database): (&Crate, &str),
    written: &Path,
) -> Result<(), Failure> {
    let folder = format!("a folder for the descriptions of `{}`", one.name);
    fs::create_dir_all(written).map_err(|error| unheld(&folder, &error))?;
    let told = told(one)?;
    let sql = format!("CREATE DATABASE {database}");
    let what = format!("make the database `{database}`");
    server.ask(root, (&what, CORRECTED), &sql)?;
    // `psql` cannot say whether a migration failed for a setting that it was not told, so the fix of each says both mends.
    let correct = format!(
        "Correct the migration as `psql` says, and where it reads a setting `{TOLD}<key>`, declare its key in `told` under `[package.metadata.migrations]` in `{}/Cargo.toml`, so that the check tells it",
        one.folder
    );
    let folder = format!("{}/{MIGRATIONS}", one.folder);
    for (name, migration) in migrations(root, &folder)? {
        let what = format!("run the migration `{folder}/{name}`");
        server
            .on(database)
            .ask(root, (&what, &correct), &format!("{told}{migration}"))?;
    }
    // Nothing that the macros read is tracked but the migrations, so a crate that is built already would write nothing.
    cargo(root, &["clean", "--quiet", "--package", &one.name], &[])?;
    let check = [
        "check",
        "--quiet",
        "--locked",
        "--all-targets",
        "--package",
        &one.name,
    ];
    let address = server.address(database);
    let given = [
        ("SQLX_OFFLINE", "false"),
        ("SQLX_OFFLINE_DIR", &written.to_string_lossy()),
        ("DATABASE_URL", &address),
    ];
    cargo(root, &check, &given)
}

/// Returns what tells a migration of `one` each setting that its manifest says its migrations are told: for each key of `told` under `[package.metadata.migrations]`, in its order, a statement that sets `firstorder.` and the key, for the session, to the name of the role that the session runs as. A crate that declares none is told nothing.
fn told(one: &Crate) -> Result<String, Failure> {
    let manifest = format!("{}/Cargo.toml", one.folder);
    let unread = |what: &str| {
        let what = format!("`{manifest}` does not say what its migrations are told: {what}");
        let fix = "Under `[package.metadata.migrations]`, give `told` as a list of keys, each a lower-case letter, then lower-case letters, digits or underscores";
        Failure::new("xtask", &what, fix)
    };
    let read: toml::Table = one
        .manifest
        .parse()
        .map_err(|error: toml::de::Error| unread(error.message()))?;
    let declared = read
        .get("package")
        .and_then(|package| package.get("metadata"))
        .and_then(|metadata| metadata.get("migrations"))
        .and_then(|migrations| migrations.get("told"));
    let Some(declared) = declared else {
        return Ok(String::new());
    };
    let keys = declared
        .as_array()
        .ok_or_else(|| unread("`told` is no list"))?;
    let mut told = String::new();
    for given in keys {
        let key = given.as_str().filter(|key| {
            let mut letters = key.bytes();
            letters
                .next()
                .is_some_and(|first| first.is_ascii_lowercase())
                && letters.all(|letter| {
                    letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == b'_'
                })
        });
        let key = key.ok_or_else(|| unread(&format!("{given:?} is no key")))?;
        let _ = writeln!(
            told,
            "SELECT set_config('{TOLD}{key}', current_user, false);"
        );
    }
    Ok(told)
}

/// Whether the folder `path`, from the root, is there. One of which the machine cannot say is a failure, and never a crate without it.
fn is_folder(root: &Path, path: &str) -> Result<bool, Failure> {
    let there = there(&root.join(path), path)?;
    Ok(there.is_some_and(|there| there.is_dir()))
}

/// Returns the migrations of `folder`, a path from the root, by name, in the order of their versions as sqlx runs them: those that undo another left out. A crate without the folder has none.
fn migrations(root: &Path, folder: &str) -> Result<Vec<(String, String)>, Failure> {
    let unread = |error: io::Error| unreadable(folder, &error);
    if !is_folder(root, folder)? {
        return Ok(Vec::new());
    }
    let mut all = Vec::new();
    for entry in fs::read_dir(root.join(folder)).map_err(unread)? {
        let name = entry
            .map_err(unread)?
            .file_name()
            .to_string_lossy()
            .into_owned();
        let sql = Path::new(&name)
            .extension()
            .is_some_and(|extension| extension == "sql");
        if !sql || name.ends_with(".down.sql") {
            continue;
        }
        let file = format!("{folder}/{name}");
        let text =
            fs::read_to_string(root.join(&file)).map_err(|error| unreadable(&file, &error))?;
        let version = name
            .split('_')
            .next()
            .and_then(|digits| digits.parse::<i64>().ok());
        all.push((version, name, text));
    }
    all.sort();
    Ok(all
        .into_iter()
        .map(|(_, name, text)| (name, text))
        .collect())
}

/// Runs cargo with `words` and the variables `given`, and returns its failure where it fails.
fn cargo(root: &Path, words: &[&str], given: &[(&str, &str)]) -> Result<(), Failure> {
    let mut cargo = Command::new("cargo");
    inside(&mut cargo, root);
    let said = cargo
        .args(words)
        .envs(given.iter().copied())
        .current_dir(root)
        .output();
    let line = format!("cargo {}", words.join(" "));
    let fix = "Correct the query or the migration that the build names, as `cargo check` against a database that the crate's migrations made says";
    let said = said
        .map_err(|error| Failure::new("cargo", &format!("`{line}` cannot be run: {error}"), fix))?;
    if said.status.success() {
        return Ok(());
    }
    let printed = String::from_utf8_lossy(&said.stderr);
    let first = printed
        .lines()
        .find(|one| one.starts_with("error"))
        .unwrap_or_else(|| printed.trim());
    let what =
        format!("`{line}` against a database that the crate's migrations made failed: {first}");
    Err(Failure::new("cargo", &what, fix))
}

/// Returns a finding for each file of `one`'s `.sqlx/` that differs from what the macros wrote in `written`, that they did not write, and that they wrote and it lacks.
fn compared(root: &Path, one: &Crate, written: &Path) -> Result<Vec<Finding>, Failure> {
    let folder = format!("{}/{STORED}", one.folder);
    let stored = described_in(root, &folder)?;
    let written = written.strip_prefix(root).unwrap_or(written);
    let made = described_in(root, &written.to_string_lossy())?;
    let names: BTreeSet<&String> = stored.keys().chain(made.keys()).collect();
    let found = |path: String, message: String| Finding {
        path,
        line: 1,
        rule: RULE.to_owned(),
        message,
        fix: FIX.to_owned(),
    };
    let mut findings = Vec::new();
    for name in names {
        let path = format!("{folder}/{name}");
        let said = match (stored.get(name), made.get(name)) {
            (Some(kept), Some(new)) if kept != new => (path, STALE.to_owned()),
            (Some(_), None) => (path, LEFT.to_owned()),
            (None, Some(_)) => (folder.clone(), format!("{LACKING} `{name}` of it.")),
            (Some(_), Some(_)) | (None, None) => continue,
        };
        findings.push(found(said.0, said.1));
    }
    Ok(findings)
}

/// Returns each description that `folder`, a path from the root, holds, by its name, with its bytes.
fn described_in(root: &Path, folder: &str) -> Result<BTreeMap<String, Vec<u8>>, Failure> {
    let unread = |error: io::Error| unreadable(folder, &error);
    let mut all = BTreeMap::new();
    for entry in fs::read_dir(root.join(folder)).map_err(unread)? {
        let name = entry
            .map_err(unread)?
            .file_name()
            .to_string_lossy()
            .into_owned();
        let json = Path::new(&name)
            .extension()
            .is_some_and(|extension| extension == "json");
        if name.starts_with("query-") && json {
            let file = format!("{folder}/{name}");
            let bytes = fs::read(root.join(&file)).map_err(|error| unreadable(&file, &error))?;
            all.insert(name, bytes);
        }
    }
    Ok(all)
}
