// SPDX-License-Identifier: Apache-2.0
//! The files that git lists and that are there, committed or not. What git ignores is none of them.
//!
//! From <https://github.com/multistable/kinegraph> at 8b7b565e77aff84f8a2979ea6ede027cc06967e8, by The kinegraph Authors.

use std::path::Path;
use std::process::Command;

use crate::finding::{Failure, Finding};
use crate::tool::inside;

/// What git lists.
pub(crate) struct Listed {
    /// Each file that is there, by its path from the root, in order.
    pub(crate) files: Vec<String>,
    /// A finding for each name that is no UTF-8 text, there or not: no check can say that it read such a file.
    pub(crate) unnamed: Vec<Finding>,
}

/// Returns what `pathspecs` name, or all where they name nothing.
pub(crate) fn files(root: &Path, pathspecs: &[&str]) -> Result<Listed, Failure> {
    let fails = |what: &str| {
        let fix = "run it in a checkout of the repository, with `git` on `PATH`";
        Failure::new("git", &format!("the files cannot be listed: {what}"), fix)
    };
    let mut git = Command::new("git");
    inside(&mut git, root);
    let listed = git
        .args(["ls-files", "-z", "--cached", "--others"])
        .args(["--exclude-standard", "--deduplicate", "--"])
        .args(pathspecs)
        .current_dir(root)
        .output()
        .map_err(|error| fails(&error.to_string()))?;
    if !listed.status.success() {
        return Err(fails(String::from_utf8_lossy(&listed.stderr).trim()));
    }
    let (mut files, mut unnamed) = (Vec::new(), Vec::new());
    for name in listed.stdout.split(|byte| *byte == 0) {
        match std::str::from_utf8(name) {
            // Git still lists a file that is deleted and not committed.
            Ok(file) if !file.is_empty() && root.join(file).is_file() => {
                files.push(file.to_owned());
            }
            Ok(_) => {}
            Err(_) => unnamed.push(Finding {
                path: String::from_utf8_lossy(name).into_owned(),
                line: 1,
                rule: "STRUCT-007".to_owned(),
                message: "The file's name is no UTF-8 text, so no check reads the file.".to_owned(),
                fix: "Give the file another name.".to_owned(),
            }),
        }
    }
    files.sort();
    Ok(Listed { files, unnamed })
}
