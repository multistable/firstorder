// SPDX-License-Identifier: Apache-2.0
//! Whether an installation covers a repository, in GitHub's words: what it is asked with, the token of its answer, which is to be ended, and when what it says that the token opens is believed.

use std::collections::BTreeMap;

use landing_domain::{AskedRepository, CoveredRepository, ForgeToken, RepositoryId};
use landing_ports::{Failed, Uncovered};
use serde::Deserialize;
use serde_json::{Value, json};
use wire::Time;
use wire::landing::{BranchName, Login, RepositoryName};

use super::SELECTED;

/// The one right that the token is asked for with, as GitHub names it, with its level: GitHub gives it with every token, and no token has less.
const METADATA: (&str, &str) = ("metadata", "read");

/// The token of GitHub's answer, read apart from what it opens, so that it can be ended whatever the rest of the answer says.
#[derive(Deserialize)]
struct Given {
    /// Its text.
    token: String,
}

/// What GitHub's answer says that the token opens. Each may be left out by the shape that GitHub publishes, and then nothing is believed.
#[derive(Deserialize)]
struct Opens {
    /// Its rights, each with its level.
    permissions: Option<BTreeMap<String, String>>,
    /// Whether it opens the repositories that were selected, or all that the installation covers, by GitHub's word for each.
    repository_selection: Option<String>,
    /// The repositories that it opens.
    repositories: Option<Vec<Opened>>,
}

/// A repository that the token opens, of which only these fields are read.
#[derive(Deserialize)]
struct Opened {
    /// Its number.
    id: u64,
    /// Its name, its owner's first.
    full_name: RepositoryName,
    /// Its default branch.
    default_branch: BranchName,
    /// Whether it is private.
    private: bool,
}

/// Returns what GitHub is asked for the token with: `repository` alone, and [`METADATA`] alone. GitHub takes a repository's name without its owner, and would answer of the repository of that name in the installation's own account; so it is none where `repository` is named under another owner than `account`, whatever the case of the letters.
pub(super) fn asked_with(repository: &AskedRepository, account: &Login) -> Option<Value> {
    let (right, level) = METADATA;
    let permissions = json!({right: level});
    match repository {
        AskedRepository::Named(name) => {
            let (owner, own) = name.as_str().split_once('/')?;
            owner
                .eq_ignore_ascii_case(account.as_str())
                .then(|| json!({"permissions": permissions, "repositories": [own]}))
        }
        AskedRepository::Numbered(id) => {
            Some(json!({"permissions": permissions, "repository_ids": [id.get()]}))
        }
    }
}

/// Returns the token that `answer` gives, or none where none reads there, by what [`ForgeToken::read`] refuses of a session's token too. It ends at `at`, the time now, since it is ended as soon as it is read: when GitHub would end it is not looked for, so that an answer that does not say leaves no token behind.
pub(super) fn token(answer: &[u8], at: Time) -> Option<ForgeToken> {
    let given: Given = serde_json::from_slice(answer).ok()?;
    ForgeToken::read(given.token, at)
}

/// Returns the repository that `answer` says that the token opens, where it is the one that was `asked` for and the token opens nothing beside it.
///
/// # Errors
///
/// [`Uncovered::NotAsAsked`] where the token opens anything else or more, or the answer does not say what it opens; and [`Failed::Unreadable`] where the answer is of another form.
pub(super) fn believed(
    answer: &[u8],
    asked: &AskedRepository,
) -> Result<CoveredRepository, Uncovered> {
    let opens: Opens =
        serde_json::from_slice(answer).map_err(|_| Uncovered::Failed(Failed::Unreadable))?;
    opens
        .one()
        .filter(|repository| asked.is(repository))
        .ok_or(Uncovered::NotAsAsked)
}

impl Opens {
    /// Returns the one repository that the token opens, where it opens one alone, by GitHub's word for those that were selected, with [`METADATA`] and no other right.
    fn one(self) -> Option<CoveredRepository> {
        let selected = self.repository_selection? == SELECTED;
        let rights = self.permissions?;
        let rights = rights
            .iter()
            .map(|(name, level)| (name.as_str(), level.as_str()));
        let [opened] = <[Opened; 1]>::try_from(self.repositories?).ok()?;
        (selected && rights.eq([METADATA])).then(|| CoveredRepository {
            id: RepositoryId::numbered(opened.id),
            name: opened.full_name,
            default_branch: opened.default_branch,
            private: opened.private,
        })
    }
}
