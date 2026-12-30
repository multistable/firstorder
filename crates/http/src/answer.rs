// SPDX-License-Identifier: Apache-2.0
//! What every endpoint answers alike: the envelope that every command answers, with 200 for a result, or the HTTP status of its refusal's class; or lines, for a page of the feed. The refusals here are those that no context words for itself.

use axum::body::Body;
use axum::http::{HeaderValue, Method, StatusCode, Uri, header};
use axum::response::Response;
use serde::Serialize;
use tokio::task::JoinError;
use wire::endpoints::LINES;
use wire::{Code, Envelope, Refusal};

/// The media type of an answer that is one object of JSON.
const JSON: &str = "application/json";

/// What to do about a refusal that is a fault of the program's own, or that the program does not know.
pub const REPORT: &str = "Report the refusal, with the request that met it.";

/// What to do about a token of another organisation than the one that the address names, whichever endpoint it is shown to.
pub const ELSEWHERE: &str =
    "Name the organisation that the token is of, which the token's own text names after its type.";

/// Why a request is refused, with what to do about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stop {
    /// The refusal.
    refusal: Box<Refusal>,
    /// What to do about it, which never says its sentence again.
    fix: String,
}

impl Stop {
    /// Returns the refusal of `code` that `message` words, with its `fix`.
    #[must_use]
    pub fn new(code: Code, message: &str, fix: &str) -> Self {
        Self::of(Refusal::new(code, message), fix)
    }

    /// Returns `refusal`, which another judged, with its `fix`.
    #[must_use]
    pub fn of(refusal: Refusal, fix: &str) -> Self {
        Self {
            refusal: Box::new(refusal),
            fix: fix.to_owned(),
        }
    }
}

/// Returns the refusal of a request that the program did not answer by a fault of its own, which `message` words.
#[must_use]
pub fn bug(message: &str) -> Stop {
    Stop::new(Code::Bug, message, REPORT)
}

/// Returns the refusal of a request whose work, in a task of its own, did not end, as `error` says; none stands for a task that is gone. It is a [`bug`], whose sentence says whether the work panicked or was cancelled, and never the panic's own words, which may hold a value from outside.
#[must_use]
pub fn unended(error: Option<&JoinError>) -> Stop {
    if error.is_some_and(JoinError::is_panic) {
        bug("The request's work did not end: it panicked.")
    } else {
        bug("The request's work did not end: it was cancelled.")
    }
}

/// Returns the answer to a request of `method` to `uri`, whose path an endpoint holds and has a part that is no text once its percent-encoding is read: `bad_request`, before anything else of the request is read. `parts` names the parts of such a path, and `fix` says how each is named and which endpoints take them, since both are the context's own. The word by which the answer names what was asked is the method and the path as they were sent.
#[must_use]
pub fn unread(method: &Method, uri: &Uri, parts: &str, fix: &str) -> Response {
    let asked = format!("{method} {}", uri.path());
    let message = format!(
        "No endpoint reads `{asked}`: {parts} of its path is no text of UTF-8 once its percent-encoding is read."
    );
    refused(&asked, Stop::new(Code::BadRequest, &message, fix))
}

/// Returns the answer of `command`, which gives `result`: 200, and the envelope.
pub fn answered<R: Serialize>(command: &str, result: R) -> Response {
    written(
        StatusCode::OK,
        &Envelope::answered(command, result, Vec::new()),
    )
}

/// Returns the answer of `command`, which `stop` refused: the status of its class, and the envelope with its fix.
#[must_use]
pub fn refused(command: &str, stop: Stop) -> Response {
    let status =
        StatusCode::from_u16(stop.refusal.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    written(
        status,
        &Envelope::<()>::refused(command, *stop.refusal, &stop.fix, Vec::new()),
    )
}

/// Returns the answer that is `page`: 200, and each of its lines as one object of JSON, ended by a line feed.
pub fn lines<L: Serialize>(page: &[L]) -> Response {
    let mut text = Vec::new();
    for line in page {
        if serde_json::to_writer(&mut text, line).is_err() {
            return unwritten();
        }
        text.push(b'\n');
    }
    response(StatusCode::OK, LINES, text)
}

/// Returns `envelope` as JSON, with `status`.
fn written<R: Serialize>(status: StatusCode, envelope: &Envelope<R>) -> Response {
    match serde_json::to_vec(envelope) {
        Ok(text) => response(status, JSON, text),
        Err(_) => unwritten(),
    }
}

/// Returns the answer that stands for one that did not write as JSON: a `bug`, written here by hand.
fn unwritten() -> Response {
    let text = br#"{"ok":false,"command":"","error":{"code":"bug","class":"bug","message":"The answer did not write as JSON.","retryable":false},"next_actions":[]}"#;
    response(StatusCode::INTERNAL_SERVER_ERROR, JSON, text.to_vec())
}

/// Returns the answer of `status` whose body is `text`, of the media type `media`.
fn response(status: StatusCode, media: &'static str, text: Vec<u8>) -> Response {
    let mut response = Response::new(Body::from(text));
    *response.status_mut() = status;
    response
        .headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static(media));
    response
}
