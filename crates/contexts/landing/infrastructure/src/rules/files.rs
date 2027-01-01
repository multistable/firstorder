// SPDX-License-Identifier: Apache-2.0
//! The files of a repository that say what guards it, each asked of GitHub once, at one commit: the workflows, and the owners file.

use bytes::Bytes;
use http::header::ACCEPT;
use http::{HeaderValue, StatusCode};
use landing_domain::guards::OwnersFile;
use landing_domain::workflows::{WorkflowRead, Workflows};
use outward::called;
use serde::Deserialize;
use wire::landing::{Commit, FilePath, RepositoryName};

use crate::failure::{Unanswered, succeeded};
use crate::github::GitHub;
use crate::standing::MISSING;
use crate::workflows;

use super::{encoded, owners, read_as, shown};

/// The folder that holds a repository's workflows, none of them in a folder below it.
const WORKFLOWS: &str = ".github/workflows";

/// The endings of a workflow's name.
const ENDINGS: [&str; 2] = ["yml", "yaml"];

/// The places of an owners file, in the order in which GitHub looks for it: it takes the first that it finds, and no other.
const OWNERS: [&str; 3] = [".github/CODEOWNERS", "CODEOWNERS", "docs/CODEOWNERS"];

/// The most entries of a folder that GitHub lists. A list of as many may leave others out, and is taken for one that was not read.
const MOST_ENTRIES: usize = 1_000;

/// How GitHub is asked for a file's own bytes, in place of a shape of its own that holds them.
const RAW: HeaderValue = HeaderValue::from_static("application/vnd.github.raw+json");

/// An entry of a folder.
#[derive(Deserialize)]
struct Entry {
    /// Its name.
    name: String,
    /// Its sort: `file`, or another, such as a link to one.
    #[serde(rename = "type")]
    sort: String,
}

/// A thing that was asked for by its path.
enum Found {
    /// It is not there.
    Missing,
    /// It may be there, and GitHub did not show it.
    NotShown,
    /// It holds this.
    Holds(Bytes),
}

/// The files of one repository at one commit.
pub(super) struct Files<'a> {
    /// The forge.
    forge: &'a GitHub,
    /// The same forge, asked for a file's own bytes.
    raw: GitHub,
    /// The repository.
    repository: &'a RepositoryName,
    /// The commit.
    commit: &'a Commit,
}

impl<'a> Files<'a> {
    /// Returns the files of `repository` at `commit`, asked of `forge`.
    pub(super) fn at(
        forge: &'a GitHub,
        repository: &'a RepositoryName,
        commit: &'a Commit,
    ) -> Self {
        let mut raw = forge.clone();
        raw.headers.insert(ACCEPT, RAW);
        Self {
            forge,
            raw,
            repository,
            commit,
        }
    }

    /// Returns the workflows, each read from its file. The repository has none where it has no folder of them, and one whose file was not shown, or did not read, is said as that.
    ///
    /// # Errors
    ///
    /// GitHub's own failure.
    pub(super) async fn workflows(&self) -> Result<Workflows, Unanswered> {
        let entries: Option<Vec<Entry>> = match self.ask(self.forge, WORKFLOWS).await? {
            Found::Missing => Some(Vec::new()),
            Found::NotShown => None,
            Found::Holds(body) => shown(read_as(&body))?,
        };
        let Some(entries) = entries.filter(|entries| entries.len() < MOST_ENTRIES) else {
            return Ok(Workflows::NotRead);
        };
        let mut read = Vec::new();
        for entry in entries {
            let ending = entry.name.rsplit_once('.').map(|(_, ending)| ending);
            if !ending.is_some_and(|ending| ENDINGS.contains(&ending)) {
                continue;
            }
            let Ok(path) = format!("{WORKFLOWS}/{}", entry.name).parse() else {
                return Ok(Workflows::NotRead);
            };
            read.push(self.workflow(&entry, path).await?);
        }
        Ok(Workflows::Read(read))
    }

    /// Returns the workflow that `entry` is, whose file is at `path`. What GitHub listed and does not show is not read, and never left out.
    async fn workflow(&self, entry: &Entry, path: FilePath) -> Result<WorkflowRead, Unanswered> {
        if entry.sort != "file" {
            return Ok(WorkflowRead::Unread(path));
        }
        let text = match self.ask(&self.raw, path.as_str()).await? {
            Found::Missing | Found::NotShown => return Ok(WorkflowRead::Unread(path)),
            Found::Holds(text) => text,
        };
        let read = workflows::read(path.clone(), &text);
        Ok(read.map_or(WorkflowRead::Unread(path), WorkflowRead::Whole))
    }

    /// Returns what the owners file says: the first of its places that holds one is asked for alone, and one that is not shown may be that one, so that nothing is asked after it.
    ///
    /// # Errors
    ///
    /// GitHub's own failure.
    pub(super) async fn owners(&self) -> Result<OwnersFile, Unanswered> {
        for place in OWNERS {
            let text = match self.ask(&self.raw, place).await? {
                Found::Missing => continue,
                Found::NotShown => return Ok(OwnersFile::NotRead),
                Found::Holds(text) => text,
            };
            return Ok(if owners::every_path(&text) {
                OwnersFile::EveryPath
            } else {
                place
                    .parse()
                    .map_or(OwnersFile::NotRead, OwnersFile::SomePaths)
            });
        }
        Ok(OwnersFile::Missing)
    }

    /// Asks `forge`, once, for what stands at `path` at the commit. It is missing by a 404 alone, since GitHub answers a 403 of what it holds and does not show.
    ///
    /// # Errors
    ///
    /// GitHub's own failure.
    async fn ask(&self, forge: &GitHub, path: &str) -> Result<Found, Unanswered> {
        let at = format!("contents/{}?ref={}", encoded(path), self.commit.as_str());
        let address = forge.address(self.repository, &at).ok_or(MISSING)?;
        let called = called!(GET, "/repos/{owner}/{repo}/contents/{path}");
        let answer = forge.get(called, address).await;
        if let Ok(answer) = &answer
            && answer.status == StatusCode::NOT_FOUND
        {
            return Ok(Found::Missing);
        }
        Ok(shown(succeeded(answer))?.map_or(Found::NotShown, |answer| Found::Holds(answer.body)))
    }
}
