// SPDX-License-Identifier: Apache-2.0
//! The guides, which an agent reads before it works: the hubs (each `AGENTS.md`), the skills and their references, the patterns and the rule cards. `cargo xtask guides` holds them to `tools/xtask/guides.toml` and to the tree, and `cargo xtask gen` writes each hub's generated lines.
//!
//! | Id | What it holds |
//! |---|---|
//! | `GUIDE-001` | every link of a guide, or of a Markdown file at the root, leads to a file or folder that git holds, inside the repository; every rule id that a guide names is a rule of `rules.toml`, and every design rule's one that the design system's index lists; every hub is reached from the root's by links ([`links`]) |
//! | `GUIDE-002` | each hub within its class's lines and tokens, a hub that the change grew `headroom` percent under them, and the hubs from the root down to each within `chain` tokens ([`budget`]) |
//! | `GUIDE-003` | each folder that owes a hub has one; a hub's sections are those of the settings, in their order, under no title of the first level; a section once at most; `## Language` in each owed hub; no raw HTML but the map's marks; the first line and the map as `gen` writes them ([`shape`], [`hubs`]) |
//! | `GUIDE-004` | a skill's front matter names its folder and says what it is for; the sizes of an index, a reference, a pattern and a card; each reference linked from its index; no raw HTML ([`skills`]) |
//! | `GUIDE-009` | no `CLAUDE.md` beside a hub ([`shape`]) |
//!
//! The idea and the ids are those of the guides' stage of <https://github.com/multistable/ordy> at decee970da9a4dbe318b07f5bfa0e2aabfc1d071, by The ordy Authors.

mod budget;
mod commands;
mod hubs;
mod links;
mod markdown;
mod shape;
mod skills;
mod words;

use std::path::Path;

use serde::Deserialize;

use crate::checks::tree;
use crate::finding::{Failure, Finding};
use crate::tool::unreadable;

pub(crate) use hubs::write;

/// The settings, from the root.
const SETTINGS: &str = "tools/xtask/guides.toml";

/// The name of a hub.
const HUB: &str = "AGENTS.md";

/// What the guides are held to.
#[derive(Deserialize)]
struct Settings {
    /// The budgets.
    budget: Budget,
    /// Which folders owe a hub, and what a hub holds.
    hubs: Hubs,
}

/// The budgets.
#[derive(Deserialize)]
struct Budget {
    /// The root's hub.
    root: Allowance,
    /// A hub that carries `## Language`.
    language: Allowance,
    /// Any other hub.
    hub: Allowance,
    /// How many percent under its allowance a hub that the change grew ends.
    headroom: usize,
    /// The most tokens of the hubs from the root down to one.
    chain: usize,
    /// The most lines of a skill's index.
    index: usize,
    /// The most lines of a skill's reference.
    reference: usize,
    /// The most lines of a pattern.
    pattern: usize,
    /// The most lines of a rule card.
    card: usize,
}

/// A hub's allowance.
#[derive(Deserialize, Clone, Copy)]
struct Allowance {
    /// The most lines.
    lines: usize,
    /// The most tokens.
    tokens: usize,
}

/// Which folders owe a hub, and what a hub holds.
#[derive(Deserialize)]
struct Hubs {
    /// The folders that owe a hub.
    owed: Vec<String>,
    /// The sections a hub may have, in order.
    sections: Vec<String>,
}

/// What a guide is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// A hub, `AGENTS.md`.
    Hub,
    /// A skill's index, `.agents/skills/<name>/SKILL.md`.
    Index,
    /// A skill's reference, under its `references/`.
    Reference,
    /// A pattern, under `.agents/patterns/`.
    Pattern,
    /// A rule card, under `.claude/rules/`.
    Card,
    /// Another Markdown file at the root, whose links are held alone.
    Top,
    /// A page of `docs/`, whose links and words are held.
    Page,
}

/// One guide.
struct Guide {
    /// Its path from the root.
    path: String,
    /// What it holds.
    text: String,
    /// What it is.
    kind: Kind,
}

/// The tree as the checks read it: the files that git holds, the guides among them, and the settings.
struct Tree {
    /// The files that git holds.
    files: Vec<String>,
    /// The guides.
    guides: Vec<Guide>,
    /// The settings.
    settings: Settings,
}

