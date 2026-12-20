// SPDX-License-Identifier: Apache-2.0
//! What `land` asks of git: whether a record of a commit other than the head counts for the head, which it does where git merges that commit with `main`, with no resolution by hand, into the head's tree.
//!
//! Every fact of the pull request is GitHub's, read through `gh`, and so are the three commits that this names: `main`'s, the head's and the record's, each by its full id. Git gives their objects alone, and those are GitHub's wherever they were fetched from, since an object is named by its id: a commit's id names its tree and its parents, and so all that it holds. What the checkout lacks of them is fetched from `origin` by its id; a commit that cannot be had counts for nothing.
//!
//! The rule is from <https://github.com/multistable/kinegraph> at 5c02834e974e5facb296e7e423539c949ee75735, its `tools/xtask/src/land.rs`, by The kinegraph Authors.

use std::path::Path;

use crate::tool;

/// Whether the record of `read` counts for `head`: merging `read` with `main`, by git alone, gives the head's tree, so that the head differs from what was read by `main` and nothing else. A commit that cannot be had, and a merge that conflicts, count for nothing.
pub(super) fn merged_alone(root: &Path, main: &str, read: &str, head: &str) -> bool {
    // Git fetches what the checkout lacks of the two, and asks nothing of `origin` where it holds both whole. Where it cannot have one, the merge or the head's tree below fails.
    let fetch = [
        "fetch",
        "--quiet",
        "--no-tags",
        "--no-write-fetch-head",
        "origin",
        head,
        read,
    ];
    git(root, &fetch);
    let merged = git(
        root,
        &["merge-tree", "--write-tree", "--no-messages", main, read],
    );
    let tree = git(
        root,
        &["rev-parse", "--verify", &format!("{head}^{{tree}}")],
    );
    matches!((merged, tree), (Some(merged), Some(tree)) if merged == tree)
}

/// Returns what git printed, trimmed, or none where it failed: a merge that conflicts fails.
fn git(root: &Path, words: &[&str]) -> Option<String> {
    let said = tool::git(root, words).ok()?;
    Some(String::from_utf8_lossy(&said).trim().to_owned())
}
