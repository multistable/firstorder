// SPDX-License-Identifier: Apache-2.0
//! GitHub's pull, as its REST API answers it, read into a pull as found.
//!
//! Only the fields that landing reads are read, and any other field is let pass, since GitHub adds fields as it grows. A value that landing does not know, a state or an account's type, makes the answer unreadable, so that it is never read as one that it is not.

use serde::Deserialize;
use wire::landing::{Account, BranchName, ForgeFailure, Login, PullFound, PullRef, PullState};

/// A pull, as GitHub answers `GET /repos/{owner}/{repo}/pulls/{number}`.
#[derive(Deserialize)]
struct Pull {
    /// Whether it is open or closed; a merged pull is closed.
    state: Standing,
    /// Whether it merged.
    merged: bool,
    /// Of a merged pull, the commit that its merge made.
    merge_commit_sha: Option<String>,
    /// Whether it is a draft.
    draft: bool,
    /// Where it was opened from.
    head: Head,
    /// Where it merges into.
    base: Base,
    /// Who opened it.
    user: User,
    /// Its text, which GitHub calls its body; null where it has none.
    body: Option<String>,
}

/// GitHub's state of a pull.
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Standing {
    /// Open.
    Open,
    /// Closed, merged or not.
    Closed,
}

/// Where a pull was opened from.
#[derive(Deserialize)]
struct Head {
    /// Its branch.
    #[serde(rename = "ref")]
    branch: String,
    /// Its latest commit.
    sha: String,
    /// The repository that its branch stands in; null where that repository was deleted.
    repo: Option<Repository>,
}

/// Where a pull merges into.
#[derive(Deserialize)]
struct Base {
    /// Its repository.
    repo: Repository,
}

/// A repository, by the id that stays with it through a rename.
#[derive(Deserialize)]
struct Repository {
    /// Its id.
    id: u64,
}

/// An account, by its login and its type.
#[derive(Deserialize)]
struct User {
    /// Its login.
    login: String,
    /// Whether it is a person's or a program's.
    #[serde(rename = "type")]
    kind: Kind,
}

/// GitHub's type of an account that opens a pull.
#[derive(Deserialize)]
enum Kind {
    /// A person's.
    User,
    /// A program's.
    Bot,
}

/// Reads `body`, GitHub's answer for `asked`, into the pull as found, or says that it cannot be read.
pub(crate) fn found(asked: &PullRef, body: &[u8]) -> Result<PullFound, ForgeFailure> {
    let pull: Pull = serde_json::from_slice(body).map_err(|_| ForgeFailure::Unreadable)?;
    let state = match (pull.state, pull.merged) {
        (Standing::Open, false) => PullState::Open,
        (Standing::Closed, true) => PullState::Merged {
            commit: read(pull.merge_commit_sha.as_deref().unwrap_or_default())?,
        },
        (Standing::Closed, false) => PullState::Closed,
        (Standing::Open, true) => return Err(ForgeFailure::Unreadable),
    };
    let login: Login = read(&pull.user.login)?;
    let fork = pull.head.repo.is_none_or(|own| own.id != pull.base.repo.id);
    Ok(PullFound {
        pull: asked.clone(),
        state,
        draft: pull.draft,
        latest: read(&pull.head.sha)?,
        branch: read::<BranchName>(&pull.head.branch)?,
        fork,
        author: match pull.user.kind {
            Kind::User => Account::Person(login),
            Kind::Bot => Account::Bot(login),
        },
        text: pull.body.unwrap_or_default(),
    })
}

/// Reads `text` as a name of the published language, or says that the answer cannot be read.
fn read<T: std::str::FromStr>(text: &str) -> Result<T, ForgeFailure> {
    text.parse().map_err(|_| ForgeFailure::Unreadable)
}
