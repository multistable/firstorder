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

/// The word of a comment that turns ast-grep off, written so that this file holds none.
const IGNORE: &str = concat!("ast-grep", "-ignore");

/// Returns a finding for each comment that turns ast-grep off and does not say for what and why, for each folder that holds too many files of code, and for each crate that does not take the workspace's lints and nothing beside them.
pub(crate) fn check(root: &Path) -> Result<Vec<Finding>, Failure> {
    let files = tree::files(root, &["*.rs"])?.files;
    let mut found: Vec<Finding> = Vec::new();
    // The planted faults are judged where the tests put them.
    for file in files
        .iter()
        .filter(|file| !file.starts_with("tools/xtask/planted/"))
    {
        let text = std::fs::read_to_string(root.join(file)).unwrap_or_default();
        found.extend(quieted(file, &text));
    }
    let mut held: BTreeMap<&str, usize> = BTreeMap::new();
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
    found.extend(full.chain(loose));
    Ok(found)
}

/// Returns a finding for each comment of `text`, the file `file`, that turns ast-grep off and is not one for one rule on the next line, said on its own line below one that says why.
///
/// Where the next line is blank, ast-grep takes it for the whole file.
fn quieted(file: &str, text: &str) -> Vec<Finding> {
    let lines: Vec<&str> = text.lines().collect();
    let mut found = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        if !line.contains(IGNORE) {
            continue;
        }
        let comment =
            |line: Option<&&str>| line.is_some_and(|line| line.trim_start().starts_with("//"));
        let next = lines
            .get(at + 1)
            .is_some_and(|next| !next.trim().is_empty());
        let rule = line
            .trim_start()
            .strip_prefix("// ")
            .and_then(|rest| rest.strip_prefix(IGNORE)?.strip_prefix(": "));
        let one = rule.is_some_and(|rule| {
            let mut parts = rule.split('-');
            let named = parts.next().is_some_and(|word| {
                !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_uppercase())
            });
            named
                && parts.next().is_some_and(|number| {
                    // A part of a rule's file follows a dot, as `TEST-002.beside`.
                    let number = number.split_once('.').map_or(number, |(number, _)| number);
                    !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
                })
                && parts.next().is_none()
        });
        let why = at.checked_sub(1).is_some_and(|above| {
            comment(lines.get(above))
                && !lines.get(above).is_some_and(|above| above.contains(IGNORE))
        });
        if one && next && why {
            continue;
        }
        found.push(Finding {
            path: file.to_owned(),
            line: u32::try_from(at + 1).unwrap_or(u32::MAX),
            rule: "LINTS-002".to_owned(),
            message: "The comment turns ast-grep off for more than one rule on one line, or does not say why.".to_owned(),
            fix: format!("Mend the code. Or put `// {IGNORE}: <rule>` on its own line above the one line, under a comment that says why."),
        });
    }
    found
}
