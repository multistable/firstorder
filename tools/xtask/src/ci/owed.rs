// SPDX-License-Identifier: Apache-2.0
//! What a change reaches, and so what it owes beside the checks that run no test, which every change owes. A pull request's plan reads this answer ([`super::plan`]).
//!
//! Each changed path is of one kind or more ([`Kind`]). A path that the door holds owes everything, and so does a change that reaches a crate whose folder the door holds. A file of a crate's folder owes that crate's tests, and so does a file that a crate names by a literal `include_str!` or `include_bytes!`; a change to the workspace's lock owes the tests of each crate whose locked dependencies it moves; and a change to a crate's manifest owes every crate's tests, since cargo unifies the features of the dependencies over the whole build. A crate's tests are owed with those of every crate that imports it for its code, to any depth, and of every crate whose tests import one of those. A file of a member's folder owes that member's checks, and a path that a member publishes owes the checks of each member that reads it. A member whose folder holds crates owes the tests of its crates alone: it is owed where one of them is owed, however that came, and else owes nothing beside the checks that run no test. A member whose check runs a part of a crate's tests, by a filter of its own that names the crate, is owed beside it wherever that crate's tests are, so that all of them run: `terraform` is, which runs the tool's tests of the modules' checks. A path of no kind owes no member's checks and no crate's tests. A change of nothing owes everything, as the plan has it.
//!
//! What this does not see is found by `main`'s whole run, one merge later: a file that a crate reads while it is built or while it runs, and a file that a crate names in any other way than by a literal `include_str!` or `include_bytes!`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

use super::within;
use crate::checks::workspace::{self, Crate, Part};
use crate::finding::Failure;
use crate::members::{self, Member};
use crate::{hook, tool, verify};

/// The workspace's lock, from the root.
const LOCK: &str = "Cargo.lock";

/// The name of a crate's manifest, in its folder.
const MANIFEST: &str = "Cargo.toml";

/// The macros whose literal names a file that a crate is built with.
const INCLUDES: [&str; 2] = ["include_str!", "include_bytes!"];

/// What a changed path is. A path can be more than one, as a file that a crate includes and that a member publishes; a path that is none owes no member's checks and no crate's tests.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Kind {
    /// A path that the door holds: it owes everything.
    Held,
    /// A file of the crate in this folder: it owes that crate's tests.
    Crate(String),
    /// A file that the crate in this folder names by a literal include: it owes that crate's tests.
    Included(String),
    /// The workspace's lock: it owes the tests of each crate whose locked dependencies the change moves.
    Lock,
    /// The manifest of a crate: it owes every crate's tests, from each member that runs a part of them, since cargo unifies the features of the dependencies over the whole build, so that one manifest can change what any crate is built with.
    Manifest,
    /// A file of this member's folder: it owes that member's checks.
    Member(String),
    /// A path that this member publishes: it owes the checks of each member that reads it.
    Published(String),
}

/// What a change is read against: the door's held paths, the members, the crates, and what the crates include.
pub(crate) struct Given<'a> {
    /// The paths that the door holds, from the root.
    pub(crate) held: &'a [String],
    /// The members, by their names, which are their folders.
    pub(crate) members: &'a [(String, Member)],
    /// The crates of the workspace.
    pub(crate) crates: &'a [Crate],
    /// Each file that a crate names by a literal include outside its own folder, with that crate's folder.
    pub(crate) included: &'a [(String, String)],
    /// The folders of the crates whose locked dependencies the change moves.
    pub(crate) locked: &'a BTreeSet<String>,
}

/// What a change owes beside the checks that run no test.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Owed {
    /// Every check, run whole.
    Everything,
    /// The checks of these members, with the tests of these crates alone.
    Some {
        /// The members whose checks are owed, by their names.
        members: BTreeSet<String>,
        /// The crates whose tests are owed, by their packages' names.
        crates: BTreeSet<String>,
    },
}

