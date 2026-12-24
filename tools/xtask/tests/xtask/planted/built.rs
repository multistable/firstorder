// SPDX-License-Identifier: Apache-2.0
//! What the checkout has built of the crates that the workspace takes from outside it, which a copy of it builds from, so that the copy builds only its own crates again.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::tree::Tree;

/// The folder in which cargo keeps each build of a package, by its name, as `<package>/<build>/`.
const BUILT: &str = "target/debug/build";

/// Puts in the copy each build that the checkout holds of a package that is none of the workspace's, where the copy has none of that build yet.
///
/// Cargo takes a build only where it is the one that a command asks for, with the same features, settings and compiler, so a verdict is the same as without it: a build that the copy asks for otherwise is made there, as is each build of the workspace's own crates, which are never put there.
pub(super) fn seeded(tree: &Tree) {
    let listed = tree.run("cargo metadata --no-deps --format-version 1 --offline --locked");
    assert_eq!(listed.exit, Some(0), "{}", listed.err);
    let listed: Value = serde_json::from_str(&listed.out).unwrap();
    let ours: BTreeSet<&str> = listed["packages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|package| package["name"].as_str().unwrap())
        .collect();
    let here = Path::new(env!("CARGO_TARGET_TMPDIR")).join("../debug/build");
    let there = Path::new(tree.run("pwd").out.trim()).join(BUILT);
    // A checkout that has built nothing yet has nothing to give.
    let Ok(packages) = fs::read_dir(&here) else {
        return;
    };
    for package in packages {
        let package = package.unwrap();
        let name = package.file_name();
        if ours.contains(name.to_str().unwrap()) || !package.path().is_dir() {
            continue;
        }
        for build in fs::read_dir(package.path()).unwrap() {
            let build = build.unwrap();
            let to = there.join(&name).join(build.file_name());
            if !to.exists() {
                // Whole or not at all: a run that is ended in the middle leaves no build that cargo would take as made.
                let part = to.with_extension("part");
                if part.exists() {
                    fs::remove_dir_all(&part).unwrap();
                }
                copied(&build.path(), &part);
                fs::rename(part, to).unwrap();
            }
        }
    }
}

/// Copies the folder `from`, with all that it holds, to `to`.
fn copied(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let (path, put) = (entry.path(), to.join(entry.file_name()));
        if entry.file_type().unwrap().is_dir() {
            copied(&path, &put);
        } else {
            fs::copy(&path, &put).unwrap();
        }
    }
}
