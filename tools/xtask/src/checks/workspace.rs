// SPDX-License-Identifier: Apache-2.0
//! The crates of the workspace, as cargo says them.

use std::path::Path;
use std::process::Command;

use serde_json::Value;

use crate::finding::Failure;
use crate::tool::inside;

/// A crate of the workspace.
pub(crate) struct Crate {
    /// Its folder, from the root.
    pub(crate) folder: String,
    /// Its package's name.
    pub(crate) name: String,
    /// The line of its manifest that names it.
    pub(crate) named_at: u32,
    /// Its manifest's text.
    pub(crate) manifest: String,
    /// What it imports by a path, for its code, its build and its tests.
    pub(crate) imports: Vec<Import>,
}

/// One import of a crate by another.
pub(crate) struct Import {
    /// The folder of the crate that is imported, from the root.
    pub(crate) folder: String,
    /// The name that the manifest gives it.
    pub(crate) name: String,
    /// The line of the manifest that names it.
    pub(crate) line: u32,
    /// The part of the crate that names it.
    pub(crate) part: Part,
}

/// The part of a crate that names an import.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    /// Its code or its build, whether or not its tests name it as well.
    Code,
    /// Its tests alone: each line that names it stands under `[dev-dependencies]`.
    Tests,
}

/// Returns each crate of the workspace, by its folder.
pub(crate) fn crates(root: &Path) -> Result<Vec<Crate>, Failure> {
    let fails = |what: &str| {
        let fix = "run `cargo metadata --no-deps --locked`, and correct what it says";
        Failure::new(
            "cargo",
            &format!("the crates cannot be listed: {what}"),
            fix,
        )
    };
    let words = ["metadata", "--format-version", "1", "--no-deps", "--locked"];
    let mut cargo = Command::new("cargo");
    inside(&mut cargo, root);
    let said = cargo.args(words).current_dir(root).output();
    let said = said.map_err(|error| fails(&error.to_string()))?;
    if !said.status.success() {
        return Err(fails(String::from_utf8_lossy(&said.stderr).trim()));
    }
    let said: Value =
        serde_json::from_slice(&said.stdout).map_err(|error| fails(&error.to_string()))?;
    // Cargo says the root with its links followed, and so each path below it.
    let of = |key: &str| said.get(key).cloned().unwrap_or_default();
    let top = of("workspace_root").as_str().unwrap_or_default().to_owned();
    let below = |path: &str| {
        let path = path.strip_prefix(&top).unwrap_or(path);
        path.trim_start_matches('/').to_owned()
    };
    let packages = of("packages");
    let packages = packages.as_array().into_iter().flatten();
    let mut all: Vec<Crate> = packages
        .map(|package| {
            let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
            let path = below(&text(&package["manifest_path"]));
            let manifest = std::fs::read_to_string(root.join(&path)).unwrap_or_default();
            let name = text(&package["name"]);
            let dependencies = package["dependencies"].as_array().into_iter().flatten();
            let imports = dependencies.filter_map(|one| {
                let named = one["rename"].as_str().or_else(|| one["name"].as_str())?;
                Some(Import {
                    folder: below(one["path"].as_str()?),
                    name: named.to_owned(),
                    line: line(&manifest, "dependencies]", named),
                    part: match one["kind"].as_str() {
                        Some("dev") => Part::Tests,
                        _ => Part::Code,
                    },
                })
            });
            Crate {
                folder: path.trim_end_matches("/Cargo.toml").to_owned(),
                imports: {
                    // A crate that is both a dependency and a dev-dependency is one import, at its first line, and the code's.
                    let mut imports: Vec<Import> = imports.collect();
                    imports.sort_by(|a, b| (&a.folder, a.line).cmp(&(&b.folder, b.line)));
                    imports.dedup_by(|b, a| {
                        let same = a.folder == b.folder;
                        if same && b.part == Part::Code {
                            a.part = Part::Code;
                        }
                        same
                    });
                    imports
                },
                named_at: line(&manifest, "[package]", "name"),
                name,
                manifest,
            }
        })
        .collect();
    all.sort_by(|a, b| a.folder.cmp(&b.folder));
    Ok(all)
}

/// Returns the line of `manifest` that sets `key`, after a heading that ends with `heading`, or the heading that is of `key` alone, or the first line.
fn line(manifest: &str, heading: &str, key: &str) -> u32 {
    let mut inside = false;
    for (number, line) in (1..).zip(manifest.lines()) {
        if line.starts_with('[') {
            inside = line.ends_with(heading);
            let alone = heading
                .strip_suffix(']')
                .map(|of| [format!("{of}.{key}]"), format!("{of}.\"{key}\"]")]);
            if alone.is_some_and(|alone| alone.iter().any(|alone| line.ends_with(alone.as_str()))) {
                return number;
            }
        }
        let set = line.strip_prefix(key);
        if inside && set.is_some_and(|rest| rest.starts_with([' ', '.', '='])) {
            return number;
        }
    }
    1
}