impl Owed {
    /// Returns what it owes as `ci owed` prints it: `whole=`, `members=` and `crates=`, one line each.
    pub(crate) fn print(&self) -> String {
        let (whole, members, crates) = match self {
            Self::Everything => ("yes", String::new(), String::new()),
            Self::Some { members, crates } => {
                let joined = |all: &BTreeSet<String>| {
                    all.iter().map(String::as_str).collect::<Vec<_>>().join(" ")
                };
                ("no", joined(members), joined(crates))
            }
        };
        format!("whole={whole}\nmembers={members}\ncrates={crates}\n")
    }
}

/// Returns what the change between `base` and `head` owes, read from the checkout at `root`, which is the head's.
pub(crate) fn of(root: &Path, base: &str, head: &str) -> Result<Owed, Failure> {
    let changed = super::plan::files(root, base, head)?;
    let judging = hook::held(root).map_err(|why| Failure::new("xtask", &why, "mend it"))?;
    let members = members::chosen(root, None)
        .map_err(|why| Failure::new("xtask", &why, "mend `members.toml`"))?;
    let crates = workspace::crates(root)?;
    let included = includes(root, &crates)?;
    let locked = if changed.iter().any(|file| file == LOCK) {
        let fails = |why: String| {
            Failure::new(
                "git",
                &why,
                "fetch every commit of the change and of its base",
            )
        };
        let since = tool::git(root, &["merge-base", base, head]).map_err(fails)?;
        let since = String::from_utf8_lossy(&since).trim().to_owned();
        let text = |commit: &str| {
            let shown = tool::git(root, &["show", &format!("{commit}:{LOCK}")]);
            shown
                .ok()
                .map(|text| String::from_utf8_lossy(&text).into_owned())
        };
        locked(text(&since).as_deref(), text(head).as_deref(), &crates).map_err(|why| {
            Failure::new(
                "cargo",
                &why,
                "run `cargo metadata --locked`, and commit the lock that it keeps",
            )
        })?
    } else {
        BTreeSet::new()
    };
    let given = Given {
        held: &judging,
        members: &members,
        crates: &crates,
        included: &included,
        locked: &locked,
    };
    Ok(owed(&changed, &given))
}

/// Returns what the paths `changed` owe.
pub(crate) fn owed(changed: &[String], given: &Given) -> Owed {
    if changed.is_empty() {
        return Owed::Everything;
    }
    let (mut touched, mut members) = (BTreeSet::new(), BTreeSet::new());
    let mut every = false;
    for kind in changed.iter().flat_map(|path| kinds(path, given)) {
        match kind {
            Kind::Held => return Owed::Everything,
            Kind::Crate(folder) | Kind::Included(folder) => {
                touched.insert(folder);
            }
            Kind::Lock => touched.extend(given.locked.iter().cloned()),
            Kind::Manifest => every = true,
            Kind::Member(name) => {
                members.insert(name);
            }
            Kind::Published(name) => {
                let readers = given
                    .members
                    .iter()
                    .filter(|(_, member)| member.reads.contains(&name));
                members.extend(readers.map(|(reader, _)| reader.clone()));
            }
        }
    }
    let reached = dependants(&touched, given.crates);
    // A crate that the door holds, reached by the lock or by what it includes, owes everything, as a change to its own files does.
    let held = |folder: &String| given.held.iter().any(|held| within(folder, held));
    if reached.iter().any(held) {
        return Owed::Everything;
    }
    // A manifest's change owes every crate's tests, the tool's among them. A run of the member that holds the crates gives all of them but the tool's tests of the modules' checks, whose member is owed below.
    let crates: Vec<&Crate> = given
        .crates
        .iter()
        .filter(|one| every || reached.contains(&one.folder))
        .collect();
    // A member that holds crates is owed by its crates alone.
    let holds = |name: &str, crates: &[&Crate]| crates.iter().any(|one| within(&one.folder, name));
    let all: Vec<&Crate> = given.crates.iter().collect();
    members.retain(|name| !holds(name, &all));
    let holding = given
        .members
        .iter()
        .filter(|(name, _)| holds(name, &crates));
    members.extend(holding.map(|(name, _)| name.clone()));
    // A check whose own filter names a crate runs the part of its tests that the checks of the member that holds the crates leave out.
    let runs_a_part = |member: &Member| {
        let own = member.check.iter();
        let mut own = own.filter_map(|(_, check)| verify::filter(&check.run));
        let names = |own: &str, one: &Crate| own.starts_with(&format!("package(={})", one.name));
        own.any(|own| crates.iter().any(|one| names(own, one)))
    };
    let beside = given.members.iter().filter(|(_, one)| runs_a_part(one));
    members.extend(beside.map(|(name, _)| name.clone()));
    Owed::Some {
        members,
        crates: crates.iter().map(|one| one.name.clone()).collect(),
    }
}

