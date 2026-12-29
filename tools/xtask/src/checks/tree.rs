// SPDX-License-Identifier: Apache-2.0
//! The files that git lists and that are there, committed or not. What git ignores is none of them.
//!
//! From <https://github.com/multistable/kinegraph> at 8b7b565e77aff84f8a2979ea6ede027cc06967e8, by The kinegraph Authors.

use std::fs::Metadata;
use std::io::ErrorKind;
use std::path::Path;

use crate::finding::{Failure, Finding};
use crate::registry;
use crate::tool::unreadable;

/// What git lists.
pub(crate) struct Listed {
    /// Each file that is there, by its path from the root, in order.
    pub(crate) files: Vec<String>,
    /// A finding for each name that is no UTF-8 text, there or not: no check can say that it read such a file.
    pub(crate) unnamed: Vec<Finding>,
}

/// Returns what `pathspecs` name, or all where they name nothing. A name of which the machine cannot say whether it is there is a failure, as [`there`] says it, and is never passed over.
pub(crate) fn files(root: &Path, pathspecs: &[&str]) -> Result<Listed, Failure> {
    let fails = |what: &str| {
        let fix = "run it in a checkout of the repository, with `git` on `PATH`";
        Failure::new("git", &format!("the files cannot be listed: {what}"), fix)
    };
    let mut words = vec![
        "ls-files",
        "-z",
        "--cached",
        "--others",
        "--exclude-standard",
        "--deduplicate",
        "--",
    ];
    words.extend_from_slice(pathspecs);
    let listed = crate::tool::git(root, &words).map_err(|why| fails(&why))?;
    let (mut files, mut unnamed) = (Vec::new(), Vec::new());
    for name in listed.split(|byte| *byte == 0) {
        match std::str::from_utf8(name) {
            // Nothing stands after the last name.
            Ok("") => {}
            // Git still lists a file that is deleted and not committed.
            Ok(file) => {
                let there = there(&root.join(file), file)?;
                if there.is_some_and(|there| there.is_file()) {
                    files.push(file.to_owned());
                }
            }
            Err(_) => unnamed.push(Finding {
                path: String::from_utf8_lossy(name).into_owned(),
                line: 1,
                rule: "STRUCT-007".to_owned(),
                message: "The file's name is no UTF-8 text, so no check reads the file.".to_owned(),
                fix: registry::fix("STRUCT-007")?,
            }),
        }
    }
    files.sort();
    Ok(Listed { files, unnamed })
}

/// Returns what stands at `at`, which the failure names as `path`, with a link followed; or none where nothing does: a name that is not there, one whose folder is now a file, and a link to nothing. Where the machine cannot say, as of a name in a folder that nobody may open, it cannot be read.
pub(crate) fn there(at: &Path, path: &str) -> Result<Option<Metadata>, Failure> {
    let gone = [ErrorKind::NotFound, ErrorKind::NotADirectory];
    match at.metadata() {
        Ok(there) => Ok(Some(there)),
        Err(error) if gone.contains(&error.kind()) => Ok(None),
        Err(error) => Err(unreadable(path, &error)),
    }
}

/// Returns the text of the file `path`, from the root, or none where no file stands there, as [`there`] says it. One that stands there and cannot be read is a failure, and never an empty text.
pub(crate) fn text(root: &Path, path: &str) -> Result<Option<String>, Failure> {
    let at = root.join(path);
    if !there(&at, path)?.is_some_and(|there| there.is_file()) {
        return Ok(None);
    }
    let text = std::fs::read_to_string(at).map_err(|error| unreadable(path, &error))?;
    Ok(Some(text))
}
