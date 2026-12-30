// SPDX-License-Identifier: Apache-2.0
//! The map: `crates/map.toml` says the rows, the contexts and the layers, and what each may import. This holds to it the place, the name and the imports of each crate of the workspace, its tests' included: a layer's tests may import besides what the map names for them alone. A crate that is no member of the workspace is imported by none, and no `[patch]` or `[replace]` of the root manifest stands in for one.
//!
//! The frame is from <https://github.com/multistable/kinegraph> at 8b7b565e77aff84f8a2979ea6ede027cc06967e8, by The kinegraph Authors.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Error, ErrorKind};
use std::path::Path;

use serde::Deserialize;

use crate::checks::tree::there;
use crate::checks::workspace::{self, Crate, Part};
use crate::finding::{Failure, Finding, sentence};
use crate::tool::{malformed, unreadable};

/// The map's file, from the root.
pub(crate) const FILE: &str = "crates/map.toml";

/// What to do about a map that is not of its form. Each check that reads the map says it, so that one which does not parse is one failed tool to `verify`.
pub(crate) const CORRECT: &str = "correct the file, whose comments say its form";

/// The workspace's manifest, from the root.
const MANIFEST: &str = "Cargo.toml";

/// The row whose folder holds the contexts.
const CONTEXTS: &str = "contexts";

/// What the map says.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Map {
    /// The rows, from the top.
    rows: Vec<String>,
    /// The contexts, from the top.
    contexts: Vec<String>,
    /// The layers of a context, from the top.
    layers: Vec<String>,
    /// What it says of each row.
    row: BTreeMap<String, Row>,
    /// What it says of each context.
    context: BTreeMap<String, Context>,
    /// What it says of each layer.
    layer: BTreeMap<String, Layer>,
}

/// A row.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    /// What it is.
    #[serde(rename = "says")]
    _says: String,
    /// What its folder holds.
    holds: Holds,
    /// The rows that its crates may import.
    may_import: Vec<String>,
}

/// What a row's folder holds.
#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Holds {
    /// A folder for each crate.
    Crates,
    /// The row's one crate.
    Itself,
    /// A folder for each context, which holds the layers.
    Contexts,
}

/// A context.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Context {
    /// What it is.
    #[serde(rename = "says")]
    _says: String,
    /// The contexts that it may reach.
    may_import: Vec<String>,
}

/// A layer.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Layer {
    /// What it is.
    #[serde(rename = "says")]
    _says: String,
    /// The layers of its own context, the rows, and the single crates of a row, as `utils/pg`, that it may import.
    may_import: Vec<String>,
    /// The layers of its own context that its tests alone may import besides.
    #[serde(default)]
    tests_may_import: Vec<String>,
    /// The layers that it may import of a context that its own may reach.
    reaches: Vec<String>,
}

/// Where a crate stands.
enum Place<'a> {
    /// In a row, by its path there: `utils/pg`, or `wire` for a row that is one crate.
    Row(&'a str, &'a str),
    /// In a layer of a context.
    Layer(&'a str, &'a str),
}

/// Returns each fault of the workspace against the map, or, where the map is of its form and is wrong in itself, each fault of the map alone. One that is not of its form judges nothing, so it is a failure.
pub(crate) fn check(root: &Path) -> Result<Vec<Finding>, Failure> {
    let unread = |error: Error| {
        // A map that is gone is put back, which is a better fix than to see that it can be read.
        if error.kind() == ErrorKind::NotFound {
            let what = format!("`{FILE}` cannot be read: {error}");
            Failure::new("xtask", &what, "put the map back")
        } else {
            unreadable(FILE, &error)
        }
    };
    let text = std::fs::read_to_string(root.join(FILE)).map_err(unread)?;
    let map: Map = toml::from_str(&text).map_err(|error| malformed(FILE, &error, CORRECT))?;
    let wrong = |what: &str| {
        let fix = format!("correct `{FILE}`, whose comments say its form");
        finding(FILE, 1, "map", what, &fix)
    };
    let unknown: Vec<Finding> = map.unknown().iter().map(|what| wrong(what)).collect();
    if !unknown.is_empty() {
        return Ok(unknown);
    }
    let crates = workspace::crates(root)?;
    let members: BTreeSet<&str> = crates.iter().map(|one| one.folder.as_str()).collect();
    let mut found = swapped(root)?;
    found.extend(unlisted(root, &members)?);
    found.extend(crates.iter().flat_map(|one| map.faults(one, &members)));
    Ok(found)
}

