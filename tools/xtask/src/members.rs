// SPDX-License-Identifier: Apache-2.0
//! What `members.toml` says: the members, and the checks that a change to each owes; and the repository's checks, which read the whole repository, and which every change owes, whichever member it touches.

use std::path::{Path, PathBuf};

use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer};
use toml::Table;

use crate::reports::Report;

use crate::finding::Failure;
use crate::tool::{CORRECT, malformed, unreadable};

/// The file's name.
pub(crate) const FILE: &str = "members.toml";

/// The whole file.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Members {
    /// Each member by its name, in the file's order.
    #[serde(deserialize_with = "ordered")]
    member: Vec<(String, Member)>,
    /// The checks that read the whole repository.
    #[serde(default)]
    repository: Option<Repository>,
}

/// The checks that read the whole repository.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Repository {
    /// Each check by its name, in the order in which they run.
    #[serde(default, deserialize_with = "ordered")]
    check: Vec<(String, Check)>,
}

/// The name under which the repository's checks run, as a group of their own that no `--member` names.
pub(crate) const REPOSITORY: &str = "repository";

/// One member.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[expect(
    dead_code,
    reason = "a field that no command reads yet is still held to the file's form"
)]
pub(crate) struct Member {
    /// What it is.
    holds: String,
    /// The folders of it that other members may read.
    #[serde(default)]
    pub(crate) publishes: Vec<String>,
    /// The members that it reads.
    #[serde(default)]
    pub(crate) reads: Vec<String>,
    /// Each check by its name, in the order in which they run. A member may owe none yet.
    #[serde(default, deserialize_with = "ordered")]
    pub(crate) check: Vec<(String, Check)>,
}

/// One check: a command, and how to read what it says.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Check {
    /// The command, run from the repository's root with no shell: its words are parted by spaces alone.
    pub(crate) run: String,
    /// What it does.
    #[serde(default)]
    pub(crate) kind: Kind,
    /// The folder, from the root, that its tool names files from, where that is not the root: the package that `pnpm --dir` runs it in.
    #[serde(default)]
    pub(crate) at: Option<String>,
    /// The form of what it prints.
    pub(crate) report: Report,
    /// The seconds that it may run for, after which it is stopped, and is a finding. A check that names none runs for as long as it takes.
    pub(crate) limit: Option<u64>,
    /// The variable that it asks for, where no machine runs it unasked. A run in which it is not `yes` leaves the check out, and says so.
    #[serde(default)]
    pub(crate) asks: Option<String>,
    /// What to do about a finding for which the tool names no fix. `{code}` stands for the tool's own name of the rule.
    pub(crate) fix: String,
}

/// What a check does.
#[derive(Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Kind {
    /// It reads the code.
    #[default]
    Lint,
    /// It runs tests, which `--fast` leaves out.
    Test,
}

/// Returns the repository's root, which is the nearest folder that holds the file.
pub(crate) fn root() -> Result<PathBuf, String> {
    let here = std::env::current_dir().map_err(|error| error.to_string())?;
    let mut above = here.ancestors();
    let root = above.find(|folder| folder.join(FILE).is_file());
    let root = root.ok_or_else(|| format!("no folder from `{}` up holds `{FILE}`", here.display()));
    root.map(Path::to_owned)
}

/// Returns the failure of a tool that was built from another folder than the checkout that it would judge, whose rules may be others: one that shares `CARGO_TARGET_DIR`, or this one before it was moved, since cargo does not build again for a move. A repository that holds no such program is judged by any.
pub(crate) fn stray() -> Option<Failure> {
    let here = root().ok()?.join("tools/xtask");
    if !here.join("src/main.rs").is_file() {
        return None;
    }
    let built = Path::new(env!("CARGO_MANIFEST_DIR"));
    let [own, from] = [&*here, built].map(|folder| folder.canonicalize().ok());
    if own.is_some() && own == from {
        return None;
    }
    let shared = std::env::var_os("CARGO_TARGET_DIR").filter(|set| !set.is_empty());
    let (cause, fix) = if shared.is_some() {
        (
            "`CARGO_TARGET_DIR` is set, and another checkout may build there; or this one was moved",
            "unset `CARGO_TARGET_DIR`, and run it again; if the checkout was moved, run `cargo clean --package xtask` first",
        )
    } else {
        (
            "this checkout was moved, or renamed, since it was built",
            "run `cargo clean --package xtask`, and run it again",
        )
    };
    let what = format!(
        "this tool was built from `{}`, and judges no other folder: {cause}",
        built.display()
    );
    Some(Failure::new("xtask", &what, fix))
}

/// Returns what the file in `root` says, or the failure of one that cannot be read or is not of its form.
fn read(root: &Path) -> Result<Members, Failure> {
    let text =
        std::fs::read_to_string(root.join(FILE)).map_err(|error| unreadable(FILE, &error))?;
    toml::from_str(&text).map_err(|error| malformed(FILE, &error, CORRECT))
}

/// Returns the members that the file in `root` lists.
pub(crate) fn all(root: &Path) -> Result<Vec<(String, Member)>, Failure> {
    read(root).map(|read| read.member)
}

/// Returns the member of `all` that is named `one`, alone, or why it is refused: no member has the name.
pub(crate) fn only(
    mut all: Vec<(String, Member)>,
    one: &str,
) -> Result<Vec<(String, Member)>, String> {
    let names: Vec<String> = all.iter().map(|(name, _)| format!("`{name}`")).collect();
    all.retain(|(name, _)| name == one);
    if all.is_empty() {
        let names = names.join(", ");
        return Err(format!("`{one}` is no member: the members are {names}"));
    }
    Ok(all)
}

/// Returns the repository's checks, as a group named [`REPOSITORY`], or none where the file lists none.
pub(crate) fn repository(root: &Path) -> Result<Option<(String, Member)>, Failure> {
    let Members { repository, .. } = read(root)?;
    let check = repository.map_or_else(Vec::new, |repository| repository.check);
    let group = Member {
        holds: String::new(),
        publishes: Vec::new(),
        reads: Vec::new(),
        check,
    };
    Ok((!group.check.is_empty()).then(|| (REPOSITORY.to_owned(), group)))
}

/// Reads a table as the list of its entries, in the file's order.
fn ordered<'de, D: Deserializer<'de>, T: DeserializeOwned>(
    input: D,
) -> Result<Vec<(String, T)>, D::Error> {
    let entries = Table::deserialize(input)?.into_iter();
    entries
        .map(|(name, entry)| match entry.try_into() {
            Ok(read) => Ok((name, read)),
            Err(error) => Err(D::Error::custom(format!("`{name}`: {error}"))),
        })
        .collect()
}
