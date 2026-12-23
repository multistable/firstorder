// SPDX-License-Identifier: Apache-2.0
//! The forge on GitHub: one question to its REST API for each pull asked, none a second time, and none after GitHub itself failed one.

use std::fmt::{self, Display, Formatter};
use std::time::Duration;

use http::{HeaderName, HeaderValue};
use http_body_util::BodyExt;
use landing_ports::Forge;
use octocrab::Octocrab;
use wire::landing::{ForgeFailure, PullFound, PullRef};

use crate::failure::{Unanswered, failure};
use crate::pull::found;

/// The address of GitHub's REST API.
pub const ADDRESS: &str = "https://api.github.com";

/// The version of GitHub's REST API that the adapter reads, which GitHub keeps for two years after a newer one.
const VERSION: &str = "2022-11-28";

/// How long a connection may take to open.
const CONNECT: Duration = Duration::from_secs(10);

/// How long GitHub may take to send each part of its answer, or to take each part of the question.
const READ_AND_WRITE: Duration = Duration::from_secs(30);

/// The forge, read on GitHub, as one account sees it.
#[derive(Clone, Debug)]
pub struct GitHub {
    /// GitHub's client, with no retry of its own.
    client: Octocrab,
}

/// Why GitHub's client could not be made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unbuilt {
    /// The token holds a character that no header of HTTP may hold, as a control character, a line's end among them. The token is not kept, so that no error writes it.
    Token,
    /// The client refused what it was given, as the sentence of its own error says: an address that is none, or no roots of trust on this machine.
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
    /// [`Unbuilt::Token`] where `token` holds a character that no header may hold, before the client sees it, since the client would panic on it; [`Unbuilt::Client`] where `address` is no address, or the client finds no roots of trust on this machine.
    pub fn new(address: &str, token: Option<String>) -> Result<Self, Unbuilt> {
        if token
            .as_ref()
            .is_some_and(|token| HeaderValue::from_str(&format!("Bearer {token}")).is_err())
        {
            return Err(Unbuilt::Token);
        }
        let unbuilt = |error: octocrab::Error| Unbuilt::Client(error.to_string());
        let builder = Octocrab::builder()
            .base_uri(address)
            .map_err(unbuilt)?
            .add_header(
                HeaderName::from_static("x-github-api-version"),
                VERSION.to_owned(),
            )
            .set_connect_timeout(Some(CONNECT))
            .set_read_timeout(Some(READ_AND_WRITE))
            .set_write_timeout(Some(READ_AND_WRITE));
        let client = match token {
            Some(token) => builder.personal_token(token).build(),
            None => builder.build(),
        }
        .map_err(unbuilt)?;
        Ok(Self { client })
    }

    /// Returns what GitHub holds of `pull`, asked once, or why it gave none, a limit kept apart.
    async fn one(&self, pull: &PullRef) -> Result<PullFound, Unanswered> {
        let Some(path) = path(pull) else {
            return Err(Unanswered::Failed(ForgeFailure::Missing));
        };
        let unreachable = |_| Unanswered::Failed(ForgeFailure::Unreachable);
        let answer = self.client._get(path).await.map_err(unreachable)?;
        let (parts, body) = answer.into_parts();
        let body = body.collect().await.map_err(unreachable)?.to_bytes();
        if !parts.status.is_success() {
            return Err(failure(parts.status, &parts.headers, &body));
        }
        found(pull, &body).map_err(Unanswered::Failed)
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
            failed = match &answer {
                Ok(_) | Err(ForgeFailure::Missing) => failed,
                Err(
                    failure @ (ForgeFailure::Refused
                    | ForgeFailure::Limited { until: _ }
                    | ForgeFailure::Unreachable
                    | ForgeFailure::Unreadable),
                ) => Some(failure.clone()),
            };
            found.push(answer);
        }
        found
    }
}

/// Returns the path of `pull` on GitHub's REST API, or none where its repository's name holds a character that no name on GitHub holds, so that GitHub can hold no such pull.
fn path(pull: &PullRef) -> Option<String> {
    let named = pull
        .repository
        .as_str()
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || "-._/".contains(character));
    named.then(|| format!("/repos/{}/pulls/{}", pull.repository, pull.number))
}