/// Returns a finding for each crate below `crates/` that is no member of the workspace, `members`: no check builds it, tests it or holds it to the map, and cargo does not say so.
fn unlisted(root: &Path, members: &BTreeSet<&str>) -> Result<Vec<Finding>, Failure> {
    let mut folders = Vec::new();
    let mut unread = vec![root.join("crates")];
    while let Some(folder) = unread.pop() {
        let place = folder.strip_prefix(root).unwrap_or(&folder);
        let place = place.to_string_lossy().into_owned();
        let entries = match std::fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(unreadable(&place, &error)),
        };
        for entry in entries {
            let entry = entry.map_err(|error| unreadable(&place, &error))?;
            let path = entry.path();
            let name = entry.file_name();
            let shown = name.to_string_lossy();
            if name == "target" || shown.starts_with('.') {
                continue;
            }
            let held = there(&path, &format!("{place}/{shown}"))?;
            if held.is_some_and(|held| held.is_dir()) {
                unread.push(path);
            } else if name == "Cargo.toml" {
                folders.push(place.clone());
            }
        }
    }
    folders.sort();
    let strays = folders
        .into_iter()
        .filter(|folder| !members.contains(folder.as_str()))
        .map(|folder| {
            let what = "the crate is no member of the workspace, so no check builds it, tests it or holds it to the map";
            let fix = "add its folder to `members` of the root `Cargo.toml`, or take the crate away";
            finding(&format!("{folder}/Cargo.toml"), 1, "MAP-002", what, fix)
        });
    Ok(strays.collect())
}

/// Returns a finding for each table of the root manifest that puts another crate in the place of one.
fn swapped(root: &Path) -> Result<Vec<Finding>, Failure> {
    let manifest = std::fs::read_to_string(root.join(MANIFEST))
        .map_err(|error| unreadable(MANIFEST, &error))?;
    let tables = (1..).zip(manifest.lines()).filter_map(|(number, line)| {
        let name = line.strip_prefix('[')?.split([']', '.']).next()?;
        ["patch", "replace"]
            .contains(&name)
            .then_some((number, name))
    });
    let mut first: BTreeMap<&str, u32> = BTreeMap::new();
    for (number, name) in tables {
        first.entry(name).or_insert(number);
    }
    let found = first
        .into_iter()
        .map(|(name, number)| {
            let what = format!("`[{name}]` puts another crate in the place of one, which no check sees");
            let fix = "take it out, and depend on the release that holds the change, or make the crate a member";
            finding(MANIFEST, number, "MAP-001", &what, fix)
        });
    Ok(found.collect())
}

/// Returns a finding, with its words as full sentences.
fn finding(path: &str, line: u32, rule: &str, message: &str, fix: &str) -> Finding {
    Finding {
        path: path.to_owned(),
        line,
        rule: rule.to_owned(),
        message: sentence(message),
        fix: sentence(fix),
    }
}

