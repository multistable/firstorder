// SPDX-License-Identifier: Apache-2.0
//! What a request shows besides its path: the token, the command's key, the revision that a command's query expects and the body, each read before the board is touched, and none printed.

use std::num::NonZeroU32;

use axum::body::{Body, Bytes, to_bytes};
use axum::http::{HeaderMap, header};
use wire::board::CommandKey;
use wire::endpoints::{EXPECT, KEY, LIMIT};
use wire::{Code, Refusal};

use crate::answer::{BAD_KEY, Stop};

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
    let refused = |message: &str| Stop {
        refusal: Box::new(Refusal::new(Code::BadKey, message)),
        fix: Some(BAD_KEY.to_owned()),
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

/// Returns the revision of the card that `query`, a command's query, says that its caller expects, as `expect=<revision>`; none where there is no query, or an empty one.
///
/// # Errors
///
/// `bad_request` where the query holds a name but `expect`, holds `expect` more than once, or gives it a value that is no whole number from 1, written in decimal digits alone.
pub(crate) fn expected(query: Option<&str>) -> Result<Option<NonZeroU32>, Stop> {
    let refused = |what: &str| {
        bad_request(
            &format!(
                "The command's query {what}: it holds `{EXPECT}` alone, at most once, with the revision of the card that the command expects."
            ),
            &format!(
                "Send the command with no query, or with `?{EXPECT}=<revision>`, a whole number from 1, as the card view shows the card's `revision`."
            ),
        )
    };
    let mut expect = None;
    for pair in query
        .unwrap_or_default()
        .split('&')
        .filter(|pair| !pair.is_empty())
    {
        let (name, value) = pair
            .split_once('=')
            .map_or((pair, None), |(name, value)| (name, Some(value)));
        if name != EXPECT {
            return Err(refused("holds a name that the endpoint does not read"));
        }
        if expect.is_some() {
            return Err(refused(&format!("gives `{EXPECT}` more than once")));
        }
        let revision = value
            .filter(|value| value.bytes().all(|byte| byte.is_ascii_digit()))
            .and_then(|value| value.parse::<NonZeroU32>().ok())
            .ok_or_else(|| refused(&format!("gives `{EXPECT}` a value that is no revision")))?;
        expect = Some(revision);
    }
    Ok(expect)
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
        fix: Some(fix.to_owned()),
    }
}
