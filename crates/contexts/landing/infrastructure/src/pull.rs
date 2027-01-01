// SPDX-License-Identifier: Apache-2.0
//! GitHub's pull, as its REST API answers it, read into a pull as found.
//!
//! Only the fields that landing reads are read, and any other field is let pass, since GitHub adds fields as it grows. A value that landing does not know, a state or an account's type, makes the answer unreadable, so that it is never read as one that it is not.

use serde::{Deserialize, Deserializer};
use wire::landing::{
    Account, BranchName, ForgeFailure, Login, PullFound, PullNumber, PullRef, PullState,
    RepositoryName,
};

/// How many pulls of one branch are asked for at once, which is the most that GitHub lists in one answer. A list of as many may go on, and so cannot be read as the whole.
pub(crate) const MOST_LISTED: usize = 100;

/// A pull, as GitHub answers `GET /repos/{owner}/{repo}/pulls/{number}`.
#[derive(Deserialize)]
struct One {
    /// Whether it merged.
    merged: Merged,
    /// What GitHub says of it in a list too.
    #[serde(flatten)]
    pull: Pull,
}

/// A pull, as GitHub lists it at `GET /repos/{owner}/{repo}/pulls`.
#[derive(Deserialize)]
struct Listed {
    /// Its number.
    number: PullNumber,
    /// When it merged; null where it did not.
    #[serde(deserialize_with = "given")]
    merged_at: Option<String>,
    /// What GitHub says of it by itself too.
    #[serde(flatten)]
    pull: Pull,
}

/// Whether a pull merged, which GitHub says of a pull by itself, and in a list by when it did.
#[derive(Clone, Copy, Deserialize)]
struct Merged(bool);

/// What GitHub says of a pull, by itself and in a list alike.
#[derive(Deserialize)]
struct Pull {
    /// Whether it is open or closed; a merged pull is closed.
    state: Standing,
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
    #[serde(deserialize_with = "given")]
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
    #[serde(deserialize_with = "given")]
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
    let One { merged, pull } =
        serde_json::from_slice(body).map_err(|_| ForgeFailure::Unreadable)?;
    pull.found(asked.clone(), merged)
}

/// Reads `body`, GitHub's list of the pulls from `branch` of `repository`, into those pulls as found, or says that it cannot be read.
///
/// A pull from a fork, or from a branch of another name, is none of them, whatever the list was asked for, since GitHub's documentation does not say that it leaves such a pull out.
pub(crate) fn listed(
    repository: &RepositoryName,
    branch: &BranchName,
    body: &[u8],
) -> Result<Vec<PullFound>, ForgeFailure> {
    let pulls: Vec<Listed> = serde_json::from_slice(body).map_err(|_| ForgeFailure::Unreadable)?;
    if pulls.len() >= MOST_LISTED {
        return Err(ForgeFailure::Unreadable);
    }
    let found = pulls.into_iter().map(|listed| {
        let pull = PullRef {
            repository: repository.clone(),
            number: listed.number,
        };
        listed.pull.found(pull, Merged(listed.merged_at.is_some()))
    });
    let asked = |found: &PullFound| !found.fork && found.branch == *branch;
    found
        .filter(|found| found.as_ref().map_or(true, asked))
        .collect()
}

impl Pull {
    /// Returns the pull as found under `asked`, which merged where `merged` says so, or says that it cannot be read.
    fn found(self, asked: PullRef, Merged(merged): Merged) -> Result<PullFound, ForgeFailure> {
        let state = match (self.state, merged) {
            (Standing::Open, false) => PullState::Open,
            (Standing::Closed, true) => PullState::Merged {
                commit: read(self.merge_commit_sha.as_deref().unwrap_or_default())?,
            },
            (Standing::Closed, false) => PullState::Closed,
            (Standing::Open, true) => return Err(ForgeFailure::Unreadable),
        };
        let login: Login = read(&self.user.login)?;
        let fork = self.head.repo.is_none_or(|own| own.id != self.base.repo.id);
        Ok(PullFound {
            pull: asked,
            state,
            draft: self.draft,
            latest: read(&self.head.sha)?,
            branch: read::<BranchName>(&self.head.branch)?,
            fork,
            author: match self.user.kind {
                Kind::User => Account::Person(login),
                Kind::Bot => Account::Bot(login),
            },
            text: self.body.unwrap_or_default(),
        })
    }
}

/// Reads a field that may be null and may not be left out: what GitHub leaves out is not known, and null is what it says.
pub(crate) fn given<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    field: D,
) -> Result<Option<T>, D::Error> {
    Option::deserialize(field)
}

/// Reads `text` as a name of the published language, or says that the answer cannot be read.
pub(crate) fn read<T: std::str::FromStr>(text: &str) -> Result<T, ForgeFailure> {
    text.parse().map_err(|_| ForgeFailure::Unreadable)
}
