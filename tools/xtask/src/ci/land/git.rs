// SPDX-License-Identifier: Apache-2.0
//! What `land` asks of git: whether a record of a commit other than the head counts for the head, which it does where git's own merge of that commit with `main` gives the head's tree; and what a read of that commit left unread of the head, which `cargo xtask unread` prints.
//!
//! Every fact of the pull request is GitHub's, read through `gh`, and so are the three commits that this names: `main`'s, the head's and the record's, each by its full id. Git gives their objects alone, and those are GitHub's wherever they were fetched from, since an object is named by its id: a commit's id names its tree and its parents, and so all that it holds. What the checkout lacks of them is fetched from `origin` by its id.
//!
//! Git's own merge is its built-in merge with its own defaults ([`own`]): a merge driver, a setting, a replaced object or a graft of the machine's, the user's or the caller's would judge another merge than the one that is read. What a read of a commit left unread of a head is how the head's tree differs from git's own merge of that commit with `main`: empty, the record of that read counts.
//!
//! Git's verdict is told from git's failure. A record counts for nothing where it names a commit that `origin` does not hold, an object that is no commit, a commit that shares no history with `main`, or one whose merge conflicts or gives another tree. A git that cannot fetch the head, read its tree, or end the merge with a tree is a tool that failed.
//!
//! The rule is from <https://github.com/multistable/kinegraph> at 5c02834e974e5facb296e7e423539c949ee75735, its `tools/xtask/src/land.rs`, by The kinegraph Authors.

use std::path::Path;
use std::process::Command;

use crate::finding::Failure;
use crate::tool;

/// The openings of the variables by which a calling process gives git settings of its own, as `git -c` does, another tree's attributes, or other replaced objects.
const CALLERS: [&str; 3] = ["GIT_CONFIG", "GIT_ATTR_SOURCE", "GIT_REPLACE_REF_BASE"];

/// What to do where git failed `land`.
const LAND_AGAIN: &str = "See that `origin` is the repository on GitHub and that git reaches it, from a whole clone, that git is 2.38 or later, and that the checkout's own settings of git leave its merge as it is; then run `land` again.";

/// What to do where git failed `unread`.
const UNREAD_AGAIN: &str = "See that `origin` is the repository on GitHub and that git reaches it, from a whole clone, that git is 2.38 or later, and that the checkout's own settings of git leave its merge as it is; then run `unread` again.";

/// What git said.
struct Said {
    /// Its exit, or none where a signal ended it.
    exit: Option<i32>,
    /// Its standard output, as it printed it.
    out: String,
    /// Its standard error, trimmed.
    err: String,
}

/// What an id names in the checkout, as git's own reads it.
#[derive(PartialEq, Eq)]
enum Named {
    /// A commit, itself.
    Commit,
    /// An object of another kind, by git's name for it: a tag, a tree or a blob.
    Other(String),
    /// Nothing.
    Nothing,
}

/// Git's own merge of two commits.
struct Merged {
    /// The tree that it writes, with the markers of each conflict that it found.
    tree: String,
    /// The files whose merge conflicted.
    conflicted: Vec<String>,
}

/// What a read of a commit left unread of a head.
pub(super) struct Unread {
    /// The commit of `main` that the head holds, which the read commit was merged with.
    pub(super) main: String,
    /// The files whose merge conflicted.
    pub(super) conflicted: Vec<String>,
    /// How the head's tree differs from the merge, as `git diff-tree --patch` prints it.
    pub(super) shown: String,
}

/// Returns whether the record of `read` counts for `head`: git's own merge of `read` with `main` gives the head's tree, with no conflict.
///
/// # Errors
///
/// A failure where git cannot be run, cannot fetch the head from `origin` or read its tree, or ends the merge with no tree.
pub(super) fn merged_alone(
    root: &Path,
    main: &str,
    read: &str,
    head: &str,
) -> Result<bool, Failure> {
    // GitHub gave the head, so `origin` holds it, and a fetch of it that fails is git's failure.
    answered(
        fetch(root, head)?,
        &format!("fetch the head `{head}` from `origin`"),
        LAND_AGAIN,
    )?;
    let tree = tree_of(root, head, LAND_AGAIN)?;
    // A record names a commit itself: an id that `origin` does not hold, or that names a tag, a tree or a blob, counts for nothing.
    if fetch(root, read)?.exit != Some(0) || named(root, read)? != Named::Commit {
        return Ok(false);
    }
    let merged = merge(root, main, read, LAND_AGAIN)?;
    Ok(merged.is_some_and(|merged| merged.conflicted.is_empty() && merged.tree == tree))
}