/// Returns each kind of `path`.
pub(crate) fn kinds(path: &str, given: &Given) -> BTreeSet<Kind> {
    let mut kinds = BTreeSet::new();
    if given.held.iter().any(|held| within(path, held)) {
        kinds.insert(Kind::Held);
    }
    // A crate's folder may hold another's, and a file is the nearest one's.
    let holding = given.crates.iter().filter(|one| within(path, &one.folder));
    if let Some(one) = holding.max_by_key(|one| one.folder.len()) {
        kinds.insert(Kind::Crate(one.folder.clone()));
    }
    let including = given.included.iter().filter(|(file, _)| file == path);
    kinds.extend(including.map(|(_, folder)| Kind::Included(folder.clone())));
    if path == LOCK {
        kinds.insert(Kind::Lock);
    }
    let manifest = |one: &Crate| Path::new(&one.folder).join(MANIFEST) == Path::new(path);
    if given.crates.iter().any(manifest) {
        kinds.insert(Kind::Manifest);
    }
    for (name, member) in given.members {
        if within(path, name) {
            kinds.insert(Kind::Member(name.clone()));
        }
        if member
            .publishes
            .iter()
            .any(|published| within(path, published))
        {
            kinds.insert(Kind::Published(name.clone()));
        }
    }
    kinds
}

/// Returns the folders of the crates `touched`, of every crate that imports one of them for its code, to any depth, and of every crate whose tests import one of those. A crate whose tests alone import another is not imported by what imports it, so the search goes no further through it.
pub(crate) fn dependants(touched: &BTreeSet<String>, crates: &[Crate]) -> BTreeSet<String> {
    let imports = |one: &Crate, part: Part, of: &BTreeSet<String>| {
        one.imports
            .iter()
            .any(|import| import.part == part && of.contains(&import.folder))
    };
    let mut reached = touched.clone();
    while let Some(one) = crates
        .iter()
        .find(|one| !reached.contains(&one.folder) && imports(one, Part::Code, &reached))
    {
        reached.insert(one.folder.clone());
    }
    let tested = crates
        .iter()
        .filter(|one| imports(one, Part::Tests, &reached));
    let tested: Vec<String> = tested.map(|one| one.folder.clone()).collect();
    reached.extend(tested);
    reached
}

/// Returns each file that a crate names by a literal include outside its own folder, with that crate's folder, read from the files that git lists.
fn includes(root: &Path, crates: &[Crate]) -> Result<Vec<(String, String)>, Failure> {
    let listed = crate::checks::tree::files(root, &["*.rs"])?;
    let mut all = Vec::new();
    for file in &listed.files {
        let holding = crates.iter().filter(|one| within(file, &one.folder));
        let Some(one) = holding.max_by_key(|one| one.folder.len()) else {
            continue;
        };
        let text = std::fs::read_to_string(root.join(file)).map_err(|error| {
            let what = format!("`{file}` cannot be read: {error}");
            Failure::new("xtask", &what, "see that the checkout can be read")
        })?;
        let outside = included(file, &text)
            .into_iter()
            .filter(|path| !within(path, &one.folder));
        all.extend(outside.map(|path| (path, one.folder.clone())));
    }
    Ok(all)
}

