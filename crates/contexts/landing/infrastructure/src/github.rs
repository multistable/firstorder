// SPDX-License-Identifier: Apache-2.0
//! The forge on GitHub: one question to its REST API for each pull asked, none a second time, and none after GitHub itself failed one. Each question is one call outward, and a span of its own.

use std::fmt::{self, Display, Formatter};
use std::time::Duration;

use bytes::Bytes;
use http::header::{AUTHORIZATION, USER_AGENT};
use http::{HeaderMap, HeaderName, HeaderValue, Uri};
use landing_domain::{OnPull, Said};
use landing_ports::{Failed, Forge, Unreadable};
use outward::{Outward, Question, Redirects, called, may_be_asked};
use wire::landing::{
    BranchName, EventName, ForgeFailure, Login, PullFound, PullRef, RepositoryName,
};

use crate::deliveries::said;
use crate::failure::{Unanswered, succeeded};
use crate::pull::found;

/// The address of GitHub's REST API.
pub const ADDRESS: &str = "https://api.github.com";

/// The header that says which version of its REST API GitHub is asked by.
const VERSIONED: HeaderName = HeaderName::from_static("x-github-api-version");

/// The version of GitHub's REST API that the adapter reads, which GitHub keeps for two years after a newer one.
const VERSION: HeaderValue = HeaderValue::from_static("2022-11-28");

/// Who asks, which GitHub's REST API wants said, and refuses a question that does not say it.
const ASKER: HeaderValue = HeaderValue::from_static("firstorder");

/// How long GitHub has for one question, a pull's and a token's among them, from the first look for its server to the last byte of its answer, a redirect among it. It is well short of what the engine gives one asking for all of a card's pulls, so that a GitHub that does not answer is said to be what failed.
pub(crate) const LONGEST: Duration = Duration::from_secs(30);

/// How many bytes of an answer are read at the most: 1 MiB. A pull's answer is tens of thousands, with a text that GitHub keeps short; past this it is no pull's, nor what stands on one, which is asked for without a word that anybody wrote; and the program's memory is not its sender's to fill.
pub(crate) const GREATEST: usize = 1024 * 1024;

/// The forge, read on GitHub, as one account sees it.
///
/// Its `Debug` writes no token: the header that holds it is marked as one that is not written.
#[derive(Clone, Debug)]
pub struct GitHub {
    /// What asks.
    pub(crate) outward: Outward,
    /// The address of the REST API, with no `/` at its end.
    pub(crate) address: String,
    /// The headers of each question, the account's token among them where there is one.
    pub(crate) headers: HeaderMap,
}

/// Why what asks GitHub could not be made: the forge, the tokens of the program's app, or the exchange (of a code).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unbuilt {
    /// The token holds a character that no header of HTTP may hold, as a control character, a line's end among them. The token is not kept, so that no error writes it.
    Token,
    /// The address may not be asked: it is none of `https`, nor of `http` at a loopback address written as an address, or it names a user. The address is not kept, so that no error writes it.
    Address,
}

impl Display for Unbuilt {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Token => formatter.write_str(
                "The token holds a character that no header of HTTP may hold, as a control character or a line's end",
            ),
            Self::Address => formatter.write_str(
                "GitHub's client could not be made: its address is none of https, nor of http at a loopback address, written as an address, or it names a user",
            ),
        }
    }
}

impl GitHub {
    /// Returns the forge at `address`, [`ADDRESS`] for GitHub itself, asked by `outward`, as the account whose token is `token`, or by no account where it is none.
    ///
    /// # Errors
    ///
    /// [`Unbuilt::Token`] where `token` holds a character that no header may hold; [`Unbuilt::Address`] where `address` is none of `https`, nor of `http` at a loopback address written as an address, so that a token could be read on the way, or where it names a user.
    pub fn new(outward: Outward, address: &str, token: Option<String>) -> Result<Self, Unbuilt> {
        let mut headers = headers();
        if let Some(token) = token {
            headers.insert(AUTHORIZATION, bearer(&token).ok_or(Unbuilt::Token)?);
        }
        Ok(Self {
            outward,
            address: asked_at(address)?,
            headers,
        })
    }

