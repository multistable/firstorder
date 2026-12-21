// SPDX-License-Identifier: Apache-2.0
//! What `land` asks of git: whether a record of a commit other than the head counts for the head, which it does where git's own merge of that commit with `main` gives the head's tree; and the remainder of the head beside that commit, which `cargo xtask remainder` prints.
//!
//! Every fact of the pull request is GitHub's, read through `gh`, and so are the three commits that this names: `main`'s, the head's and the record's, each by its full id. Git gives their objects alone, and those are GitHub's wherever they were fetched from, since an object is named by its id: a commit's id names its tree and its parents, and so all that it holds. What the checkout lacks of them is fetched from `origin` by its id.
//!
//! Git's own merge is its built-in merge with its own defaults ([`own`]): a merge driver, a setting, a replaced object or a graft of the machine's, the user's or the caller's, or the attributes of the change itself, would judge another merge than the one that is read. The remainder of a head beside a read commit is what a reader of that commit has not read of the head: the messages of the commits that neither that commit nor `main` holds, and how the head's tree differs from git's own merge of that commit with `main`. Where the tree does not differ and the merge is clean, the record of that read counts.
//!
//! Git's verdict is told from git's failure. A record counts for nothing where it names a commit that `origin` does not hold, an object that is no commit, a commit that shares no history with `main`, or one whose merge conflicts, whatever files git names, or gives another tree. A git that cannot fetch the head, read its tree, or end the merge with a tree is a tool that failed.
//!
//! The rule is from <https://github.com/multistable/kinegraph> at 5c02834e974e5facb296e7e423539c949ee75735, its `tools/xtask/src/land.rs`, by The kinegraph Authors.

use std::path::Path;
use std::process::Command;

use crate::finding::Failure;
use crate::tool;

/// The openings of the variables by which a calling process gives git settings of its own, as `git -c` does, another tree's attributes, or other replaced objects.
const CALLERS: [&str; 3] = ["GIT_CONFIG", "GIT_ATTR_SOURCE", "GIT_REPLACE_REF_BASE"];

/// What to do where git failed `land`.
const LAND_AGAIN: &str = "See that `origin` is the repository on GitHub and that git reaches it, from a whole clone, that git is 2.43 or later, and that the checkout's own settings of git leave its merge as it is; then run `land` again.";

/// What to do where git failed `remainder`.
const REMAINDER_AGAIN: &str = "See that `origin` is the repository on GitHub and that git reaches it, from a whole clone, that git is 2.43 or later, and that the checkout's own settings of git leave its merge as it is; then run `remainder` again.";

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
pub(super) struct Merged {
    /// Whether git found no conflict, which it says by its exit alone: a conflict over a folder names no file.
    pub(super) clean: bool,
    /// The tree that it writes, with the markers of each conflict that it found.
    tree: String,
    /// The files whose merge conflicted.
    pub(super) conflicted: Vec<String>,
    /// Git's own lines on each conflict, which name what no file does.
    pub(super) conflicts: Vec<String>,
}

/// The remainder of a head beside a read commit: what a reader of that commit has not read of the head.
pub(super) struct Remainder {
    /// The commit of `main` that the head holds, which the read commit was merged with.
    pub(super) main: String,
    /// Each commit that the head holds and that neither the read commit nor that commit of `main` holds, with its message, as `git log` prints them.
    pub(super) commits: String,
    /// Git's own merge of the read commit with that commit of `main`.
    pub(super) merged: Merged,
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
    Ok(merged.is_some_and(|merged| merged.clean && merged.tree == tree))
}

/// Returns the remainder of `head` beside `read`, against the commit of `origin/main` that the head holds, so that a head behind `main` shows nothing of `main`'s later commits.
///
/// # Errors
///
/// A failure where either id names no commit, with what to pass; where `read` shares no history with `main`; or where git cannot be run, or cannot list, merge or compare.
pub(super) fn remainder(root: &Path, read: &str, head: &str) -> Result<Remainder, Failure> {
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
    let main = own(root, None, &["merge-base", head, "origin/main"])?;
    let what = format!("find the commit of `origin/main` that `{head}` holds");
    let main = answered(main, &what, REMAINDER_AGAIN)?.trim().to_owned();
    let tree = tree_of(root, head, REMAINDER_AGAIN)?;
    let Some(merged) = merge(root, &main, read, REMAINDER_AGAIN)? else {
        let what = format!("`{read}` shares no history with `main`, which git does not merge");
        return Err(Failure::new(
            "xtask",
            &what,
            "Read the head whole: no read of an earlier commit stands for any of it.",
        ));
    };
    let (outside_read, outside_main) = (format!("^{read}"), format!("^{main}"));
    let words = [
        "log",
        "--no-color",
        "--format=commit %H%n%n%w(0,4,4)%B",
        head,
        &outside_read,
        &outside_main,
    ];
    let what = format!("list the commits of `{head}` that neither `{read}` nor `{main}` holds");
    let commits = answered(own(root, None, &words)?, &what, REMAINDER_AGAIN)?;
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
    let shown = answered(own(root, Some(&main), &words)?, &what, REMAINDER_AGAIN)?;
    Ok(Remainder {
        main,
        commits,
        merged,
        shown,
    })
}