/// Returns the path from the root of each file that the code `text` of the file `file` names by a literal include. A name that is no plain literal, or that leaves the root, is not read.
pub(crate) fn included(file: &str, text: &str) -> Vec<String> {
    let folder = Path::new(file).parent().unwrap_or_else(|| Path::new(""));
    let mut all = Vec::new();
    for include in INCLUDES {
        // Each part after the first follows one use of the macro.
        for after in text.split(include).skip(1) {
            let Some(rest) = after.trim_start().strip_prefix('(').map(str::trim_start) else {
                continue;
            };
            let Some((literal, _)) = rest.strip_prefix('"').and_then(|rest| rest.split_once('"'))
            else {
                continue;
            };
            if literal.contains('\\') {
                continue;
            }
            if let Some(path) = resolved(&folder.join(literal)) {
                all.push(path);
            }
        }
    }
    all
}

/// Returns `path` with each `.` and `..` resolved, as text from the root, or none where it leaves the root or is no text.
fn resolved(path: &Path) -> Option<String> {
    let mut whole = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => {
                if !whole.pop() {
                    return None;
                }
            }
            Component::Normal(name) => whole.push(name),
            Component::CurDir | Component::RootDir | Component::Prefix(_) => {}
        }
    }
    whole.to_str().map(str::to_owned)
}

/// The workspace's lock, as far as this reads it.
#[derive(Deserialize)]
struct Lock {
    /// Each package that it locks.
    #[serde(default)]
    package: Vec<Locked>,
}

/// One package of the lock.
#[derive(Deserialize, PartialEq, Eq)]
struct Locked {
    /// Its name.
    name: String,
    /// Its version.
    version: String,
    /// Where it comes from, which a crate of the workspace has none of.
    source: Option<String>,
    /// The hash of what was fetched.
    checksum: Option<String>,
    /// What it imports, each by its name, then its version and source where the name alone is not enough.
    #[serde(default)]
    dependencies: Vec<String>,
}

/// Returns the folders of the crates whose locked dependencies move from the lock `base` to the lock `head`: each package that is not locked alike in both, and each that imports one of those, to any depth. A lock that is not there locks nothing.
pub(crate) fn locked(
    base: Option<&str>,
    head: Option<&str>,
    crates: &[Crate],
) -> Result<BTreeSet<String>, String> {
    let read = |text: Option<&str>| -> Result<Vec<Locked>, String> {
        let text = text.unwrap_or_default();
        let lock: Lock = toml::from_str(text).map_err(|error| format!("`{LOCK}`: {error}"))?;
        Ok(lock.package)
    };
    let (base, head) = (read(base)?, read(head)?);
    let unlike = |one: &Locked, other: &[Locked]| !other.contains(one);
    let moved = base.iter().filter(|one| unlike(one, &head));
    let moved = moved.chain(head.iter().filter(|one| unlike(one, &base)));
    let mut reached: BTreeSet<&str> = moved.map(|one| one.name.as_str()).collect();
    // Who imports each name, in either lock: a name stands for each of its versions.
    let mut importers: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for one in base.iter().chain(&head) {
        for import in &one.dependencies {
            let name = import.split(' ').next().unwrap_or_default();
            importers.entry(name).or_default().insert(&one.name);
        }
    }
    let mut next: Vec<&str> = reached.iter().copied().collect();
    while let Some(name) = next.pop() {
        for importer in importers.get(name).into_iter().flatten() {
            if reached.insert(importer) {
                next.push(importer);
            }
        }
    }
    let ours = crates
        .iter()
        .filter(|one| reached.contains(one.name.as_str()));
    Ok(ours.map(|one| one.folder.clone()).collect())
}

#[cfg(test)]
mod tests;
