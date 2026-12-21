// SPDX-License-Identifier: Apache-2.0
//! What a request shows besides its path: the token, the command's key and the body, each read before the board is touched, and none printed.

use axum::body::{Body, Bytes, to_bytes};
use axum::http::{HeaderMap, header};
use wire::board::CommandKey;
use wire::endpoints::{KEY, LIMIT};
use wire::{Code, Refusal};

use crate::answer::Stop;

/// Returns the text of the token that `headers` show, as `Authorization: Bearer <token>`; none where they show none, or one not written so.
pub(crate) fn token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
}

/// Returns the command's key that `headers` hold, in `Idempotency-Key`.
///
/// # Errors
///
/// `bad_key` where they hold none, or one that is not a key.
pub(crate) fn key(headers: &HeaderMap) -> Result<CommandKey, Stop> {
    let fix = "Send the command with a key of its own, of 1 to 255 characters of visible ASCII, in the header `Idempotency-Key`, and the same key again only with the same command.";
    let refused = |message: &str| Stop {
        refusal: Box::new(Refusal::new(Code::BadKey, message)),
        fix: fix.to_owned(),
    };
    let Some(value) = headers.get(KEY) else {
        return Err(refused("The request holds no key for its command."));
    };
    value
        .to_str()
        .ok()
        .and_then(|text| text.parse::<CommandKey>().ok())
        .ok_or_else(|| refused("The request's `Idempotency-Key` is not a key: a key is 1 to 255 characters of visible ASCII."))
}

/// Returns `body`, which `headers` came with, read whole where it holds [`LIMIT`] bytes at most. A body that states a greater length is refused before any of it is read, and one that does not is refused at its first byte past the limit.
///
/// # Errors
///
/// `bad_request` where the body is past the limit, or did not arrive whole.
pub(crate) async fn body(headers: &HeaderMap, body: Body) -> Result<Bytes, Stop> {
    let past = || {
        bad_request(
            &format!("The body holds more than {LIMIT} bytes, the most that this endpoint reads."),
            &format!("Send a body of {LIMIT} bytes at most."),
        )
    };
    let stated = headers
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|text| text.parse::<u64>().ok());
    if stated.is_some_and(|length| length > LIMIT as u64) {
        return Err(past());
    }
    to_bytes(body, LIMIT).await.map_err(|_| {
        bad_request(
            &format!("The body was not read whole: it holds more than {LIMIT} bytes, the most that this endpoint reads, or did not arrive whole."),
            &format!("Send a body of {LIMIT} bytes at most, whole."),
        )
    })
}

/// The refusal `bad_request`, which `message` words, with its `fix`, which says what to send.
pub(crate) fn bad_request(message: &str, fix: &str) -> Stop {
    Stop {
        refusal: Box::new(Refusal::new(Code::BadRequest, message)),
        fix: fix.to_owned(),
    }
}