/// Returns git's own merge of `read` with `main`, which reads the attributes of `main`'s commit, or none where the two share no history, which git does not merge.
fn merge(root: &Path, main: &str, read: &str, fix: &str) -> Result<Option<Merged>, Failure> {
    if own(root, None, &["merge-base", main, read])?.exit == Some(1) {
        return Ok(None);
    }
    let words = ["merge-tree", "--write-tree", "--name-only", main, read];
    let merged = own(root, Some(main), &words)?;
    // Exit 0 is a clean merge, and 1 a conflict, whatever files git names. A conflict still writes a tree, with the conflict's markers; then the files that conflicted, and, after a blank line, git's lines on the merge.
    let clean = match merged.exit {
        Some(0) => true,
        Some(1) => false,
        _ => return Err(failed(&merged, &format!("merge `{read}` with `main`"), fix)),
    };
    let mut lines = merged.out.lines();
    let tree = lines.next().unwrap_or_default().to_owned();
    let conflicted = lines.by_ref().take_while(|line| !line.is_empty());
    let conflicted = conflicted.map(str::to_owned).collect();
    let conflicts = lines.filter(|line| line.starts_with("CONFLICT"));
    Ok(Some(Merged {
        clean,
        tree,
        conflicted,
        conflicts: conflicts.map(str::to_owned).collect(),
    }))
}

/// Returns the tree of `head`, as git's own reads it.
fn tree_of(root: &Path, head: &str, fix: &str) -> Result<String, Failure> {
    let tree = own(
        root,
        None,
        &["rev-parse", "--verify", &format!("{head}^{{tree}}")],
    )?;
    let what = format!("read the tree of the head `{head}`");
    Ok(answered(tree, &what, fix)?.trim().to_owned())
}

/// Returns what `id` names in the checkout, by its kind, as git's own reads it: a tag that names a commit is a tag.
fn named(root: &Path, id: &str) -> Result<Named, Failure> {
    let kind = own(root, None, &["cat-file", "-t", id])?;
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

/// Runs git with `words` at `root` as git's own, the one way in which a commit, a tree, a merge or a difference is read for a judgement here, and returns what it said. A merge or a difference reads the attributes of files from `attributes`, the commit of `main` that it merges with, and never from the working tree, which a change can set; a call that reads none is given none.
///
/// Git reads none of the settings of the machine or of the user, neither their settings nor their attributes, which may give a file to a merge driver, as to git's own `union`, or change a merge with no driver, as `merge.directoryRenames` does; none that a calling process gives, by `git -c`, another tree's attributes or other replaced objects; and no replaced object and no graft, which make an id another commit. Still in force are the checkout's own settings, in `.git/config` and a worktree's `config.worktree`, and its `.git/info/attributes`; and git's version, 2.43 or later: git older than 2.41 refuses `--attr-source`, and its merge crashes with it until 2.43.
///
/// It fails closed. Git reads `safe.directory` from the settings of the machine and of the user alone, so it refuses this in a checkout that another account owns; and it fetches nothing with the user's settings, so a checkout that lacks objects, and reaches `origin` only through such a setting, cannot merge. Each is a failure.
fn own(root: &Path, attributes: Option<&str>, words: &[&str]) -> Result<Said, Failure> {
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
    if let Some(commit) = attributes {
        git.arg(format!("--attr-source={commit}"));
    }
    ran(git, root, words)
}

/// Runs `git` with `words` at `root`, in the C locale, and returns what it said. Git's lines on a conflict are known by their first word, which a translation of git would change.
fn ran(mut git: Command, root: &Path, words: &[&str]) -> Result<Said, Failure> {
    let said = git
        .env("LC_ALL", "C")
        .args(words)
        .current_dir(root)
        .output();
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