/// Returns what a read of `read` left unread of `head`: how the head's tree differs from git's own merge of `read` with the commit of `origin/main` that the head holds, so that a head behind `main` shows nothing of `main`'s later commits.
///
/// # Errors
///
/// A failure where either id names no commit, with what to pass; where `read` shares no history with `main`; or where git cannot be run, or cannot merge or compare.
pub(super) fn unread(root: &Path, read: &str, head: &str) -> Result<Unread, Failure> {
    for id in [read, head] {
        let fetched = fetch(root, id)?;
        match named(root, id)? {
            Named::Commit => {}
            Named::Nothing => {
                let what = format!(
                    "`{id}` names nothing that this checkout or `origin` holds: {}",
                    fetched.err
                );
                let fix = format!(
                    "Fetch it by `git fetch origin {id}`, in a whole clone that reaches `origin`, or pass the full id of a commit that `origin` holds."
                );
                return Err(Failure::new("xtask", &what, &fix));
            }
            Named::Other(kind) => {
                let what = format!("`{id}` names a {kind}, and no commit");
                let fix = "Pass the full id of a commit itself; of a tag's commit, as `git rev-parse <tag>^{commit}` prints it.";
                return Err(Failure::new("xtask", &what, fix));
            }
        }
    }
    let main = own(root, &["merge-base", head, "origin/main"])?;
    let what = format!("find the commit of `origin/main` that `{head}` holds");
    let main = answered(main, &what, UNREAD_AGAIN)?.trim().to_owned();
    let tree = tree_of(root, head, UNREAD_AGAIN)?;
    let Some(merged) = merge(root, &main, read, UNREAD_AGAIN)? else {
        let what = format!("`{read}` shares no history with `main`, which git does not merge");
        return Err(Failure::new(
            "xtask",
            &what,
            "Read the head whole: no read of an earlier commit stands for any of it.",
        ));
    };
    let words = [
        "diff-tree",
        "--patch",
        "--no-color",
        "--no-ext-diff",
        "--no-textconv",
        &merged.tree,
        &tree,
    ];
    let what = format!("compare the tree of `{head}` with git's own merge");
    let shown = answered(own(root, &words)?, &what, UNREAD_AGAIN)?;
    Ok(Unread {
        main,
        conflicted: merged.conflicted,
        shown,
    })
}

/// Returns git's own merge of `read` with `main`, or none where the two share no history, which git does not merge.
fn merge(root: &Path, main: &str, read: &str, fix: &str) -> Result<Option<Merged>, Failure> {
    if own(root, &["merge-base", main, read])?.exit == Some(1) {
        return Ok(None);
    }
    let words = [
        "merge-tree",
        "--write-tree",
        "--no-messages",
        "--name-only",
        main,
        read,
    ];
    let merged = own(root, &words)?;
    match merged.exit {
        // A conflict, which only a hand or a tool settles, still writes a tree, with the conflict's markers, and then the files that conflicted.
        Some(0 | 1) => {
            let mut lines = merged.out.lines();
            let tree = lines.next().unwrap_or_default().to_owned();
            let conflicted = lines.take_while(|line| !line.is_empty());
            Ok(Some(Merged {
                tree,
                conflicted: conflicted.map(str::to_owned).collect(),
            }))
        }
        _ => Err(failed(&merged, &format!("merge `{read}` with `main`"), fix)),
    }
}

/// Returns the tree of `head`, as git's own reads it.
fn tree_of(root: &Path, head: &str, fix: &str) -> Result<String, Failure> {
    let tree = own(
        root,
        &["rev-parse", "--verify", &format!("{head}^{{tree}}")],
    )?;
    let what = format!("read the tree of the head `{head}`");
    Ok(answered(tree, &what, fix)?.trim().to_owned())
}

/// Returns what `id` names in the checkout, by its kind, as git's own reads it: a tag that names a commit is a tag.
fn named(root: &Path, id: &str) -> Result<Named, Failure> {
    let kind = own(root, &["cat-file", "-t", id])?;
    Ok(match (kind.exit, kind.out.trim()) {
        (Some(0), "commit") => Named::Commit,
        (Some(0), other) => Named::Other(other.to_owned()),
        _ => Named::Nothing,
    })
}

/// Fetches `id` from `origin`, with the user's settings, which a fetch needs; git asks nothing of `origin` for a commit that the checkout holds whole.
fn fetch(root: &Path, id: &str) -> Result<Said, Failure> {
    let words = [
        "fetch",
        "--quiet",
        "--no-tags",
        "--no-write-fetch-head",
        "origin",
        id,
    ];
    git(root, &words)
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

/// Runs git with `words` at `root` as git's own, the one way in which a commit, a tree or a merge is read for a judgement here, and returns what it said.
///
/// Git reads none of the settings of the machine or of the user, neither their settings nor their attributes, which may give a file to a merge driver, as to git's own `union`, or change a merge with no driver, as `merge.directoryRenames` does; none that a calling process gives, by `git -c`, another tree's attributes or other replaced objects; and no replaced object and no graft, which make an id another commit. Still in force are the checkout's own settings, in `.git/config` and a worktree's `config.worktree`, and its `.git/info/attributes`; the `.gitattributes` of the working tree, tracked or not; and git's version.
///
/// It fails closed. Git reads `safe.directory` from the settings of the machine and of the user alone, so it refuses this in a checkout that another account owns; and it fetches nothing with the user's settings, so a checkout that lacks objects, and reaches `origin` only through such a setting, cannot merge. Each is a failure.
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
        ("GIT_NO_REPLACE_OBJECTS", "1"),
        ("GIT_GRAFT_FILE", "/dev/null"),
    ])
    .args([
        "-c",
        "core.attributesFile=/dev/null",
        "-c",
        "advice.graftFileDeprecated=false",
    ]);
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
        out: String::from_utf8_lossy(&said.stdout).into_owned(),
        err: String::from_utf8_lossy(&said.stderr).trim().to_owned(),
    })
}