    /// Returns what GitHub holds of `pull`, asked once, or why it gave none, a limit kept apart. Where GitHub is asked, the asking is in a span of its own, named by its path's template, which names no pull and no account.
    async fn one(&self, pull: &PullRef) -> Result<PullFound, Unanswered> {
        let Some(address) = self.address(&pull.repository, &format!("pulls/{}", pull.number))
        else {
            return Err(Unanswered::Failed(ForgeFailure::Missing));
        };
        let answer = self
            .outward
            .ask(Question {
                called: called!(GET, "/repos/{owner}/{repo}/pulls/{pull_number}"),
                address,
                headers: self.headers.clone(),
                body: Bytes::new(),
                longest: LONGEST,
                greatest: GREATEST,
                // GitHub leads a renamed repository's pull on to its path today, on the same server.
                redirects: Redirects::OnceOnTheSameServer,
            })
            .await;
        found(pull, &succeeded(answer)?.body).map_err(Unanswered::Failed)
    }

    /// Returns the address of `path` under `repository` on GitHub's REST API, or of the repository itself where `path` is empty, or none where the repository's name holds a character that no name on GitHub holds, so that GitHub can hold no such repository.
    pub(crate) fn address(&self, repository: &RepositoryName, path: &str) -> Option<Uri> {
        let named = repository
            .as_str()
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "-._/".contains(character));
        let address = format!("{}/repos/{repository}/{path}", self.address);
        named.then_some(address.trim_end_matches('/'))?.parse().ok()
    }
}

/// Returns the headers of every question to GitHub: the version of its REST API, and who asks.
pub(crate) fn headers() -> HeaderMap {
    HeaderMap::from_iter([(VERSIONED, VERSION), (USER_AGENT, ASKER)])
}

/// Returns what a question's `authorization` holds whose bearer's token is `token`, marked as a header that nothing writes; or none where `token` holds a character that no header may hold.
pub(crate) fn bearer(token: &str) -> Option<HeaderValue> {
    let mut bearer = HeaderValue::try_from(format!("Bearer {token}")).ok()?;
    bearer.set_sensitive(true);
    Some(bearer)
}

/// Returns `address`, that of a REST API, with no `/` at its end.
///
/// # Errors
///
/// [`Unbuilt::Address`] where `address` may not be asked, as [`GitHub::new`] says.
pub(crate) fn asked_at(address: &str) -> Result<String, Unbuilt> {
    if address.parse().is_ok_and(|address| may_be_asked(&address)) {
        Ok(address.trim_end_matches('/').to_owned())
    } else {
        Err(Unbuilt::Address)
    }
}

impl Forge for GitHub {
    /// Asks for each pull in turn, until GitHub itself fails one: it refuses the token, says that it is limited, whether or not it says until when, does not answer, or answers in a form that the adapter cannot read. Each pull after that is answered as the failed one was, and not asked, since GitHub may refuse for good a program that asks on through its limit, and its other failures are the forge's, not the pull's. A pull that GitHub does not hold is that pull's own answer, and the asking goes on.
    async fn read(&self, pulls: &[PullRef]) -> Vec<Result<PullFound, ForgeFailure>> {
        let mut found = Vec::with_capacity(pulls.len());
        let mut failed: Option<ForgeFailure> = None;
        for pull in pulls {
            let answer = match &failed {
                Some(failure) => Err(failure.clone()),
                None => self
                    .one(pull)
                    .await
                    .map_err(|unanswered| unanswered.failure()),
            };
            if let Err(failure) = &answer
                && Failed::of(failure).is_some()
            {
                failed = Some(failure.clone());
            }
            found.push(answer);
        }
        found
    }

    async fn of_branch(
        &self,
        repository: &RepositoryName,
        branch: &BranchName,
    ) -> Result<Vec<PullFound>, ForgeFailure> {
        let pulls = self.pulls_from(repository, branch).await;
        pulls.map_err(|unanswered| unanswered.failure())
    }

    async fn on(&self, pull: &PullRef) -> Result<OnPull, ForgeFailure> {
        let stands = self.stands_on(pull).await;
        stands.map_err(|unanswered| unanswered.failure())
    }

    async fn may_write(
        &self,
        repository: &RepositoryName,
        person: &Login,
    ) -> Result<bool, ForgeFailure> {
        let writes = self.writes(repository, person).await;
        writes.map_err(|unanswered| unanswered.failure())
    }

    fn told(&self, event: &EventName, body: &str) -> Result<Said, Unreadable> {
        said(event, body.as_bytes())
    }
}
