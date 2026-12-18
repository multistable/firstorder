// SPDX-License-Identifier: Apache-2.0
//! The files that git lists and that are there, committed or not. What git ignores is none of them.
//!
//! From <https://github.com/multistable/kinegraph> at 8b7b565e77aff84f8a2979ea6ede027cc06967e8, by The kinegraph Authors.

use std::path::Path;
use std::process::Command;

use crate::finding::Failure;

/// Returns each file that `pathspecs` name, or every one where they name none, by its path from the root, in order.
pub(crate) fn files(root: &Path, pathspecs: &[&str]) -> Result<Vec<String>, Failure> {
    let fails = |what: &str| {
        let fix = "run it in a checkout of the repository, with `git` on `PATH`";
        Failure::new("git", &format!("the files cannot be listed: {what}"), fix)
    };
    let listed = Command::new("git")
        .args(["ls-files", "-z", "--cached", "--others"])
        .args(["--exclude-standard", "--deduplicate", "--"])
        .args(pathspecs)
        .current_dir(root)
        .output()
        .map_err(|error| fails(&error.to_string()))?;
    if !listed.status.success() {
        return Err(fails(String::from_utf8_lossy(&listed.stderr).trim()));
    }
    let listed = String::from_utf8_lossy(&listed.stdout).into_owned();
    // Git still lists a file that is deleted and not committed.
    let there = |file: &&str| !file.is_empty() && root.join(file).is_file();
    let mut files: Vec<String> = listed
        .split('\0')
        .filter(there)
        .map(str::to_owned)
        .collect();
    files.sort();
    Ok(files)
}
