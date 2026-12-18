// SPDX-License-Identifier: Apache-2.0
//! The two things of the tree's shape that no other tool holds: how many files of code a folder holds, and that each crate takes the workspace's lints.
//!
//! From <https://github.com/multistable/kinegraph> at 8b7b565e77aff84f8a2979ea6ede027cc06967e8, by The kinegraph Authors.

use std::collections::BTreeMap;
use std::path::Path;

use toml::{Table, Value};

use crate::checks::{tree, workspace};
use crate::finding::{Failure, Finding};

/// How many files of code a folder may hold.
const MOST: usize = 15;

/// Returns a finding for each folder that holds too many files of code, and for each crate that does not take the workspace's lints and nothing beside them.
pub(crate) fn check(root: &Path) -> Result<Vec<Finding>, Failure> {
    let mut held: BTreeMap<&str, usize> = BTreeMap::new();
    let files = tree::files(root, &["*.rs"])?.files;
    for file in &files {
        let folder = file.rsplit_once('/').map_or(".", |(folder, _)| folder);
        *held.entry(folder).or_default() += 1;
    }
    let full = held.iter().filter(|(_, files)| **files > MOST);
    let full = full.map(|(folder, files)| Finding {
        path: (*folder).to_owned(),
        line: 1,
        rule: "STRUCT-006".to_owned(),
        message: format!("The folder holds {files} files of code, and may hold {MOST}."),
        fix: "Part the folder into folders, each for one thing.".to_owned(),
    });
    let mut owed = Table::new();
    owed.insert("workspace".to_owned(), Value::Boolean(true));
    let crates = workspace::crates(root)?;
    let loose = crates.iter().filter(|one| {
        let manifest: Table = one.manifest.parse().unwrap_or_default();
        manifest.get("lints") != Some(&Value::Table(owed.clone()))
    });
    let loose = loose.map(|one| Finding {
        path: format!("{}/Cargo.toml", one.folder),
        line: 1,
        rule: "LINTS-001".to_owned(),
        message: "The crate does not take the workspace's lints, or sets its own beside them."
            .to_owned(),
        fix: "Let `[lints]` hold `workspace = true`, and nothing else.".to_owned(),
    });
    Ok(full.chain(loose).collect())
}
