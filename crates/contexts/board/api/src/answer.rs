// SPDX-License-Identifier: Apache-2.0
//! What an endpoint answers: the envelope that every command answers, with the HTTP status of its refusal's class, or 200 for a result.

use axum::body::Body;
use axum::http::{StatusCode, header};
use axum::response::Response;
use serde::Serialize;
use wire::{Class, Code, Envelope, Open, Refusal};

/// A request's refusal, with what to do about it.
#[derive(Debug)]
pub(crate) struct Stop {
    /// The refusal.
    pub(crate) refusal: Box<Refusal>,
    /// What to do about it, which never says its sentence again.
    pub(crate) fix: String,
}

impl From<Box<Refusal>> for Stop {
    /// Gives a refusal of the board's or of access's use cases the fix of its code, or of its class.
    fn from(refusal: Box<Refusal>) -> Self {
        let fix = fix(&refusal).to_owned();
        Self { refusal, fix }
    }
}

/// Returns the answer of `command`, which gives `result`: 200, and the envelope.
pub(crate) fn answered<R: Serialize>(command: &str, result: R) -> Response {
    written(
        StatusCode::OK,
        &Envelope::answered(command, result, Vec::new()),
    )
}

/// Returns the answer of `command`, which `stop` refused: the status of its class, and the envelope.
pub(crate) fn refused(command: &str, stop: Stop) -> Response {
    let status =
        StatusCode::from_u16(stop.refusal.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    written(
        status,
        &Envelope::<()>::refused(command, *stop.refusal, &stop.fix, Vec::new()),
    )
}

/// Returns `envelope` as JSON, with `status`.
fn written<R: Serialize>(status: StatusCode, envelope: &Envelope<R>) -> Response {
    let (status, text) = match serde_json::to_vec(envelope) {
        Ok(text) => (status, text),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            br#"{"ok":false,"command":"","error":{"code":"bug","class":"bug","message":"The answer did not write as JSON.","retryable":false},"next_actions":[]}"#.to_vec(),
        ),
    };
    let mut response = Response::new(Body::from(text));
    *response.status_mut() = status;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        header::HeaderValue::from_static("application/json"),
    );
    response
}

/// Returns what to do about `refusal`: its code's fix where the code names one, else its class's.
fn fix(refusal: &Refusal) -> &'static str {
    match refusal.code() {
        Open::Known(Code::NotSignedIn) => {
            "Send the request with a live token of ours, as `Authorization: Bearer <token>`: today the first token alone, which `serve --first-token` writes for the first owner."
        }
        Open::Known(Code::TokenEnded) => {
            "Send the request with a token of ours that has not ended, as `Authorization: Bearer <token>`: today a new first token, which `serve --first-token` writes for the first owner once no owner holds a live one."
        }
        Open::Known(Code::NewerCard) => "Read and act on the card with a newer program.",
        Open::Known(Code::Busy | Code::Away) => {
            "Send the same request again, under the same key where it has one, once the store answers."
        }
        Open::Known(code) => class(code.class()),
        Open::Unknown(_) => "Report the refusal, with the request that met it.",
    }
}

/// Returns what to do about a refusal of `class`, whose sentence says what to send.
const fn class(class: Class) -> &'static str {
    match class {
        Class::NotFound => {
            "Name a card that the board holds, by its id or its key, and what is on it by its id."
        }
        Class::Conflict => "Read the card again, and send what it allows now, under a new key.",
        Class::Forbidden => "Ask someone whose role the policy lets send it.",
        Class::Unauthenticated => {
            "Send the request with a live token of ours, as `Authorization: Bearer <token>`: today the first token alone, which `serve --first-token` writes for the first owner."
        }
        Class::Invalid | Class::Usage => {
            "Send the request again as the sentence says, under a new key."
        }
        Class::Transient => "Send the same request again, under the same key where it has one.",
        Class::Bug => "Report the refusal, with the request that met it.",
    }
}
