// SPDX-License-Identifier: Apache-2.0
//! The change: what the checkout holds beside the commit where its branch left `main`, and the trailers that the branch's commits say.

use std::path::Path;
use std::process::Command;

use crate::finding::Failure;
use crate::tool::inside;

/// The branch that a change is made against.
const MAIN: &str = "origin/main";

/// A change.
pub(crate) struct Change<'a> {
    /// The repository's root.
    root: &'a Path,
    /// The commit that it starts from.
    base: String,
}

impl<'a> Change<'a> {
    /// Returns the change of the checkout at `root`.
    pub(crate) fn of(root: &'a Path) -> Result<Self, Failure> {
        let base = git(root, &["merge-base", "HEAD", MAIN])?;
        let base = base.trim().to_owned();
        Ok(Self { root, base })
    }

    /// Returns what the file at `path` held where the change starts, or nothing where it was not there.
    pub(crate) fn before(&self, path: &str) -> Result<Option<String>, Failure> {
        if self.held(path)?.is_empty() {
            return Ok(None);
        }
        git(self.root, &["show", &format!("{}:{path}", self.base)]).map(Some)
    }

    /// Returns each file of `pathspecs` that the base holds and that the change alters or deletes, or that it adds, committed or not.
    pub(crate) fn files(&self, pathspecs: &[&str]) -> Result<Vec<String>, Failure> {
        let changed = [
            "diff",
            "--name-only",
            "--no-renames",
            "-z",
            &self.base,
            "--",
        ];
        let added = ["ls-files", "--others", "--exclude-standard", "-z", "--"];
        let mut files = Vec::new();
        for words in [&changed[..], &added[..]] {
            let listed = git(self.root, &[words, pathspecs].concat())?;
            let named = listed.split('\0').filter(|file| !file.is_empty());
            files.extend(named.map(str::to_owned));
        }
        files.sort();
        Ok(files)
    }

    /// Returns each file at `path`, or below it, that the base holds.
    pub(crate) fn held(&self, path: &str) -> Result<Vec<String>, Failure> {
        let words = ["ls-tree", "-r", "-z", "--name-only", &self.base, path];
        let listed = git(self.root, &words)?;
        let named = listed.split('\0').filter(|file| !file.is_empty());
        Ok(named.map(str::to_owned).collect())
    }

    /// Returns whether a commit of the change says the trailer `key` of `what`, with a reason after it.
    pub(crate) fn says(&self, key: &str, what: &str) -> Result<bool, Failure> {
        let form = format!("--format=%(trailers:key={key},valueonly,unfold)");
        let range = format!("{}..HEAD", self.base);
        let said = git(self.root, &["log", &form, &range])?;
        Ok(said.lines().any(|line| {
            let reason = line
                .strip_prefix(what)
                .and_then(|rest| rest.strip_prefix(' '));
            reason.is_some_and(|reason| !reason.trim().is_empty())
        }))
    }
}

/// Runs git at `root`, and returns what it printed.
fn git(root: &Path, words: &[&str]) -> Result<String, Failure> {
    let fails = |what: &str| {
        let line = words.join(" ");
        let fix =
            format!("run `git fetch origin`, so that `{MAIN}` and the commits since are here");
        Failure::new("git", &format!("`git {line}` failed: {what}"), &fix)
    };
    let mut git = Command::new("git");
    inside(&mut git, root);
    let said = git.args(words).current_dir(root).output();
    let said = said.map_err(|error| fails(&error.to_string()))?;
    if !said.status.success() {
        return Err(fails(String::from_utf8_lossy(&said.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&said.stdout).into_owned())
}
