// SPDX-License-Identifier: Apache-2.0
//! What `land` asks of git: whether a record of a commit other than the head counts for the head, which it does where git merges that commit with `main`, with no resolution by hand, into the head's tree.
//!
//! Every fact of the pull request is GitHub's, read through `gh`, and so are the three commits that this names: `main`'s, the head's and the record's, each by its full id. Git gives their objects alone, and those are GitHub's wherever they were fetched from, since an object is named by its id: a commit's id names its tree and its parents, and so all that it holds. What the checkout lacks of them is fetched from `origin` by its id.
//!
//! Git's verdict is told from git's failure. A record counts for nothing where it names a commit that `origin` does not hold, an object that is no commit, a commit that shares no history with `main`, or one whose merge conflicts or gives another tree. A git that cannot fetch the head, read its tree, or end the merge with a tree or a conflict is a tool that failed.
//!
//! The rule is from <https://github.com/multistable/kinegraph> at 5c02834e974e5facb296e7e423539c949ee75735, its `tools/xtask/src/land.rs`, by The kinegraph Authors.

use std::path::Path;
use std::process::Command;

use crate::finding::Failure;
use crate::tool;

/// What git said.
struct Said {
    /// Its exit, or none where a signal ended it.
    exit: Option<i32>,
    /// Its standard output, trimmed.
    out: String,
    /// Its standard error, trimmed.
    err: String,
}

/// Returns whether the record of `read` counts for `head`: git's merge of `read` with `main`, with no resolution by hand, gives the head's tree.
///
/// # Errors
///
/// A failure where git cannot be run, cannot fetch the head from `origin` or read its tree, or ends the merge with neither a tree nor a conflict.
pub(super) fn merged_alone(
    root: &Path,
    main: &str,
    read: &str,
    head: &str,
) -> Result<bool, Failure> {
    // Git asks nothing of `origin` for a commit that the checkout holds whole.
    let fetch = |id: &str| {
        let words = [
            "fetch",
            "--quiet",
            "--no-tags",
            "--no-write-fetch-head",
            "origin",
            id,
        ];
        git(root, &words)
    };
    // GitHub gave the head, so `origin` holds it, and a fetch of it that fails is git's failure.
    answered(
        fetch(head)?,
        &format!("fetch the head `{head}` from `origin`"),
    )?;
    let tree = git(
        root,
        &["rev-parse", "--verify", &format!("{head}^{{tree}}")],
    )?;
    let tree = answered(tree, &format!("read the tree of the head `{head}`"))?;
    if fetch(read)?.exit != Some(0) {
        return Ok(false);
    }
    // Git merges no two commits that share no history.
    if git(root, &["merge-base", main, read])?.exit == Some(1) {
        return Ok(false);
    }
    let merged = git(
        root,
        &["merge-tree", "--write-tree", "--no-messages", main, read],
    )?;
    match merged.exit {
        Some(0) => Ok(merged.out.lines().next() == Some(tree.as_str())),
        // A conflict, which only a hand resolves, or an object that is no commit, which git does not merge.
        Some(1) => Ok(false),
        _ => Err(failed(&merged, &format!("merge `{read}` with `main`"))),
    }
}

/// Returns what git printed where it ended well, and otherwise the failure of `what`, the step that it was asked.
fn answered(said: Said, what: &str) -> Result<String, Failure> {
    if said.exit == Some(0) {
        Ok(said.out)
    } else {
        Err(failed(&said, what))
    }
}

/// Returns the failure of git at `what`, the step that it was asked, with its own words.
fn failed(said: &Said, what: &str) -> Failure {
    let how = said.exit.map_or("a signal ended it".to_owned(), |exit| {
        format!("it exited {exit}")
    });
    Failure::new(
        "git",
        &format!("git could not {what}: {how}: {}", said.err),
        "See that `origin` is the repository on GitHub and that git reaches it, that git is 2.38 or later, and that the checkout's settings of git leave its merge as it is; then run `land` again.",
    )
}

/// Runs git with `words` at `root`, and returns what it said.
fn git(root: &Path, words: &[&str]) -> Result<Said, Failure> {
    let mut git = Command::new("git");
    tool::inside(&mut git, root);
    let said = git.args(words).current_dir(root).output();
    let said = said.map_err(|error| {
        Failure::new(
            "git",
            &format!("`git {}` cannot be run: {error}", words.join(" ")),
            "Install git, and run `land` again.",
        )
    })?;
    Ok(Said {
        exit: said.status.code(),
        out: String::from_utf8_lossy(&said.stdout).trim().to_owned(),
        err: String::from_utf8_lossy(&said.stderr).trim().to_owned(),
    })
}
