// SPDX-License-Identifier: Apache-2.0
//! The forge on GitHub: one question to its REST API for each pull asked, none a second time, and none after GitHub itself failed one. Each question is the program's one call outward to the forge, and a span of its own.

use std::fmt::{self, Display, Formatter};
use std::time::Duration;

use http::{HeaderName, HeaderValue, Uri};
use http_body_util::BodyExt;
use landing_domain::Said;
use landing_ports::{Failed, Forge, Unreadable};
use octocrab::Octocrab;
use tracing::{Instrument as _, Span};
use wire::landing::{EventName, ForgeFailure, PullFound, PullRef};

use crate::deliveries::said;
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

/// The path of a pull on GitHub's REST API, as GitHub's documentation writes it, with no value of the pull asked: written once, for `PULL` and `CALLED`.
macro_rules! pull {
    () => {
        "/repos/{owner}/{repo}/pulls/{pull_number}"
    };
}

/// The path of a pull on GitHub's REST API, with no value of the pull asked: what a call's span says that it asked.
const PULL: &str = pull!();

/// The name of a call's span: its method and the template of its path, as OpenTelemetry's semantic conventions name the span of a client of HTTP whose template is known.
const CALLED: &str = concat!("GET ", pull!());

/// The forge, read on GitHub, as one account sees it.
#[derive(Clone, Debug)]
pub struct GitHub {
    /// GitHub's client, with no retry of its own.
    client: Octocrab,
    /// The name of the server that it asks, with no account or path of the address: what a call's span says that it asked.
    host: String,
    /// The port of the server that it asks, or its scheme's where the address names none.
    port: u16,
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
        // The client read the address already, so it is an address here.
        let server = address.parse::<Uri>().unwrap_or_default();
        let scheme = if server.scheme_str() == Some("http") {
            80
        } else {
            443
        };
        Ok(Self {
            client,
            host: server.host().unwrap_or_default().to_owned(),
            port: server.port_u16().unwrap_or(scheme),
        })
    }

    /// Returns what GitHub holds of `pull`, asked once, or why it gave none, a limit kept apart. Where GitHub is asked, the asking is in a span of its own.
    async fn one(&self, pull: &PullRef) -> Result<PullFound, Unanswered> {
        let Some(path) = path(pull) else {
            return Err(Unanswered::Failed(ForgeFailure::Missing));
        };
        self.asked(pull, path).instrument(self.span()).await
    }

    /// Returns the span of one call to GitHub, the forge's one call outward: named, and its fields named, as OpenTelemetry's semantic conventions name those of a client of HTTP, so named by its method and its path's template, `CALLED`. It names no pull and no account: in place of the address that was asked, `url.full`, it holds the template of its path, `url.template`. The answer's status and the failure's type are recorded on it once known.
    ///
    /// It is opened at `debug`, since a call outward is detail that an operator asks for, and a log line at `info` or above names what happened by an `event`.
    fn span(&self) -> Span {
        tracing::debug_span!(
            CALLED,
            "http.request.method" = "GET",
            "server.address" = self.host.as_str(),
            "server.port" = self.port,
            "url.template" = PULL,
            "http.response.status_code" = tracing::field::Empty,
            "error.type" = tracing::field::Empty,
        )
    }

    /// Returns what GitHub holds of `pull` at `path`, asked once, or why it gave none, and records on the span that the asking is in the status where one came, and the type of the failure where the request failed, the two that it reports: the status where it is no success, and `unreachable` where no answer came or its body failed as it was received. A success whose body the adapter cannot read is no failure of the request, which completed successfully, so the span records no failure's type for it, as the conventions ask; the call answers that the forge's answer is unreadable.
    async fn asked(&self, pull: &PullRef, path: String) -> Result<PullFound, Unanswered> {
        let span = Span::current();
        let unreachable = |_| {
            span.record("error.type", "unreachable");
            Unanswered::Failed(ForgeFailure::Unreachable)
        };
        let answer = self.client._get(path).await.map_err(unreachable)?;
        let (parts, body) = answer.into_parts();
        span.record("http.response.status_code", parts.status.as_u16());
        let body = body.collect().await.map_err(unreachable)?.to_bytes();
        if !parts.status.is_success() {
            span.record("error.type", parts.status.as_str());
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

/// Returns the path of `pull` on GitHub's REST API, or none where its repository's name holds a character that no name on GitHub holds, so that GitHub can hold no such pull.
fn path(pull: &PullRef) -> Option<String> {
    let named = pull
        .repository
        .as_str()
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || "-._/".contains(character));
    named.then(|| format!("/repos/{}/pulls/{}", pull.repository, pull.number))
}
