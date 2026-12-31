// SPDX-License-Identifier: Apache-2.0
//! What is read of a request alike at every endpoint: its method, its token, and its body up to the endpoint's limit.

use std::convert::Infallible;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll};
use std::vec::IntoIter;

use axum::body::{Body, Bytes};
use axum::http::{HeaderMap, HeaderValue, header};
use axum::routing::MethodFilter;
use firstorder_http::{Stop, body, filter, shown};
use http_body::Frame;
use wire::Code;
use wire::endpoints::Method;

/// The most bytes of a body that the endpoint of these tests reads.
const LIMIT: usize = 1_024;

/// A piece of a body, counted for as long as anything holds the frame that it came in.
struct Held {
    /// Its bytes.
    bytes: Vec<u8>,
    /// How many pieces are held.
    count: Arc<AtomicUsize>,
}

impl AsRef<[u8]> for Held {
    fn as_ref(&self) -> &[u8] {
        &self.bytes
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        self.count.fetch_sub(1, Ordering::Relaxed);
    }
}

/// What a body in frames saw of whoever read it. A clone counts the same.
#[derive(Clone, Default)]
struct Seen {
    /// How many of its frames are held.
    held: Arc<AtomicUsize>,
    /// The most that were held as another was asked for.
    most: Arc<AtomicUsize>,
    /// How often another was asked for, the end of the body among them.
    asked: Arc<AtomicUsize>,
}

/// A body that comes in frames, a piece in each.
struct Framed {
    /// The pieces that are still to come.
    left: IntoIter<Vec<u8>>,
    /// What it saw.
    seen: Seen,
}

impl Framed {
    /// Returns the body that comes as `pieces`, and what it sees.
    fn of(pieces: Vec<Vec<u8>>) -> (Body, Seen) {
        let seen = Seen::default();
        let left = pieces.into_iter();
        let body = Self {
            left,
            seen: seen.clone(),
        };
        (Body::new(body), seen)
    }
}

impl http_body::Body for Framed {
    type Data = Bytes;
    type Error = Infallible;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        _: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Infallible>>> {
        let seen = self.seen.clone();
        seen.asked.fetch_add(1, Ordering::Relaxed);
        seen.most
            .fetch_max(seen.held.load(Ordering::Relaxed), Ordering::Relaxed);
        Poll::Ready(self.left.next().map(|bytes| {
            seen.held.fetch_add(1, Ordering::Relaxed);
            let count = seen.held;
            Ok(Frame::data(Bytes::from_owner(Held { bytes, count })))
        }))
    }
}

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

/// A body costs the bytes that it holds, however small the pieces that it comes in: each frame is let go before the next is asked for, and none is asked for once the body is past the limit.
///
/// Scenario: an endpoint reads 1024 bytes at the most; a body of 1024 bytes, no two beside each other alike, comes in frames of one byte each, and then one of 1034 bytes does. Each frame is counted for as long as anything holds it.
///
/// Expected behavior:
/// - the first is returned whole, each byte in its place, and the second is refused `bad_request`, with the sentence and the fix that this test writes out;
/// - of neither is a frame held as another is asked for;
/// - the first is asked for its 1024 frames and its end, and the second for no more than its first 1025.
#[tokio::test]
async fn a_body_of_many_frames_has_none_held_as_the_next_is_asked_for() {
    let sent: Vec<u8> = (0_u8..=255).cycle().take(LIMIT + 10).collect();
    let mut answers = Vec::new();
    for length in [LIMIT, LIMIT + 10] {
        let pieces = sent.iter().take(length).map(|byte| vec![*byte]);
        let (slow, seen) = Framed::of(pieces.collect());

        let read = body(&HeaderMap::new(), slow, LIMIT).await;

        let counted = [seen.most, seen.asked].map(|count| count.load(Ordering::Relaxed));
        answers.push((read, counted));
    }

    let refused = Stop::new(
        Code::BadRequest,
        "The body was not read whole: it holds more than 1024 bytes, the most that this endpoint reads, or did not arrive whole.",
        "Send a body of 1024 bytes at most, whole.",
    );
    let whole = sent.into_iter().take(LIMIT).collect::<Bytes>();
    assert_eq!(
        answers,
        [(Ok(whole), [0, 1_025]), (Err(refused), [0, 1_025])]
    );
}

/// A body is held in room for as many bytes as the endpoint reads at the most, and never for more, whatever the sizes of the pieces that it comes in.
///
/// Scenario: an endpoint reads 1024 bytes at the most; a body of 700 bytes comes in two frames, of 600 bytes and of 100, the second of which needs more room than the first left.
///
/// Expected behavior:
/// - it is returned whole, in room for 1024 bytes, and not for twice 600.
#[tokio::test]
async fn a_body_is_held_in_room_for_the_limit_and_no_more() {
    let (slow, _) = Framed::of([600, 100].map(|length| vec![0xFF; length]).into());

    let read = body(&HeaderMap::new(), slow, LIMIT).await.unwrap();

    let read = Vec::from(read);
    assert_eq!((read.capacity(), read), (LIMIT, vec![0xFF; 700]));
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
