// SPDX-License-Identifier: Apache-2.0
//! What the forge, or whoever else calls, is answered of a delivery, and the one log line of it, the event `landing.delivery`, by whose `outcome` the deliveries are counted.
//!
//! A delivery that the program took is answered 200, whatever became of it, with the word that says what: `kept` and `no_pull`, whose lines are at `debug`, since a delivery is often of nothing that the program acts on; and `unreadable`, whose line is at `warn`, with the path of the field at fault where there is one, since the forge signed a body that the program does not read. Any other is refused, and its line is at `info`: `no_route`, with the number that the forge gives the installation (of the forge's app), or `refused`, with the refusal's code, or that of the store that failed. One that the program failed is the line of every request that it fails, at `error`, which `firstorder_http` writes, and no other. A line holds the delivery's organisation where that is known. The forge shows whoever runs its app the answer to each delivery, so each fix is for them.

use axum::http::{Method, Uri};
use axum::response::Response;
use firstorder_http::{Asked, Stop, answered, bug, refused};
use landing_application::{Failure, Received, Unverified};
use tokio::task::JoinError;
use tracing::field::display;
use wire::Code;
use wire::endpoints::DELIVERY_AT;
use wire::landing::{DeliveryAnswer, DeliveryOutcome};

use crate::{DELIVERIES_AT_ONCE, DELIVERY_SECONDS, NAME};

/// What to do about a delivery whose signature holds and whose headers do not say which it is.
const HEADING: &str = "Send the delivery as the forge does, with the id that the forge gave it and the name of its event.";

/// Answers the delivery of what was `asked`, of which `received` says what became, or why it was not taken in.
pub(crate) fn said(asked: &Asked, received: Result<Received, Failure>) -> Response {
    match received {
        Ok(Received::Kept(org)) => {
            tracing::debug!(event = "landing.delivery", outcome = "kept", org = %org);
            took(asked, DeliveryOutcome::Kept)
        }
        Ok(Received::NoPull(org)) => {
            let org = org.as_ref().map(display);
            tracing::debug!(event = "landing.delivery", outcome = "no_pull", org);
            took(asked, DeliveryOutcome::NoPull)
        }
        Ok(Received::Unreadable {
            organisation,
            field,
        }) => {
            let org = organisation.as_ref().map(display);
            tracing::warn!(
                event = "landing.delivery",
                outcome = "unreadable",
                org,
                field
            );
            took(asked, DeliveryOutcome::Unreadable)
        }
        Ok(Received::NoRoute(installation)) => {
            let installation = installation.get();
            tracing::info!(
                event = "landing.delivery",
                outcome = "no_route",
                installation
            );
            refused(asked, no_route(installation))
        }
        Ok(Received::Unverified(why)) => unverified(asked, why),
        Ok(Received::LongId) => {
            let longer = "The delivery's id is longer than the program keeps one.";
            stopped(
                asked,
                "bad_request",
                Stop::new(Code::BadRequest, longer, HEADING),
            )
        }
        Err(failure) => failed(asked, &failure),
    }
}

/// Answers that the program took the delivery of what was `asked`, and what became of it, `outcome`.
fn took(asked: &Asked, outcome: DeliveryOutcome) -> Response {
    answered(NAME, DeliveryAnswer { outcome }).unwrap_or_else(|stop| refused(asked, stop))
}

/// Refuses the delivery of what was `asked` by `stop`, and writes its line, with `code`.
fn stopped(asked: &Asked, code: &'static str, stop: Stop) -> Response {
    tracing::info!(event = "landing.delivery", outcome = "refused", code);
    refused(asked, stop)
}

/// Refuses the delivery of what was `asked`, which is not the forge's, or whose headers do not say which it is, as `why` says. Whether it carried no signature, or one that is not the forge's, its caller is not told.
fn unverified(asked: &Asked, why: Unverified) -> Response {
    match why {
        Unverified::NoSignature | Unverified::Mismatched => stopped(
            asked,
            "not_signed_in",
            Stop::new(
                Code::NotSignedIn,
                "The delivery carries no signature of the forge's of its body.",
                "Give the forge's app and the program the same secret, and have the forge send the delivery again.",
            ),
        ),
        Unverified::NoId | Unverified::NoEvent => stopped(
            asked,
            "bad_request",
            Stop::new(Code::BadRequest, &why.to_string(), HEADING),
        ),
    }
}

/// The refusal of a delivery for the installation that the forge numbers `installation`, which is no active organisation's.
fn no_route(installation: u64) -> Stop {
    Stop::new(
        Code::NoRoute,
        &format!(
            "The delivery is for the installation {installation} of the app, which is no active organisation's, so nothing of it was kept."
        ),
        "Have the forge send the delivery again once an organisation has the installation.",
    )
}

/// Refuses the delivery of what was `asked`, which `failure` kept from being taken in: `busy` for a failure that may pass, and `bug` for any other, by its code alone.
fn failed(asked: &Asked, failure: &Failure) -> Response {
    let code = failure.code();
    if failure.may_pass() {
        let stop = Stop::new(
            Code::Busy,
            "The store did not answer in time, or the connection to it went, so the delivery may have been kept, or not.",
            "Have the forge send the same delivery again once the store answers: nothing is kept of it twice.",
        );
        return stopped(asked, code, stop);
    }
    refused(asked, bug(code))
}

/// Refuses the delivery of what was `asked`, whose body was not read, as `stop` says: it is longer than one may be, or did not arrive whole.
pub(crate) fn too_long(asked: &Asked, stop: Stop) -> Response {
    stopped(asked, "bad_request", stop)
}

/// Refuses the delivery of what was `asked`, which was held for as long as one may be.
pub(crate) fn late(asked: &Asked) -> Response {
    let message = format!(
        "The delivery was not taken in within {DELIVERY_SECONDS} seconds, in which it waits for one of {DELIVERIES_AT_ONCE} places, is read and is kept, so it may have been kept, or not."
    );
    let stop = Stop::new(
        Code::Busy,
        &message,
        "Have the forge send the same delivery again: nothing is kept of it twice.",
    );
    stopped(asked, "busy", stop)
}

/// Refuses the delivery of what was `asked`, whose path names no app whose deliveries the program takes. It is the same whether there is no such app, or the program was given no secret of that app's.
pub(crate) fn no_such_app(asked: &Asked) -> Response {
    let stop = Stop::new(
        Code::NoObject,
        "The address names no app whose deliveries the program takes.",
        "Give the program the secret that the app's deliveries are signed with, or mend the address that the app sends them to.",
    );
    stopped(asked, "no_object", stop)
}

/// Refuses the delivery of what was `asked`, whose work did not end, as `error` says.
pub(crate) fn unended(asked: &Asked, error: Option<&JoinError>) -> Response {
    refused(asked, firstorder_http::unended(error))
}

/// Answers a request of `method` to `uri`, whose `{app}` is no text once its percent-encoding is read: `bad_request`, before anything else is read.
pub(crate) fn unread(method: &Method, uri: &Uri) -> Response {
    firstorder_http::unread(
        method,
        uri,
        "an `{app}`",
        &format!("Name the app by its word, as `{DELIVERY_AT}` takes it."),
    )
}
