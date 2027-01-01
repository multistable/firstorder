// SPDX-License-Identifier: Apache-2.0
//! What `members.toml` says: the members, and the checks that a change to each owes; and the repository's checks, which read the whole repository, and which every change owes, whichever member it touches.

use std::path::{Path, PathBuf};

use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer};
use toml::Table;

use crate::reports::Report;

use crate::finding::Failure;
use crate::tool::{CORRECT, at_once, malformed, unreadable};

/// The file's name.
pub(crate) const FILE: &str = "members.toml";

/// The whole file.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Members {
    /// Each member by its name, in the file's order.
    #[serde(deserialize_with = "members")]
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
    /// The member above it in the file whose tests end before this one's begin, in a run of both. In a run without that one's, this one's begin with the others'.
    #[serde(default)]
    pub(crate) after: Option<String>,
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

/// Returns the members of `all` that `names` name, in the file's order, or why they are refused: no member has one of the names, or there is none, as where a list of members was lost on its way.
pub(crate) fn only(
    mut all: Vec<(String, Member)>,
    names: &[String],
) -> Result<Vec<(String, Member)>, String> {
    let listed: Vec<String> = all.iter().map(|(name, _)| format!("`{name}`")).collect();
    let listed = listed.join(", ");
    let is_none = |one: &&String| all.iter().all(|(name, _)| name != *one);
    if let Some(stray) = names.iter().find(is_none) {
        return Err(format!("`{stray}` is no member: the members are {listed}"));
    }
    if names.is_empty() {
        return Err(format!(
            "`--member` names no member, so nothing would be checked: the members are {listed}"
        ));
    }
    all.retain(|(name, _)| names.contains(name));
    Ok(all)
}

/// Does `work` for the checks of each kind of each of `members`, and returns what all came to, in that order: first those that run no test, of every member at once; and once all of these are done, those that run tests, at once too, but for a member whose `after` names another of them, whose tests are begun once that one's are done. So a test shares the machine with other tests alone.
pub(crate) fn in_turn<R: Send>(
    members: &[(String, Member)],
    work: impl Fn(&(String, Member), Kind) -> Vec<R> + Sync,
) -> Vec<R> {
    let lints = at_once(members, |one| work(one, Kind::Lint));
    // The tests of one turn are done one after another, and the turns at once.
    let mut turns: Vec<Vec<&(String, Member)>> = Vec::new();
    for one in members {
        let (_, of) = one;
        let before = |(name, _): &&(String, Member)| Some(name) == of.after.as_ref();
        match turns.iter_mut().find(|turn| turn.iter().any(before)) {
            Some(turn) => turn.push(one),
            None => turns.push(vec![one]),
        }
    }
    let run = |turn: &Vec<&(String, Member)>| -> Vec<R> {
        let tests = turn.iter().flat_map(|one| work(one, Kind::Test));
        tests.collect()
    };
    let tests = at_once(&turns, run);
    lints.into_iter().chain(tests).flatten().collect()
}

/// Returns the repository's checks, as a group named [`REPOSITORY`], or none where the file lists none.
pub(crate) fn repository(root: &Path) -> Result<Option<(String, Member)>, Failure> {
    let Members { repository, .. } = read(root)?;
    let check = repository.map_or_else(Vec::new, |repository| repository.check);
    let group = Member {
        holds: String::new(),
        publishes: Vec::new(),
        reads: Vec::new(),
        after: None,
        check,
    };
    Ok((!group.check.is_empty()).then(|| (REPOSITORY.to_owned(), group)))
}

/// Reads the members, in the file's order. An `after` that names no member above its own is refused, since its tests would begin with the others', and nothing would say so.
fn members<'de, D: Deserializer<'de>>(input: D) -> Result<Vec<(String, Member)>, D::Error> {
    let all: Vec<(String, Member)> = ordered(input)?;
    for (at, (name, member)) in all.iter().enumerate() {
        let above = |one: &String| all.iter().take(at).any(|(above, _)| above == one);
        if let Some(stray) = member.after.as_ref().filter(|one| !above(one)) {
            return Err(D::Error::custom(format!(
                "`{name}`: `after` names `{stray}`, which is no member above it"
            )));
        }
    }
    Ok(all)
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
