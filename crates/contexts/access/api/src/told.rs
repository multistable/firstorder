// SPDX-License-Identifier: Apache-2.0
//! What a person is told who was not signed in, which is one of a few things whatever the case: by the address that their browser is sent to, or by the answer to a page that asked. And the one log line that says which case it was.

use access_application::Failure;
use axum::http::header::LOCATION;
use axum::http::{HeaderValue, StatusCode};
use axum::response::Response;
use firstorder_http::{Stop, bug};
use wire::access::OrganisationId;
use wire::{Code, Refusal};

use crate::PAGE;
use crate::why::{NotBegun, store};

/// One case of why a person was not signed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Case {
    /// Its word, for the program's log alone: no person is told it.
    pub(crate) word: &'static str,
    /// What the person is told.
    pub(crate) told: Told,
}

impl Case {
    /// Returns the case that the log says as `word`, and that a person is told as `told`.
    pub(crate) const fn new(word: &'static str, told: Told) -> Self {
        Self { word, told }
    }
}

/// What a person is told who was not signed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Told {
    /// To start again, and to see that the organisation's id is right: their browser did not come back as the one that asked, or what the issuer gave does not say who they are. That there is no such organisation is told so too.
    Return,
    /// To ask an admin, or to give the code of their invitation: the issuer said who they are, and the organisation has nobody whom they could be signed in as.
    Member,
    /// That the issuer is away.
    Away,
    /// The same, of an issuer that refuses the program itself: that stays so until whoever runs the program mends it, and so the log line is an error.
    AwayUntilMended,
    /// That the store did not answer in time.
    Busy,
    /// That the program failed.
    Bug,
}

impl Told {
    /// Returns its code, and the reason beside it, where the code has more than one.
    pub(crate) const fn said(self) -> (Code, Option<&'static str>) {
        match self {
            Self::Return => (Code::NotSignedIn, Some("return")),
            Self::Member => (Code::NotSignedIn, Some("member")),
            Self::Away | Self::AwayUntilMended => (Code::Away, None),
            Self::Busy => (Code::Busy, None),
            Self::Bug => (Code::Bug, None),
        }
    }

    /// Returns the same as the query of the app's page of signing in writes it: the code as `refused`, and the reason as `reason`, where there is one.
    pub(crate) const fn query(self) -> &'static str {
        match self {
            Self::Return => "refused=not_signed_in&reason=return",
            Self::Member => "refused=not_signed_in&reason=member",
            Self::Away | Self::AwayUntilMended => "refused=away",
            Self::Busy => "refused=busy",
            Self::Bug => "refused=bug",
        }
    }
}

impl NotBegun {
    /// Returns the refusal of a page's request to sign in that did not begin, at `organisation`, where the request names one, and writes its log line; but for a `bug`, whose line is that of any request that the program failed.
    pub(crate) fn stop(&self, organisation: Option<&OrganisationId>) -> Stop {
        let case = self.case();
        let (message, fix) = match case.told {
            Told::Return => (
                "What the request gives as the organisation is no organisation's id.",
                "See that the organisation's id is right, and ask to sign in again.",
            ),
            Told::Member => (
                "What the request gives as an invitation's code is no such code.",
                "Give the code as whoever invited you sent it, whole, or ask an admin of the organisation for another.",
            ),
            Told::Away | Told::AwayUntilMended => (
                "The issuer that people sign in at cannot be asked now, so nothing began.",
                "Ask to sign in again later; while it stays so, whoever runs the program finds in its log what the issuer answers.",
            ),
            Told::Busy => (
                "The store did not answer in time, or the connection to it went, so nothing began.",
                "Ask to sign in again once the store answers.",
            ),
            Told::Bug => return bug(case.word),
        };
        logged(case, organisation);
        let (code, reason) = case.told.said();
        let refusal = Refusal::new(code, message);
        let refusal = match reason {
            Some(reason) => refusal.with_reason(reason),
            None => refusal,
        };
        Stop::of(refusal, fix)
    }
}

/// Returns the refusal of a request to sign out whose store failed as `failure`.
pub(crate) fn not_signed_out(failure: &Failure) -> Stop {
    let case = store(failure);
    match case.told {
        Told::Busy => Stop::new(
            Code::Busy,
            "The store did not answer in time, or the connection to it went, so this browser may be signed in still.",
            "Sign out again once the store answers.",
        ),
        Told::Return | Told::Member | Told::Away | Told::AwayUntilMended | Told::Bug => {
            bug(case.word)
        }
    }
}

/// Returns the answer to a browser whose person was not signed in, as `case` says, at `organisation`, where the request names one: it is sent to the app's page of signing in, whose query holds the organisation, for the person to start again with, and what they are told, and never the case. The log line of the case is written here.
///
/// # Errors
///
/// `bug`, as [`sent_to`] says.
pub(crate) fn turned_away(
    case: Case,
    organisation: Option<&OrganisationId>,
) -> Result<Response, Stop> {
    logged(case, organisation);
    // An organisation's id holds only what a query writes as itself.
    let org = organisation.map(|id| format!("org={id}&"));
    let (org, told) = (org.unwrap_or_default(), case.told.query());
    sent_to(&format!("{PAGE}?{org}{told}"))
}

/// Returns the answer that has a browser go to `address`, by `GET`. The address is marked as one that nothing prints, since the issuer's holds the state of a request.
///
/// # Errors
///
/// `bug` where `address` holds what no header does.
pub(crate) fn sent_to(address: &str) -> Result<Response, Stop> {
    let mut location = HeaderValue::from_str(address).map_err(|_| bug("address_unwritten"))?;
    location.set_sensitive(true);
    let mut answer = Response::default();
    *answer.status_mut() = StatusCode::SEE_OTHER;
    answer.headers_mut().insert(LOCATION, location);
    Ok(answer)
}

/// Writes the one log line of a person who was not signed in: which case it was, and at which organisation, where the request named one that reads as an id. It says nothing else of who they are, and nothing that the browser or the issuer sent. It is an error where only whoever runs the program can mend it.
fn logged(case: Case, organisation: Option<&OrganisationId>) {
    let Case { word, told } = case;
    let org = organisation.map(tracing::field::display);
    match told {
        Told::Return | Told::Member => {
            tracing::info!(
                event = "access.sign_in",
                outcome = "refused",
                org,
                case = word
            );
        }
        Told::Away | Told::Busy => {
            tracing::warn!(
                event = "access.sign_in",
                outcome = "failed",
                org,
                case = word
            );
        }
        Told::AwayUntilMended | Told::Bug => {
            tracing::error!(
                event = "access.sign_in",
                outcome = "failed",
                org,
                case = word
            );
        }
    }
}
