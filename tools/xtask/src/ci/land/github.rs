// SPDX-License-Identifier: Apache-2.0
//! What `land` asks of GitHub, each through `gh`, which names the repository from the checkout's remote: the pull request, its files, comments, reviews, commits and threads, the run of `ci-ok` on its head, how far it is behind `main`, and the merge.

use std::path::Path;
use std::process::Command;

use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::finding::Failure;

/// A pull request, as the API gives it.
#[derive(Deserialize)]
pub(crate) struct Pull {
    /// `open` or `closed`.
    pub(crate) state: String,
    /// Whether it is a draft.
    pub(crate) draft: bool,
    /// Its title.
    pub(crate) title: String,
    /// Its description, or none.
    pub(crate) body: Option<String>,
    /// Who opened it, and how they stand to the repository.
    pub(crate) user: User,
    /// How its author stands to the repository: `OWNER`, `MEMBER` and others.
    pub(crate) author_association: String,
    /// The branch that it merges into.
    pub(crate) base: Branch,
    /// Its head.
    pub(crate) head: Branch,
}

/// An account.
#[derive(Deserialize)]
pub(crate) struct User {
    /// Its name.
    pub(crate) login: String,
}

/// One side of a pull request.
#[derive(Deserialize)]
pub(crate) struct Branch {
    /// The branch's name.
    #[serde(rename = "ref")]
    pub(crate) name: String,
    /// Its commit.
    pub(crate) sha: String,
}

/// A comment, or a review, by an account.
#[derive(Deserialize)]
pub(crate) struct Said {
    /// What it says, or none.
    pub(crate) body: Option<String>,
    /// How its author stands to the repository.
    pub(crate) author_association: String,
    /// When it was written, and when last changed: the same for a comment never edited.
    pub(crate) created_at: Option<String>,
    /// When it was last changed.
    pub(crate) updated_at: Option<String>,
    /// A review's verdict, such as `APPROVED`.
    pub(crate) state: Option<String>,
    /// The commit that a review was given on.
    pub(crate) commit_id: Option<String>,
}

/// Runs `gh` with `words` at `root`, and returns what it printed.
pub(crate) fn gh(root: &Path, words: &[&str]) -> Result<String, Failure> {
    let said = Command::new("gh").args(words).current_dir(root).output();
    let fails = |why: &str| {
        Failure::new(
            "gh",
            &format!("`gh {}` failed: {why}", words.join(" ")),
            "see that `gh` is signed in, and can reach GitHub",
        )
    };
    let said = said.map_err(|error| fails(&error.to_string()))?;
    if !said.status.success() {
        return Err(fails(String::from_utf8_lossy(&said.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&said.stdout).into_owned())
}

/// Returns the API's answer at `path`, read as `T`.
pub(crate) fn read<T: DeserializeOwned>(root: &Path, path: &str) -> Result<T, Failure> {
    let text = gh(root, &["api", path])?;
    serde_json::from_str(&text).map_err(|error| {
        Failure::new(
            "gh",
            &format!("the answer of `{path}` cannot be read: {error}"),
            "run it again",
        )
    })
}

/// Returns every item of the list at `path`, over all its pages.
pub(crate) fn list<T: DeserializeOwned>(root: &Path, path: &str) -> Result<Vec<T>, Failure> {
    let text = gh(root, &["api", "--paginate", path, "--jq", ".[]"])?;
    let items = text.lines().filter(|line| !line.trim().is_empty());
    let read = |line: &str| {
        serde_json::from_str(line).map_err(|error| {
            Failure::new(
                "gh",
                &format!("an item of `{path}` cannot be read: {error}"),
                "run it again",
            )
        })
    };
    items.map(read).collect()
}

/// Returns how many review threads of the pull request `number` are not resolved.
pub(crate) fn open_threads(root: &Path, number: u64) -> Result<usize, Failure> {
    let query = "query($owner: String!, $name: String!, $n: Int!) { repository(owner: $owner, name: $name) { pullRequest(number: $n) { reviewThreads(first: 100) { nodes { isResolved } } } } }";
    let number = format!("n={number}");
    let words = [
        "api",
        "graphql",
        "-F",
        "owner={owner}",
        "-F",
        "name={repo}",
        "-F",
        &number,
        "-f",
        &format!("query={query}"),
        "--jq",
        "[.data.repository.pullRequest.reviewThreads.nodes[] | select(.isResolved | not)] | length",
    ];
    let text = gh(root, &words)?;
    text.trim().parse().map_err(|_| {
        Failure::new(
            "gh",
            &format!("the review threads cannot be read: `{}`", text.trim()),
            "run it again",
        )
    })
}