impl Map {
    /// Returns what the map names and does not list, or lists and says nothing of.
    fn unknown(&self) -> Vec<String> {
        let mut faults = Vec::new();
        let mut same = |kind: &str, listed: &[String], said: Vec<&String>| {
            let lacks = |name: &&&String| !said.contains(*name);
            let more = |name: &&&String| !listed.contains(name);
            let silent = listed.iter().collect::<Vec<_>>();
            for name in silent.iter().filter(lacks) {
                faults.push(format!(
                    "the map lists the {kind} `{name}`, and says nothing of it"
                ));
            }
            for name in said.iter().filter(more) {
                faults.push(format!(
                    "the map says what the {kind} `{name}` is, and does not list it"
                ));
            }
        };
        same("row", &self.rows, self.row.keys().collect());
        same("context", &self.contexts, self.context.keys().collect());
        same("layer", &self.layers, self.layer.keys().collect());
        let row = |name: &String| self.row.contains_key(name);
        let layer = |name: &String| self.layer.contains_key(name);
        let single = |name: &String| {
            name.split_once('/')
                .is_some_and(|(of, _)| row(&of.to_owned()))
        };
        let mut named =
            |by: &String, names: &[String], known: &dyn Fn(&String) -> bool, is: &str| {
                for name in names.iter().filter(|name| !known(name)) {
                    faults.push(format!("`{by}` names `{name}`, {is}"));
                }
            };
        let context = |name: &String| self.context.contains_key(name);
        let any = |name: &String| layer(name) || row(name) || single(name);
        let unlisted = "which the map does not list";
        // `tests_may_import` takes layers alone: a row named there is listed, and still refused.
        let no_layer = "which is no layer of the map";
        for (by, of) in &self.row {
            named(by, &of.may_import, &row, unlisted);
        }
        for (by, of) in &self.context {
            named(by, &of.may_import, &context, unlisted);
        }
        for (by, of) in &self.layer {
            named(by, &of.may_import, &any, unlisted);
            named(by, &of.tests_may_import, &layer, no_layer);
            named(by, &of.reaches, &layer, unlisted);
        }
        let mut upward = |kind: &str, order: &[String], by: &String, names: &[String]| {
            let at = |name: &String| order.iter().position(|listed| listed == name);
            let above = names
                .iter()
                .filter(|name| *name != by && at(name) <= at(by));
            for name in above {
                faults.push(format!(
                    "the {kind} `{by}` may import `{name}`, which the map lists above it, and imports run downward"
                ));
            }
        };
        for (by, of) in &self.row {
            upward("row", &self.rows, by, &of.may_import);
        }
        for (by, of) in &self.context {
            upward("context", &self.contexts, by, &of.may_import);
        }
        faults
    }

    /// Returns the faults of one crate: its place, its name, and each import that the map refuses.
    fn faults(&self, one: &Crate, members: &BTreeSet<&str>) -> Vec<Finding> {
        let Crate { folder, name, .. } = one;
        let manifest = format!("{folder}/Cargo.toml");
        if let Some(tool) = folder
            .strip_prefix("tools/")
            .filter(|tool| !tool.contains('/'))
        {
            let named = (tool != name).then(|| misnamed(&manifest, one, tool));
            return named.into_iter().collect();
        }
        let Some(from) = self.place(folder) else {
            let what = "the crate stands at no place of the map";
            let fix = format!(
                "move it to the folder that `{FILE}` gives it: `crates/<row>/<crate>`, `crates/<row>` for a row that is one crate, or `crates/contexts/<context>/<layer>`"
            );
            return vec![finding(&manifest, 1, "MAP-002", what, &fix)];
        };
        let owed = owed(folder);
        let named = (owed != *name).then(|| misnamed(&manifest, one, &owed));
        let imports = one.imports.iter().filter_map(|import| {
            let why = match self.place(&import.folder) {
                // A crate's tests that import the crate itself, so that a feature of its own turns on for them, cross no place.
                _ if import.folder == *folder => return None,
                _ if !members.contains(import.folder.as_str()) => {
                    "it is no member of the workspace, so no check judges it".to_owned()
                }
                Some(to) => self.refused(&from, &to, import.part)?,
                None if import.folder.starts_with("tools/") => {
                    "a tool is no part of the program".to_owned()
                }
                // Its own place is the fault.
                None => return None,
            };
            let what = format!("the crate imports `{}`, and {why}", import.name);
            let fix = format!("take the import out, since {why}; or move the crate, or what it needs, to where the map lets the import run");
            Some(finding(&manifest, import.line, "MAP-001", &what, &fix))
        });
        named.into_iter().chain(imports).collect()
    }

