// SPDX-License-Identifier: Apache-2.0
//! What every endpoint reads of a request alike: its method, the token that it shows, and its body.

use std::future::poll_fn;
use std::pin::Pin;

use axum::body::{Body, Bytes, HttpBody as _};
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
/// What a caller has the program hold is the bytes that it sent, however small the pieces that it sent them in: each frame of the body is copied into one buffer, and let go before the next is asked for, since a frame keeps the whole read buffer that it was cut from. The buffer grows as the bytes come and never past `limit`, so that a caller who states a length and sends nothing has nothing held for it. As it grows, which waits for nothing, the smaller one that it takes the place of stands beside it.
///
/// # Errors
///
/// `bad_request` where the body is past the limit, or did not arrive whole, with a fix that says the limit.
pub async fn body(headers: &HeaderMap, mut body: Body, limit: usize) -> Result<Bytes, Stop> {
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
    let not_whole = || {
        Stop::new(
            Code::BadRequest,
            &format!(
                "The body was not read whole: it holds more than {limit} bytes, the most that this endpoint reads, or did not arrive whole."
            ),
            &format!("Send a body of {limit} bytes at most, whole."),
        )
    };
    let mut read = Vec::new();
    while let Some(frame) = poll_fn(|context| Pin::new(&mut body).poll_frame(context)).await {
        // A frame that holds no bytes is of the trailers, which no endpoint reads.
        if let Ok(part) = frame.map_err(|_| not_whole())?.into_data() {
            if part.len() > limit - read.len() {
                return Err(not_whole());
            }
            make_room(&mut read, part.len(), limit);
            read.extend_from_slice(&part);
        }
    }
    Ok(read.into())
}

/// Makes room in `read` for `more` bytes where it has none: for twice what it had room for, or for what they need where that is more, and never for more than `limit` bytes in all, which `read` and they together do not pass.
fn make_room(read: &mut Vec<u8>, more: usize, limit: usize) {
    let needed = read.len() + more;
    if needed > read.capacity() {
        let room = needed.max(2 * read.capacity()).min(limit);
        read.reserve_exact(room - read.len());
    }
}