impl Tree {
    /// Reads the tree at `root`.
    fn read(root: &Path) -> Result<Self, Failure> {
        let text = std::fs::read_to_string(root.join(SETTINGS))
            .map_err(|error| unreadable(SETTINGS, &error))?;
        let settings = toml::from_str(&text).map_err(|error| malformed(SETTINGS, &error))?;
        let files = tree::files(root, &[])?.files;
        let mut guides = Vec::new();
        for path in &files {
            let Some(kind) = kind(path) else { continue };
            let text = std::fs::read_to_string(root.join(path))
                .map_err(|error| unreadable(path, &error))?;
            guides.push(Guide {
                path: path.clone(),
                text,
                kind,
            });
        }
        Ok(Self {
            files,
            guides,
            settings,
        })
    }

    /// Whether git holds the file `path`.
    fn holds(&self, path: &str) -> bool {
        self.files.iter().any(|file| file == path)
    }

    /// Whether git holds a file under the folder `path`, or the whole tree where it is `.`.
    fn folder(&self, path: &str) -> bool {
        path == "."
            || self
                .files
                .iter()
                .any(|file| file.starts_with(&format!("{path}/")))
    }

    /// The hubs.
    fn hubs(&self) -> impl Iterator<Item = &Guide> {
        self.guides.iter().filter(|guide| guide.kind == Kind::Hub)
    }

    /// Whether the folder `folder` has a hub.
    fn has_hub(&self, folder: &str) -> bool {
        self.holds(&hub_of(folder))
    }
}

/// Returns what the file at `path` is, where it is a guide.
fn kind(path: &str) -> Option<Kind> {
    let parts: Vec<&str> = path.split('/').collect();
    match parts.as_slice() {
        [.., HUB] => Some(Kind::Hub),
        [".agents", "skills", _, "SKILL.md"] => Some(Kind::Index),
        [".agents", "skills", _, "references", name] if is_markdown(name) => Some(Kind::Reference),
        [".agents", "patterns", name] if is_markdown(name) => Some(Kind::Pattern),
        [".claude", "rules", name] if is_markdown(name) => Some(Kind::Card),
        [name] if is_markdown(name) => Some(Kind::Top),
        ["docs", .., name] if is_markdown(name) => Some(Kind::Page),
        _ => None,
    }
}

/// Whether the file `name` is Markdown, by its extension.
fn is_markdown(name: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
}

/// Returns the folder of the hub at `path`: `.` for the root's.
fn folder_of(path: &str) -> String {
    path.rsplit_once('/')
        .map_or_else(|| ".".to_owned(), |(folder, _)| folder.to_owned())
}

/// Returns the path of the hub of `folder`.
fn hub_of(folder: &str) -> String {
    if folder == "." {
        HUB.to_owned()
    } else {
        format!("{folder}/{HUB}")
    }
}

/// Returns the failure of the file `path`, which was read, and is not of the form that the guides' checks read, as the parser's `error` says.
fn malformed(path: &str, error: &toml::de::Error) -> Failure {
    let what = format!("`{path}` is not of its form: {error}");
    Failure::new("xtask", &what, "correct the file")
}

/// Returns a finding of `rule` at `path`'s `line`.
fn finding(rule: &str, path: &str, line: u32, message: &str, fix: &str) -> Finding {
    Finding {
        path: path.to_owned(),
        line,
        rule: rule.to_owned(),
        message: message.to_owned(),
        fix: fix.to_owned(),
    }
}

/// Returns a finding for each way in which a guide breaks a rule of guides, and why the quoted lines of the program were not judged, where its reader failed: what was read without it is reported as it is.
pub(crate) fn check(root: &Path) -> Result<(Vec<Finding>, Option<Failure>), Failure> {
    let tree = Tree::read(root)?;
    let mut found = links::check(root, &tree)?;
    found.extend(budget::check(root, &tree));
    found.extend(shape::check(root, &tree)?);
    found.extend(skills::check(&tree));
    let (quoted, failed) = commands::check(root, &tree);
    found.extend(quoted);
    found.extend(words::check(root, &tree)?);
    Ok((found, failed))
}
