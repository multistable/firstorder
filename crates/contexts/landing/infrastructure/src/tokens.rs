// SPDX-License-Identifier: Apache-2.0
//! The forge tokens (of an installation) on GitHub: one question to its REST API that mints one, asked as the program's app, and one that revokes one, asked by the token itself; and the two together, which say whether an installation covers a repository.

mod covered;

use std::collections::{BTreeMap, BTreeSet};

use bytes::Bytes;
use http::header::{AUTHORIZATION, CONTENT_TYPE};
use http::{HeaderMap, HeaderValue, StatusCode};
use landing_domain::{
    AskedRepository, CoveredRepository, ForgeRights, ForgeToken, InstallationId, RepositoryId,
    TokenRepositories,
};
use landing_ports::{Failed, ForgeTokens, Uncovered, Unminted, Unrevoked};
use outward::{Answer, Called, Outward, Question, Redirects, called};
use serde::Deserialize;
use serde_json::{Value, json};
use wire::Time;
use wire::access::Unsigned;
use wire::landing::Login;

use crate::Unbuilt;
use crate::failure::succeeded;
use crate::github::{LONGEST, asked_at, bearer, headers};
use crate::proof::{App, AppKey};

/// How many bytes of an answer that holds a token are read at the most: 4 MiB. GitHub describes each repository that the token opens whole, in some thousands of bytes, and one token opens 500 at the most.
const GREATEST_MINTED: usize = 4 * 1024 * 1024;

/// How many bytes of an answer to a revoke are read at the most: 64 KiB. One that did what was asked holds none, and any other a sentence.
const GREATEST_REVOKED: usize = 64 * 1024;

/// How long a token lasts, in seconds: an hour. GitHub's answer says when a token ends and not when it was made, and its documentation gives each one an hour, so when it was made is worked out from its end.
const LASTS_SECONDS: u32 = 60 * 60;

/// How many seconds after it was made a token is new: a minute. GitHub may answer a new token with 401 until each of its servers knows it, for which its own client for apps allows five seconds; the rest is for a clock that runs ahead of GitHub's.
const NEW_SECONDS: u32 = 60;

/// GitHub's word for a token that opens the repositories that were selected, and not all that the installation covers.
const SELECTED: &str = "selected";

/// The rights that write, as GitHub names them. Each but `metadata`, which GitHub gives with every token, is one that a build needs: to push and to merge, to open a pull request and to answer on it, and to read what the CI found and why.
const WRITING: [(&str, &str); 6] = [
    ("actions", "read"),
    ("checks", "read"),
    ("contents", "write"),
    ("metadata", "read"),
    ("pull_requests", "write"),
    ("statuses", "read"),
];

/// The rights that only read, as GitHub names them. The log of a CI's run is not among them.
const READING: [(&str, &str); 5] = [
    ("checks", "read"),
    ("contents", "read"),
    ("metadata", "read"),
    ("pull_requests", "read"),
    ("statuses", "read"),
];

/// GitHub's answer that holds a token, of which only these fields are read. What it opens may be left out by the shape that GitHub publishes, and a token whose answer leaves out its rights or its repositories is not taken.
#[derive(Deserialize)]
struct Minted {
    /// The token's text.
    token: String,
    /// When it ends.
    expires_at: Time,
    /// Its rights, each with its level.
    permissions: Option<BTreeMap<String, String>>,
    /// Whether it opens the repositories that were selected, or all that the installation covers, by GitHub's word for each.
    repository_selection: Option<String>,
    /// The repositories that it opens.
    repositories: Option<Vec<Opened>>,
}

/// A repository that a token opens, of which only its number is read.
#[derive(Deserialize)]
struct Opened {
    /// Its number.
    id: u64,
}

/// The forge tokens (of an installation) of the program's app at GitHub, whose key is a `K`. It keeps no token and no proof (of the app).
pub struct GitHubTokens<K> {
    /// What asks.
    outward: Outward,
    /// The address of the REST API, with no `/` at its end.
    address: String,
    /// The app, or none where the program was given no key of one.
    app: Option<App<K>>,
}

