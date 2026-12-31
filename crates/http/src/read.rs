// SPDX-License-Identifier: Apache-2.0
//! What every endpoint reads of a request alike: its method, the token that it shows, and its body.

use axum::body::{Body, Bytes, to_bytes};
use axum::http::{HeaderMap, header};
use axum::routing::MethodFilter;
use wire::Code;
use wire::endpoints::Method;

use crate::answer::Stop;

/// Returns what a router matches a request's method by, for a `method` that the table of the endpoints declares.
#[must_use]
pub const fn filter(method: Method) -> MethodFilter {
    match method {
        Method::Get => MethodFilter::GET,
        Method::Post => MethodFilter::POST,
        Method::Put => MethodFilter::PUT,
    }
}

/// Returns the text of the token that `headers` show, as `Authorization: Bearer <token>`; none where they show none, or one not written so.
#[must_use]
pub fn shown(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
}

/// Returns `body`, which `headers` came with, as its bytes came, read whole where it holds `limit` bytes at most, which the endpoint that asks says. A body that states a greater length is refused before any of it is read, or asked for, and one that does not is refused at its first byte past the limit. What the bytes say is the endpoint's to read.
///
/// # Errors
///
/// `bad_request` where the body is past the limit, or did not arrive whole, with a fix that says the limit.
pub async fn body(headers: &HeaderMap, body: Body, limit: usize) -> Result<Bytes, Stop> {
    let stated = headers
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|text| text.parse::<u64>().ok());
    if stated.is_some_and(|length| length > limit as u64) {
        return Err(Stop::new(
            Code::BadRequest,
            &format!("The body holds more than {limit} bytes, the most that this endpoint reads."),
            &format!("Send a body of {limit} bytes at most."),
        ));
    }
    to_bytes(body, limit).await.map_err(|_| {
        Stop::new(
            Code::BadRequest,
            &format!("The body was not read whole: it holds more than {limit} bytes, the most that this endpoint reads, or did not arrive whole."),
            &format!("Send a body of {limit} bytes at most, whole."),
        )
    })
}