    /// Returns the place of the crate in `folder`, or nothing where it stands at none.
    fn place<'a>(&self, folder: &'a str) -> Option<Place<'a>> {
        let path = folder.strip_prefix("crates/")?;
        let parts: Vec<&str> = path.split('/').collect();
        let holds = |row: &str| self.row.get(row).map(|row| row.holds);
        let listed = |context: &str, layer: &str| {
            self.context.contains_key(context) && self.layer.contains_key(layer)
        };
        match parts[..] {
            [CONTEXTS, context, layer] | [CONTEXTS, context, layer, _]
                if listed(context, layer) =>
            {
                Some(Place::Layer(context, layer))
            }
            [row] if holds(row) == Some(Holds::Itself) => Some(Place::Row(row, path)),
            [row, _] if holds(row) == Some(Holds::Crates) => Some(Place::Row(row, path)),
            _ => None,
        }
    }

    /// Returns why the map refuses that `part` of `from` imports `to`, or nothing where it allows it.
    fn refused(&self, from: &Place<'_>, to: &Place<'_>, part: Part) -> Option<String> {
        let tests = part == Part::Tests;
        let names = |list: &[String], name: &str| list.iter().any(|listed| listed == name);
        let row = |row: &str, to: &str| {
            let may = self.row.get(row).map_or(&[][..], |row| &row.may_import);
            (!names(may, to)).then(|| format!("the row `{row}` may import {}", said(may)))
        };
        match (from, to) {
            (Place::Row(from, _), Place::Row(to, _)) => row(from, to),
            (Place::Row(from, _), Place::Layer(_, _)) => row(from, CONTEXTS),
            (Place::Layer(_, layer), Place::Row(to, path)) => {
                let may = &self.layer.get(*layer)?.may_import;
                let alone = !names(may, to) && !names(may, path);
                let of = || format!("the layer `{layer}` may import {}", said(may));
                alone.then(of).or_else(|| row(CONTEXTS, to))
            }
            (Place::Layer(context, layer), Place::Layer(same, to)) if context == same => {
                let Layer {
                    may_import: may,
                    tests_may_import: more,
                    ..
                } = self.layer.get(*layer)?;
                if names(may, to) || (tests && names(more, to)) {
                    None
                } else if names(more, to) {
                    Some(format!(
                        "the tests of the layer `{layer}` alone may import `{to}`, under `[dev-dependencies]`"
                    ))
                } else if tests && !more.is_empty() {
                    // A layer that both lists name, or that one names twice, is said once.
                    let mut all: Vec<String> = Vec::new();
                    for name in may.iter().chain(more) {
                        if !names(&all, name) {
                            all.push(name.clone());
                        }
                    }
                    Some(format!(
                        "the tests of the layer `{layer}` may import {}",
                        said(&all)
                    ))
                } else {
                    Some(format!("the layer `{layer}` may import {}", said(may)))
                }
            }
            (Place::Layer(context, layer), Place::Layer(other, to)) => {
                let may = &self.context.get(*context)?.may_import;
                if !names(may, other) {
                    return Some(format!("the context `{context}` may reach {}", said(may)));
                }
                let reaches = &self.layer.get(*layer)?.reaches;
                let of = || {
                    format!(
                        "of another context, the layer `{layer}` may import {}",
                        said(reaches)
                    )
                };
                (!names(reaches, to)).then(of)
            }
        }
    }
}

/// Returns a list of names, in words.
fn said(names: &[String]) -> String {
    if names.is_empty() {
        "nothing".to_owned()
    } else {
        format!("`{}` alone", names.join("`, `"))
    }
}

/// Returns the name that the package in `folder` owes: the program's is `firstorder`, and any other `firstorder-` and the words of its place, without the row.
fn owed(folder: &str) -> String {
    if folder == "crates/hosts/firstorder" {
        return "firstorder".to_owned();
    }
    let path = folder.trim_start_matches("crates/");
    let words = path.split_once('/').map_or(path, |(_, words)| words);
    format!("firstorder-{}", words.replace('/', "-"))
}

/// Returns the finding of a package that has another name than its folder gives it.
fn misnamed(manifest: &str, one: &Crate, owed: &str) -> Finding {
    let what = format!(
        "the package is named `{}`, and its folder names it `{owed}`",
        one.name
    );
    let fix = format!("name it `{owed}`, or move it to the folder that its name is of");
    finding(manifest, one.named_at, "MAP-002", &what, &fix)
}