impl<K: AppKey> GitHubTokens<K> {
    /// Returns the tokens of `app` at `address`, [`ADDRESS`](crate::ADDRESS) for GitHub itself, asked for by `outward`. Where `app` is none they are only revoked.
    ///
    /// # Errors
    ///
    /// [`Unbuilt::Address`] where `address` may not be asked, as [`GitHub::new`](crate::GitHub::new) says.
    pub fn new(outward: Outward, address: &str, app: Option<App<K>>) -> Result<Self, Unbuilt> {
        Ok(Self {
            outward,
            address: asked_at(address)?,
            app,
        })
    }

    /// Asks `called` at `path` with `headers` and `body`, once, and reads no more than `greatest` bytes of its answer. No question is led on elsewhere, since each does what it is asked at the first address.
    async fn ask(
        &self,
        called: Called,
        path: &str,
        headers: HeaderMap,
        body: Bytes,
        greatest: usize,
    ) -> Result<Answer, outward::Unanswered> {
        let address = format!("{}{path}", self.address)
            .parse()
            .map_err(|_| outward::Unanswered::Address)?;
        let question = Question {
            called,
            address,
            headers,
            body,
            longest: LONGEST,
            greatest,
            redirects: Redirects::None,
        };
        self.outward.ask(question).await
    }

    /// Asks GitHub for a token of `installation` with `body`, once, by a proof (of the app) that is made at `at`, and returns the answer that says that it gave one.
    ///
    /// # Errors
    ///
    /// Why GitHub gave none, and never [`Uncovered::NotAsAsked`], which whoever reads the answer judges.
    async fn given(
        &self,
        installation: InstallationId,
        body: &Value,
        at: Time,
    ) -> Result<Answer, Uncovered> {
        let app = self.app.as_ref().ok_or(Uncovered::NoKey)?;
        let proof = app
            .proof(at)
            .await
            .map_err(|Unsigned| Uncovered::Unsigned)?;
        let mut headers = headers();
        headers.insert(AUTHORIZATION, bearer(&proof).ok_or(Uncovered::Unsigned)?);
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        let answer = self
            .ask(
                called!(POST, "/app/installations/{installation_id}/access_tokens"),
                &format!("/app/installations/{}/access_tokens", installation.get()),
                headers,
                body.to_string().into(),
                GREATEST_MINTED,
            )
            .await;
        if let Ok(answer) = &answer
            && answer.status == StatusCode::UNPROCESSABLE_ENTITY
        {
            // GitHub answers so where the installation does not cover a repository, or the app has not a right.
            return Err(Uncovered::NotCovered);
        }
        succeeded(answer).map_err(|unanswered| {
            Failed::of(&unanswered.failure())
                .map_or(Uncovered::InstallationRefused, Uncovered::Failed)
        })
    }

    /// Asks GitHub to end the token whose text is `token`, by the token itself, once, and returns what it answered; none where no header may hold the text, so that GitHub is not asked.
    async fn end(&self, token: &str) -> Option<Result<Answer, outward::Unanswered>> {
        let mut headers = headers();
        headers.insert(AUTHORIZATION, bearer(token)?);
        let answer = self
            .ask(
                called!(DELETE, "/installation/token"),
                "/installation/token",
                headers,
                Bytes::new(),
                GREATEST_REVOKED,
            )
            .await;
        Some(answer)
    }
}

impl<K: AppKey> ForgeTokens for GitHubTokens<K> {
    /// Asks GitHub for the token by the numbers of its repositories and by each of its rights, both always, since GitHub takes one that is left out for all of them; and takes the token only where the answer names those repositories and those rights again, and nothing beside them.
    async fn mint(
        &self,
        installation: InstallationId,
        repositories: &TokenRepositories,
        rights: ForgeRights,
        at: Time,
    ) -> Result<ForgeToken, Unminted> {
        let asked: BTreeSet<u64> = repositories.each().map(RepositoryId::get).collect();
        let rights = named(rights);
        let body = json!({"repository_ids": asked, "permissions": rights});
        let answer = self
            .given(installation, &body, at)
            .await
            .map_err(unminted)?;
        let unreadable = Unminted::Failed(Failed::Unreadable);
        let minted: Minted = serde_json::from_slice(&answer.body).map_err(|_| unreadable)?;
        if !minted.opens(&asked, &rights) {
            return Err(Unminted::NotAsAsked);
        }
        ForgeToken::read(minted.token, minted.expires_at).ok_or(unreadable)
    }

