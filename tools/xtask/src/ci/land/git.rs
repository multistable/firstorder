// SPDX-License-Identifier: Apache-2.0
//! What `land` asks of git: whether a record of a commit other than the head counts for the head, which it does where git's own merge of that commit with `main` gives the head's tree; and the resolution of a merge, which `cargo xtask resolution` prints.
//!
//! Every fact of the pull request is GitHub's, read through `gh`, and so are the three commits that this names: `main`'s, the head's and the record's, each by its full id. Git gives their objects alone, and those are GitHub's wherever they were fetched from, since an object is named by its id: a commit's id names its tree and its parents, and so all that it holds. What the checkout lacks of them is fetched from `origin` by its id.
//!
//! Git's own merge is its built-in merge with its own defaults ([`own`]): a merge driver or a setting of the machine's or of the user's would judge another merge than the one that is read. A merge whose conflict a hand or a tool resolved is not git's own, and its resolution is how it differs from git's own merge of its parents.
//!
//! Git's verdict is told from git's failure. A record counts for nothing where it names a commit that `origin` does not hold, an object that is no commit, a commit that shares no history with `main`, or one whose merge conflicts or gives another tree. A git that cannot fetch the head, read its tree, or end the merge with a tree or a conflict is a tool that failed.
//!
//! The rule is from <https://github.com/multistable/kinegraph> at 5c02834e974e5facb296e7e423539c949ee75735, its `tools/xtask/src/land.rs`, by The kinegraph Authors.

use std::path::Path;
use std::process::Command;

use crate::finding::Failure;
use crate::tool;

/// The openings of the variables by which a calling process gives git settings of its own, as `git -c` does, or another tree's attributes.
const CALLERS: [&str; 2] = ["GIT_CONFIG", "GIT_ATTR_SOURCE"];

/// What to do where git failed `land`.
const LAND_AGAIN: &str = "See that `origin` is the repository on GitHub and that git reaches it, that git is 2.38 or later, and that the checkout's own settings of git, in `.git/config` and `.git/info/attributes`, leave its merge as it is; then run `land` again.";

/// What to do where git failed `resolution`.
const RESOLUTION_AGAIN: &str = "See that git is 2.38 or later, and that the checkout's own settings of git, in `.git/config` and `.git/info/attributes`, leave its merge as it is; then run `resolution` again.";

/// What git said.
struct Said {
    /// Its exit, or none where a signal ended it.
    exit: Option<i32>,
    /// Its standard output, trimmed.
    out: String,
    /// Its standard error, trimmed.
    err: String,
}

/// Returns whether the record of `read` counts for `head`: git's own merge of `read` with `main` gives the head's tree.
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
        LAND_AGAIN,
    )?;
    let tree = git(
        root,
        &["rev-parse", "--verify", &format!("{head}^{{tree}}")],
    )?;
    let tree = answered(
        tree,
        &format!("read the tree of the head `{head}`"),
        LAND_AGAIN,
    )?;
    if fetch(read)?.exit != Some(0) {
        return Ok(false);
    }
    // Git merges no two commits that share no history.
    if git(root, &["merge-base", main, read])?.exit == Some(1) {
        return Ok(false);
    }
    let merged = own(
        root,
        &["merge-tree", "--write-tree", "--no-messages", main, read],
    )?;
    match merged.exit {
        Some(0) => Ok(merged.out.lines().next() == Some(tree.as_str())),
        // A conflict, which only a resolution settles, or an object that is no commit, which git does not merge.
        Some(1) => Ok(false),
        _ => Err(failed(
            &merged,
            &format!("merge `{read}` with `main`"),
            LAND_AGAIN,
        )),
    }
}

