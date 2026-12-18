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
    /// Its id in GitHub's graph, which the merge names.
    pub(crate) node_id: String,
    /// How many commits it holds.
    pub(crate) commits: usize,
    /// How many files it changes.
    pub(crate) changed_files: usize,
    /// GitHub's own verdict on whether it merges now: `clean`, `unstable`, `blocked`, `behind`, `dirty`, `draft`, `unknown` and others.
    pub(crate) mergeable_state: String,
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
    /// Who wrote it, or none where the account is gone.
    pub(crate) user: Option<User>,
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
    let asked = words.join(" ");
    let said = said.map_err(|error| {
        Failure::new(
            "gh",
            &format!("`gh {asked}` cannot be run: {error}"),
            "install `gh`, as `CONTRIBUTING.md` says",
        )
    })?;
    if !said.status.success() {
        let why = String::from_utf8_lossy(&said.stderr).trim().to_owned();
        // `gh api` ends GitHub's own words with the status, as `(HTTP 405)`; a `gh` that is signed out says so before it asks.
        // Bad credentials are a sign-in, in GraphQL's words or in an HTTP status.
        let signed_out = why.contains("gh auth login")
            || why.contains("(HTTP 401)")
            || why.contains("Bad credentials");
        let refused = !signed_out && (why.contains("GraphQL: ") || why.contains("(HTTP "));
        let (what, fix) = if refused {
            (
                format!("GitHub refused `gh {asked}`: {why}"),
                "Do what GitHub's words ask, and run it again.",
            )
        } else if signed_out {
            (
                format!("`gh` is not signed in to GitHub: {why}"),
                "Sign in with `gh auth login`, and run it again.",
            )
        } else {
            (
                format!("`gh {asked}` failed: {why}"),
                "See that `gh` can reach GitHub, and run it again.",
            )
        };
        return Err(Failure::new("gh", &what, fix));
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

/// Returns how many review threads of the pull request `number` are not resolved, having read them all.
pub(crate) fn open_threads(root: &Path, number: u64) -> Result<usize, Failure> {
    let query = "query($owner: String!, $name: String!, $n: Int!) { repository(owner: $owner, name: $name) { pullRequest(number: $n) { reviewThreads(first: 100) { totalCount nodes { isResolved } } } } }";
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
        ".data.repository.pullRequest.reviewThreads | \"\\(.totalCount) \\(.nodes | length) \\([.nodes[] | select(.isResolved | not)] | length)\"",
    ];
    let text = gh(root, &words)?;
    let counts: Vec<usize> = text
        .split_whitespace()
        .filter_map(|word| word.parse().ok())
        .collect();
    match counts.as_slice() {
        [all, read, open] if all == read => Ok(*open),
        [all, read, _] => Err(short("the review threads", *read, *all)),
        _ => Err(Failure::new(
            "gh",
            &format!("the review threads cannot be read: `{}`", text.trim()),
            "run it again",
        )),
    }
}

/// Returns the failure of a list of `what` that GitHub gave short: `read` of `all`.
pub(crate) fn short(what: &str, read: usize, all: usize) -> Failure {
    Failure::new(
        "gh",
        &format!(
            "GitHub gave {read} of the {all} items of {what}, and `land` judges a list only whole."
        ),
        "Ask the maintainer: a list this long is past what `land` reads.",
    )
}

/// Returns the no-reply address of the account that `gh` is signed in as, from GitHub's own answer: `<id>+<login>@users.noreply.github.com`.
pub(crate) fn noreply(root: &Path) -> Result<String, Failure> {
    let me: serde_json::Value = read(root, "user")?;
    let id = me.get("id").and_then(serde_json::Value::as_u64);
    let login = me.get("login").and_then(serde_json::Value::as_str);
    match (id, login) {
        (Some(id), Some(login)) => Ok(format!("{id}+{login}@users.noreply.github.com")),
        _ => Err(Failure::new(
            "gh",
            "GitHub's answer for the signed-in account names no id or login.",
            "Sign in with `gh auth login`, and run it again.",
        )),
    }
}

/// Merges `pull` by squash at the head that was judged, with `title`, `body` and the author's address `email`, and returns the merge's commit. Each value goes as a raw field, so that it stays data.
pub(crate) fn merge(
    root: &Path,
    pull: &Pull,
    title: &str,
    body: &str,
    email: &str,
) -> Result<String, Failure> {
    let query = "mutation($id: ID!, $head: GitObjectID!, $title: String!, $body: String!, $email: String!) { mergePullRequest(input: { pullRequestId: $id, expectedHeadOid: $head, mergeMethod: SQUASH, commitHeadline: $title, commitBody: $body, authorEmail: $email }) { pullRequest { mergeCommit { oid } } } }";
    let fields = [
        format!("query={query}"),
        format!("id={}", pull.node_id),
        format!("head={}", pull.head.sha),
        format!("title={title}"),
        format!("body={body}"),
        format!("email={email}"),
    ];
    let mut words = vec!["api", "graphql"];
    for field in &fields {
        words.extend(["-f", field.as_str()]);
    }
    words.extend(["--jq", ".data.mergePullRequest.pullRequest.mergeCommit.oid"]);
    Ok(gh(root, &words)?.trim().to_owned())
}
