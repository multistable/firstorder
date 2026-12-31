// SPDX-License-Identifier: Apache-2.0
//! The forge on GitHub: one question to its REST API for each pull asked, none a second time, and none after GitHub itself failed one. Each question is the program's one call outward to the forge, and a span of its own.

use std::fmt::{self, Display, Formatter};
use std::time::Duration;

use bytes::Bytes;
use http::header::{AUTHORIZATION, USER_AGENT};
use http::{HeaderMap, HeaderName, HeaderValue, Uri};
use landing_domain::Said;
use landing_ports::{Failed, Forge, Unreadable};
use outward::{Outward, Question, Redirects, called, may_be_asked};
use wire::landing::{EventName, ForgeFailure, PullFound, PullRef};

use crate::deliveries::said;
use crate::failure::{Unanswered, failure};
use crate::pull::found;

/// The address of GitHub's REST API.
pub const ADDRESS: &str = "https://api.github.com";

/// The header that says which version of its REST API GitHub is asked by.
const VERSIONED: HeaderName = HeaderName::from_static("x-github-api-version");

/// The version of GitHub's REST API that the adapter reads, which GitHub keeps for two years after a newer one.
const VERSION: HeaderValue = HeaderValue::from_static("2022-11-28");

/// Who asks, which GitHub's REST API wants said, and refuses a question that does not say it.
const ASKER: HeaderValue = HeaderValue::from_static("firstorder");

/// How long GitHub has for one pull, from the first look for its server to the last byte of its answer, a redirect among it. It is well short of what the engine gives one asking for all of a card's pulls, so that a GitHub that does not answer is said to be what failed.
const LONGEST: Duration = Duration::from_secs(30);

/// How many bytes of an answer are read at the most: 1 MiB. A pull's answer is tens of thousands, with a text that GitHub keeps short; past this it is no pull's, and the program's memory is not its sender's to fill.
const GREATEST: usize = 1024 * 1024;

/// The forge, read on GitHub, as one account sees it.
///
/// Its `Debug` writes no token: the header that holds it is marked as one that is not written.
#[derive(Clone, Debug)]
pub struct GitHub {
    /// What asks.
    outward: Outward,
    /// The address of the REST API, with no `/` at its end.
    address: String,
    /// The headers of each question, the account's token among them where there is one.
    headers: HeaderMap,
}

/// Why GitHub's client could not be made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unbuilt {
    /// The token holds a character that no header of HTTP may hold, as a control character, a line's end among them. The token is not kept, so that no error writes it.
    Token,
    /// The client cannot be made of what it was given, as the sentence says: an address that may not be asked, or no roots of trust on this machine.
    Client(String),
}

impl Display for Unbuilt {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Token => formatter.write_str(
                "The token holds a character that no header of HTTP may hold, as a control character or a line's end",
            ),
            Self::Client(said) => write!(formatter, "GitHub's client could not be made: {said}"),
        }
    }
}

impl GitHub {
    /// Returns the forge at `address`, [`ADDRESS`] for GitHub itself, asked as the account whose token is `token`, or by no account where it is none.
    ///
    /// # Errors
    ///
    /// [`Unbuilt::Token`] where `token` holds a character that no header may hold; [`Unbuilt::Client`] where `address` is none of `https`, nor of `http` at a loopback address written as an address, so that a token could be read on the way, where it names a user, or where this machine has no roots of trust.
    pub fn new(address: &str, token: Option<String>) -> Result<Self, Unbuilt> {
        let mut headers = HeaderMap::from_iter([(VERSIONED, VERSION), (USER_AGENT, ASKER)]);
        if let Some(token) = token {
            let mut bearer =
                HeaderValue::try_from(format!("Bearer {token}")).map_err(|_| Unbuilt::Token)?;
            bearer.set_sensitive(true);
            headers.insert(AUTHORIZATION, bearer);
        }
        if !address.parse().is_ok_and(|address| may_be_asked(&address)) {
            return Err(Unbuilt::Client(
                "its address is none of https, nor of http at a loopback address, written as an address, or it names a user".to_owned(),
            ));
        }
        Ok(Self {
            outward: Outward::new().map_err(|none| Unbuilt::Client(none.to_string()))?,
            address: address.trim_end_matches('/').to_owned(),
            headers,
        })
    }

    /// Returns what GitHub holds of `pull`, asked once, or why it gave none, a limit kept apart. Where GitHub is asked, the asking is in a span of its own, named by its path's template, which names no pull and no account.
    ///
    /// An answer that did not come whole in time is one of a forge that did not answer; and one that is too long is read by its status, as GitHub may say with a long page that it cannot answer, and else is one that the adapter cannot read.
    async fn one(&self, pull: &PullRef) -> Result<PullFound, Unanswered> {
        let Some(address) = self.address(pull) else {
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
        match answer {
            Ok(answer) if answer.status.is_success() => {
                found(pull, &answer.body).map_err(Unanswered::Failed)
            }
            Ok(answer) => Err(failure(answer.status, &answer.headers, &answer.body)),
            Err(outward::Unanswered::TooLong { status, headers }) if !status.is_success() => {
                Err(failure(status, &headers, &[]))
            }
            Err(outward::Unanswered::TooLong {
                status: _,
                headers: _,
            }) => Err(Unanswered::Failed(ForgeFailure::Unreadable)),
            Err(
                outward::Unanswered::Address
                | outward::Unanswered::Late
                | outward::Unanswered::Unreachable
                | outward::Unanswered::Unbelieved,
            ) => Err(Unanswered::Failed(ForgeFailure::Unreachable)),
        }
    }

    /// Returns the address of `pull` on GitHub's REST API, or none where its repository's name holds a character that no name on GitHub holds, so that GitHub can hold no such pull.
    fn address(&self, pull: &PullRef) -> Option<Uri> {
        let named = pull
            .repository
            .as_str()
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "-._/".contains(character));
        let address = format!(
            "{}/repos/{}/pulls/{}",
            self.address, pull.repository, pull.number
        );
        named.then_some(address)?.parse().ok()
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

    fn told(&self, event: &EventName, body: &str) -> Result<Said, Unreadable> {
        said(event, body.as_bytes())
    }
}