/// Returns the resolution of the merge `commit`: how it differs from git's own merge of its two parents, as `git show --remerge-diff` prints it; or none, where it is git's own merge.
///
/// # Errors
///
/// A failure where `commit` names no commit that the checkout holds, or one that is no merge of two parents, each with what to pass; or where git cannot be run or cannot show it.
pub(super) fn resolution(root: &Path, commit: &str) -> Result<Option<String>, Failure> {
    let named = git(
        root,
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{commit}^{{commit}}"),
        ],
    )?;
    if named.exit != Some(0) {
        let what = format!("`{commit}` names no commit that this checkout holds");
        let fix = format!(
            "Fetch it by `git fetch origin {commit}`, or pass the full id of a merge commit that the checkout holds, as `git log --merges --format=%H` lists them."
        );
        return Err(Failure::new("xtask", &what, &fix));
    }
    let parents = git(root, &["rev-parse", &format!("{commit}^@")])?;
    let parents = answered(
        parents,
        &format!("read the parents of `{commit}`"),
        RESOLUTION_AGAIN,
    )?;
    let parents = parents.lines().count();
    if parents != 2 {
        let what = format!("`{commit}` is no merge of two parents, since it has {parents}");
        let fix = "Pass the full id of a merge commit of two parents, as `git log --merges --format=%H` lists them.";
        return Err(Failure::new("xtask", &what, fix));
    }
    let words = [
        "show",
        "--remerge-diff",
        "--format=",
        "--no-color",
        "--no-ext-diff",
        "--no-textconv",
        commit,
    ];
    let shown = answered(
        own(root, &words)?,
        &format!("show the resolution of `{commit}`"),
        RESOLUTION_AGAIN,
    )?;
    Ok((!shown.is_empty()).then_some(shown))
}

/// Returns what git printed where it ended well, and otherwise the failure of `what`, the step that it was asked, and `fix`.
fn answered(said: Said, what: &str, fix: &str) -> Result<String, Failure> {
    if said.exit == Some(0) {
        Ok(said.out)
    } else {
        Err(failed(&said, what, fix))
    }
}

/// Returns the failure of git at `what`, the step that it was asked, with its own words and `fix`.
fn failed(said: &Said, what: &str, fix: &str) -> Failure {
    let how = said.exit.map_or("a signal ended it".to_owned(), |exit| {
        format!("it exited {exit}")
    });
    Failure::new(
        "git",
        &format!("git could not {what}: {how}: {}", said.err),
        fix,
    )
}

/// Runs git with `words` at `root`, with the settings that it finds, and returns what it said.
fn git(root: &Path, words: &[&str]) -> Result<Said, Failure> {
    let mut git = Command::new("git");
    tool::inside(&mut git, root);
    ran(git, root, words)
}

/// Runs git with `words` at `root` as git's own, the one way in which a merge is judged here, and returns what it said.
///
/// Git reads none of the settings of the machine or of the user, neither their settings nor their attributes, which may give a file to a merge driver, as to git's own `union`, or change a merge with no driver, as `merge.directoryRenames` does; and none that a calling process gives, by `git -c` or another tree's attributes. Still in force are the checkout's own settings, `.git/config` and `.git/info/attributes`; the tree's own `.gitattributes`, as the checkout has it; and git's version.
///
/// Git reads `safe.directory` from the settings of the machine and of the user alone, so it refuses this in a checkout that another account owns, and the refusal is a failure: it fails closed.
fn own(root: &Path, words: &[&str]) -> Result<Said, Failure> {
    let mut git = Command::new("git");
    tool::inside(&mut git, root);
    for (name, _) in std::env::vars_os() {
        let name = name.to_string_lossy();
        if CALLERS.iter().any(|opening| name.starts_with(opening)) {
            git.env_remove(&*name);
        }
    }
    git.envs([
        ("GIT_CONFIG_GLOBAL", "/dev/null"),
        ("GIT_CONFIG_NOSYSTEM", "1"),
        ("GIT_ATTR_NOSYSTEM", "1"),
    ])
    .args(["-c", "core.attributesFile=/dev/null"]);
    ran(git, root, words)
}

/// Runs `git` with `words` at `root`, and returns what it said.
fn ran(mut git: Command, root: &Path, words: &[&str]) -> Result<Said, Failure> {
    let said = git.args(words).current_dir(root).output();
    let said = said.map_err(|error| {
        Failure::new(
            "git",
            &format!("`git {}` cannot be run: {error}", words.join(" ")),
            "Install git, and run the command again.",
        )
    })?;
    Ok(Said {
        exit: said.status.code(),
        out: String::from_utf8_lossy(&said.stdout).trim().to_owned(),
        err: String::from_utf8_lossy(&said.stderr).trim().to_owned(),
    })
}
