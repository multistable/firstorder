// SPDX-License-Identifier: Apache-2.0
//! What is read of a request alike at every endpoint: its method, its token, and its body up to the endpoint's limit.

use axum::body::{Body, Bytes};
use axum::http::{HeaderMap, HeaderValue, header};
use axum::routing::MethodFilter;
use firstorder_http::{Stop, body, filter, shown};
use wire::Code;
use wire::endpoints::Method;

/// The most bytes of a body that the endpoint of these tests reads.
const LIMIT: usize = 1_024;

/// Returns the headers of a request whose header `name` is `value`.
fn holding(name: header::HeaderName, value: &[u8]) -> HeaderMap {
    HeaderMap::from_iter([(name, HeaderValue::from_bytes(value).unwrap())])
}

/// Each method of the published language is matched by the router's own filter of that method, and by no other.
///
/// Scenario: the filter of each of the three methods is asked for.
///
/// Expected behavior:
/// - they are the router's `GET`, `POST` and `PUT`, in the order of the methods.
#[test]
fn each_method_is_matched_by_its_own_filter() {
    let filters = [Method::Get, Method::Post, Method::Put].map(filter);

    assert_eq!(
        filters,
        [MethodFilter::GET, MethodFilter::POST, MethodFilter::PUT]
    );
}

/// A token is shown as `Authorization: Bearer <token>` and in no other form.
///
/// Scenario: the headers of a request hold no `Authorization`; then one of `Bearer fo_laptop_1`; of the same with a small `b`; of `Basic fo_laptop_1`; of the token alone; and of `Bearer` and a byte that is no text.
///
/// Expected behavior:
/// - the second alone shows a token, `fo_laptop_1`.
#[test]
fn a_token_is_shown_as_a_bearers_alone() {
    let given: [&[u8]; 5] = [
        b"Bearer fo_laptop_1",
        b"bearer fo_laptop_1",
        b"Basic fo_laptop_1",
        b"fo_laptop_1",
        b"Bearer \xFF",
    ];

    let read = given.map(|value| {
        let headers = holding(header::AUTHORIZATION, value);
        shown(&headers).map(str::to_owned)
    });

    assert_eq!(shown(&HeaderMap::new()), None);
    assert_eq!(
        read,
        [Some("fo_laptop_1".to_owned()), None, None, None, None]
    );
}

/// A body whose length nothing states is read whole up to the endpoint's limit, and is refused at the first byte past it.
///
/// Scenario: an endpoint reads 1024 bytes at the most; a body of 1024 bytes that are no text, and one of a byte more, come with headers that state no length.
///
/// Expected behavior:
/// - the first is returned whole, each byte as it came;
/// - the second is refused `bad_request`, with the sentence and the fix that this test writes out.
#[tokio::test]
async fn a_body_that_states_no_length_is_read_up_to_the_limit() {
    let [most, past] = [LIMIT, LIMIT + 1].map(|bytes| Body::from(vec![0xFF; bytes]));
    let headers = HeaderMap::new();

    let read = [
        body(&headers, most, LIMIT).await,
        body(&headers, past, LIMIT).await,
    ];

    let refused = Stop::new(
        Code::BadRequest,
        "The body was not read whole: it holds more than 1024 bytes, the most that this endpoint reads, or did not arrive whole.",
        "Send a body of 1024 bytes at most, whole.",
    );
    assert_eq!(read, [Ok(Bytes::from(vec![0xFF; LIMIT])), Err(refused)]);
}

/// A body that states a length past the limit is refused for what it states, whatever it holds, so that nothing of it is read; and a length that is within the limit, or that is no number, refuses nothing.
///
/// Scenario: a body of two bytes, `{}`, comes with a stated length of one byte past the limit, then of the limit, then of the word `many`.
///
/// Expected behavior:
/// - the first is refused `bad_request`, with the sentence and the fix that this test writes out, though the body is within the limit;
/// - each other is returned whole.
#[tokio::test]
async fn a_body_that_states_a_length_past_the_limit_is_refused_unread() {
    let mut read = Vec::new();
    for stated in ["1025", "1024", "many"] {
        let headers = holding(header::CONTENT_LENGTH, stated.as_bytes());
        read.push(body(&headers, Body::from("{}"), LIMIT).await);
    }

    let refused = Stop::new(
        Code::BadRequest,
        "The body holds more than 1024 bytes, the most that this endpoint reads.",
        "Send a body of 1024 bytes at most.",
    );
    let whole = Bytes::from("{}");
    assert_eq!(read, [Err(refused), Ok(whole.clone()), Ok(whole)]);
}
