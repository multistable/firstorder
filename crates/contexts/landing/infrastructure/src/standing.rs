// SPDX-License-Identifier: Apache-2.0
//! The questions that say what stands on a card's own pull, each put to GitHub once: the pulls of a branch, by its REST API; what stands on one of them, in one question to its GraphQL API, where its REST API would take one for each sort of thing; and whether a person may write, by its REST API.

use bytes::Bytes;
use form_urlencoded::Serializer;
use http::header::CONTENT_TYPE;
use http::{HeaderValue, StatusCode, Uri};
use landing_domain::OnPull;
use outward::{Answer, Called, Question, Redirects, called};
use serde::Deserialize;
use serde_json::json;
use wire::landing::{BranchName, ForgeFailure, Login, PullFound, PullRef, RepositoryName};

use crate::failure::{Unanswered, succeeded};
use crate::github::{GREATEST, GitHub, LONGEST};
use crate::on_pull::{QUERY, stands};
use crate::pull::{MOST_LISTED, listed};

/// A repository, or a pull of it, that GitHub cannot hold.
pub(crate) const MISSING: Unanswered = Unanswered::Failed(ForgeFailure::Missing);

/// What GitHub gives a person in a repository, of which only the base role is read.
#[derive(Deserialize)]
struct Permission {
    /// The base role that the person's own role comes to, whoever granted it.
    permission: Role,
}

/// A base role of GitHub's. Any other word makes the answer unreadable.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Role {
    /// It may do everything there.
    Admin,
    /// It may write, as a role that maintains may too.
    Write,
    /// It may read, as a role that triages may too.
    Read,
    /// It may do nothing.
    None,
}

impl GitHub {
    /// Returns the pulls that GitHub holds from `branch` of `repository` itself, in whatever state, asked once, or why it gave none.
    pub(crate) async fn pulls_from(
        &self,
        repository: &RepositoryName,
        branch: &BranchName,
    ) -> Result<Vec<PullFound>, Unanswered> {
        let (owner, _) = parted(repository)?;
        let query = Serializer::new(String::new())
            .append_pair("head", &format!("{owner}:{branch}"))
            .append_pair("state", "all")
            .append_pair("per_page", &MOST_LISTED.to_string())
            .finish();
        let address = self
            .address(repository, &format!("pulls?{query}"))
            .ok_or(MISSING)?;
        let answer = self
            .get(called!(GET, "/repos/{owner}/{repo}/pulls"), address)
            .await;
        listed(repository, branch, &succeeded(answer)?.body).map_err(Unanswered::Failed)
    }

    /// Returns what stands on `pull`, asked once, or why GitHub did not say. GitHub answers what it could not do with a success too, so the answer's own errors are read before what it holds.
    pub(crate) async fn stands_on(&self, pull: &PullRef) -> Result<OnPull, Unanswered> {
        let (owner, name) = parted(&pull.repository)?;
        let address = format!("{}/graphql", self.address)
            .parse()
            .map_err(|_| MISSING)?;
        let mut headers = self.headers.clone();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        let variables = json!({"owner": owner, "name": name, "number": pull.number.get()});
        let question = Question {
            called: called!(POST, "/graphql"),
            address,
            headers,
            body: json!({"query": QUERY, "variables": variables})
                .to_string()
                .into(),
            longest: LONGEST,
            greatest: GREATEST,
            redirects: Redirects::None,
        };
        let answer = succeeded(self.outward.ask(question).await)?;
        stands(&answer.headers, &answer.body)
    }

    /// Returns whether GitHub lets the person `person` write to `repository`, asked once, or why it did not say. A person whom it does not know there may not, and nor may one whose login holds a character that no login on GitHub holds, of whom it is not asked.
    pub(crate) async fn writes(
        &self,
        repository: &RepositoryName,
        person: &Login,
    ) -> Result<bool, Unanswered> {
        let known = person
            .as_str()
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "-_".contains(character));
        if !known {
            return Ok(false);
        }
        let address = self
            .address(repository, &format!("collaborators/{person}/permission"))
            .ok_or(MISSING)?;
        let called = called!(
            GET,
            "/repos/{owner}/{repo}/collaborators/{username}/permission"
        );
        let answer = self.get(called, address).await;
        if let Ok(answer) = &answer
            && answer.status == StatusCode::NOT_FOUND
        {
            return Ok(false);
        }
        let given: Permission = serde_json::from_slice(&succeeded(answer)?.body)
            .map_err(|_| Unanswered::Failed(ForgeFailure::Unreadable))?;
        Ok(match given.permission {
            Role::Admin | Role::Write => true,
            Role::Read | Role::None => false,
        })
    }

    /// Asks GitHub's REST API `called` at `address`, once, within the bounds of a pull's own question. GitHub leads a renamed repository's path on to its path today, on the same server.
    pub(crate) async fn get(
        &self,
        called: Called,
        address: Uri,
    ) -> Result<Answer, outward::Unanswered> {
        let question = Question {
            called,
            address,
            headers: self.headers.clone(),
            body: Bytes::new(),
            longest: LONGEST,
            greatest: GREATEST,
            redirects: Redirects::OnceOnTheSameServer,
        };
        self.outward.ask(question).await
    }
}

/// Returns the owner of `repository` and its name there.
fn parted(repository: &RepositoryName) -> Result<(&str, &str), Unanswered> {
    repository.as_str().split_once('/').ok_or(MISSING)
}