    /// Asks GitHub to end the token, by the token itself. GitHub refuses a token that it takes no more as it refuses any credentials, with 401, which is what was asked for; and it refuses so a token that it does not know yet, which only the token's age tells from the other.
    async fn revoke(&self, token: &ForgeToken, at: Time) -> Result<(), Unrevoked> {
        let unreadable = Unrevoked::Failed(Failed::Unreadable);
        let answer = self.end(token.reveal()).await.ok_or(unreadable)?;
        let Err(unanswered) = succeeded(answer) else {
            return Ok(());
        };
        match Failed::of(&unanswered.failure()) {
            Some(Failed::Refused) if is_new(token, at) => Err(Unrevoked::NotKnownYet),
            Some(Failed::Refused) => Ok(()),
            Some(
                failed @ (Failed::Limited { until: _ } | Failed::Unreachable | Failed::Unreadable),
            ) => Err(Unrevoked::Failed(failed)),
            // It says nothing of whether the token still opens anything.
            None => Err(unreadable),
        }
    }

    /// Asks GitHub for a token of that repository alone, with the right to read its metadata alone, ends the token, and only then judges what GitHub said that it opens. Where no token reads in the answer, nothing says what one opens, and nothing of the answer is judged.
    async fn covers(
        &self,
        installation: InstallationId,
        account: &Login,
        repository: &AskedRepository,
        at: Time,
    ) -> Result<CoveredRepository, Uncovered> {
        let body = covered::asked_with(repository, account).ok_or(Uncovered::NotCovered)?;
        let answer = self.given(installation, &body, at).await?;
        let token =
            covered::token(&answer.body, at).ok_or(Uncovered::Failed(Failed::Unreadable))?;
        // Whatever GitHub answers, it is not asked again: the token ends by itself within the hour, and nobody holds it.
        let _ = self.end(token.reveal()).await;
        covered::believed(&answer.body, repository)
    }
}

/// Returns why there is no token to mint where GitHub gave none for the reason `uncovered`. For a token that somebody is given, a repository that is not covered and an installation that the app may not use are one reason, that GitHub gives no such token.
const fn unminted(uncovered: Uncovered) -> Unminted {
    match uncovered {
        Uncovered::NoKey => Unminted::NoKey,
        Uncovered::Unsigned => Unminted::Unsigned,
        Uncovered::NotCovered | Uncovered::InstallationRefused => Unminted::NotGiven,
        Uncovered::NotAsAsked => Unminted::NotAsAsked,
        Uncovered::Failed(failed) => Unminted::Failed(failed),
    }
}

/// Returns whether `token` is new at `at`: made [`NEW_SECONDS`] before it at the most, as its end says.
fn is_new(token: &ForgeToken, at: Time) -> bool {
    let made = token.ends().minus_seconds(LASTS_SECONDS);
    at <= made.plus_seconds(NEW_SECONDS)
}

impl Minted {
    /// Returns whether the answer says that the token opens the repositories numbered `repositories` with `rights`, and nothing more and nothing less.
    fn opens(&self, repositories: &BTreeSet<u64>, rights: &BTreeMap<&str, &str>) -> bool {
        let (Some(given), Some(opened)) = (&self.permissions, &self.repositories) else {
            return false;
        };
        let given = given
            .iter()
            .map(|(name, level)| (name.as_str(), level.as_str()));
        let opened: BTreeSet<u64> = opened.iter().map(|one| one.id).collect();
        let selected = self
            .repository_selection
            .as_deref()
            .is_none_or(|word| word == SELECTED);
        given.eq(rights.iter().map(|(name, level)| (*name, *level)))
            && selected
            && opened == *repositories
    }
}

/// Returns `rights` as GitHub names them, each with its level.
fn named(rights: ForgeRights) -> BTreeMap<&'static str, &'static str> {
    match rights {
        ForgeRights::Writing => BTreeMap::from(WRITING),
        ForgeRights::Reading => BTreeMap::from(READING),
    }
}
