// SPDX-License-Identifier: Apache-2.0
//! What is read of a request alike at every endpoint, but for who calls: its method, that it makes an object, its query, by the names that the endpoint reads, and its body up to the endpoint's limit and within the time that one may take.

use std::convert::Infallible;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, ready};
use std::time::Duration;
use std::vec::IntoIter;

use axum::body::{Body, Bytes};
use axum::http::{HeaderMap, HeaderValue, header};
use axum::routing::MethodFilter;
use firstorder_http::{Named, Stop, body, decoded, filter, makes, query, query_among};
use http_body::Frame;
use tokio::time::{Instant, Sleep, sleep};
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

/// A body that comes a byte a second.
struct Slow {
    /// How many bytes are still to come.
    left: usize,
    /// The second that the next is waited for.
    second: Pin<Box<Sleep>>,
}

impl Slow {
    /// Returns the body of `left` bytes, each an `x`.
    fn of(left: usize) -> Body {
        let second = Box::pin(sleep(Duration::from_secs(1)));
        Body::new(Self { left, second })
    }
}

impl http_body::Body for Slow {
    type Data = Bytes;
    type Error = Infallible;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Infallible>>> {
        if self.left == 0 {
            return Poll::Ready(None);
        }
        ready!(self.second.as_mut().poll(context));
        self.left -= 1;
        self.second = Box::pin(sleep(Duration::from_secs(1)));
        Poll::Ready(Some(Ok(Frame::data(Bytes::from_static(b"x")))))
    }
}

/// Returns the headers of a request whose header `name` is `value`.
fn holding(name: header::HeaderName, value: &[u8]) -> HeaderMap {
    HeaderMap::from_iter([(name, HeaderValue::from_bytes(value).unwrap())])
}

/// Each method of the published language is matched by the router's own filter of that method, and by no other.
///
/// Scenario: the filter of each of the four methods is asked for.
///
/// Expected behavior:
/// - they are the router's `GET`, `POST`, `PUT` and `DELETE`, in the order of the methods.
#[test]
fn each_method_is_matched_by_its_own_filter() {
    let methods = [Method::Get, Method::Post, Method::Put, Method::Delete];

    assert_eq!(
        methods.map(filter),
        [
            MethodFilter::GET,
            MethodFilter::POST,
            MethodFilter::PUT,
            MethodFilter::DELETE,
        ]
    );
}

/// A request says that it makes an object by `If-None-Match: *`, once, and in no other way: so one that would replace an object, or that says two things, makes none.
///
/// Scenario: the headers of a request hold `If-None-Match` as `*`; then they hold none; an etag in its place; `*` among etags; `*` twice, as two headers; `*` beside an `If-Match`; and an `If-Match` alone, of `*`.
///
/// Expected behavior:
/// - the first says that it makes an object;
/// - each other is refused `bad_request`, with the sentence and the fix that this test writes out.
#[test]
fn a_making_says_once_that_there_is_nothing_of_its_id() {
    let (none_of, of) = (header::IF_NONE_MATCH, header::IF_MATCH);
    let says = |headers: &[(&header::HeaderName, &'static str)]| {
        let each = headers.iter();
        let mut all = HeaderMap::new();
        for (name, value) in each {
            all.append(*name, HeaderValue::from_static(value));
        }
        makes(&all)
    };

    let made = says(&[(&none_of, "*")]);
    let others = [
        says(&[]),
        says(&[(&none_of, "\"7d41c8\"")]),
        says(&[(&none_of, "*, \"7d41c8\"")]),
        says(&[(&none_of, "*"), (&none_of, "*")]),
        says(&[(&none_of, "*"), (&of, "\"7d41c8\"")]),
        says(&[(&of, "*")]),
    ];

    assert_eq!(made, Ok(()));
    let refused = Stop::new(
        Code::BadRequest,
        "The request does not say that it makes an object and replaces none, as `If-None-Match: *` does, once and with no `If-Match`.",
        "Send the request with the header `If-None-Match: *` and with no `If-Match`: this endpoint makes an object of an id that none has, and replaces none.",
    );
    for other in others {
        assert_eq!(other, Err(refused.clone()));
    }
}

/// Returns what `asked`, a query, gives an endpoint that reads `size`, a number in digits, and `tint`, any text but the empty one; or what it is told that it does wrong.
fn read(asked: Option<&str>) -> Result<(Option<u8>, Option<String>), Stop> {
    let (mut size, mut tint) = (None, None);
    let text = |value: &str| Some(value.to_owned()).filter(|value| !value.is_empty());
    let names = [
        Named::new("size", "number", |value| value.parse().ok(), &mut size),
        Named::new("tint", "tint's name", text, &mut tint),
    ];
    query(asked, names, told)?;
    Ok((size, tint))
}

/// Returns what the endpoint of these tests refuses a query with, which does `what` wrong.
fn told(what: &str) -> Stop {
    Stop::new(
        Code::BadRequest,
        &format!("The query {what}."),
        "Send another.",
    )
}

/// A query gives each name that its endpoint reads its own value, whatever their order, as the query writes it, and what it leaves out is given nothing.
///
/// Scenario: an endpoint that reads `size`, a number, and `tint`, a text, is asked with no query; with an empty one; with each name alone; with both, in either order, between `&`s that part nothing; and with a value that holds a `=` and a `%20`.
///
/// Expected behavior:
/// - the first two give neither;
/// - each name alone gives its own, and both together give the two, in either order;
/// - the last gives the value as the query writes it, with nothing of it decoded.
#[test]
fn a_query_gives_each_name_its_own_value() {
    let blue = || Some("blue".to_owned());

    for (asked, given) in [
        (None, (None, None)),
        (Some(""), (None, None)),
        (Some("size=7"), (Some(7), None)),
        (Some("tint=blue"), (None, blue())),
        (Some("size=7&tint=blue"), (Some(7), blue())),
        (Some("&tint=blue&&size=7&"), (Some(7), blue())),
        (Some("tint=a=b%20c"), (None, Some("a=b%20c".to_owned()))),
    ] {
        assert_eq!(read(asked), Ok(given), "{asked:?}");
    }
}

/// A query that holds what its endpoint does not read is refused by the first thing that it does wrong, in its own order; and a name that comes again is refused for that, whatever its second value is.
///
/// Scenario: an endpoint that reads `size`, a number, and `tint`, a text, is asked by a name that is none of the two, alone, after one that is, with a capital, and as a name with no value; by `size` twice, with one value, with a second that is no number, and with none; and by a value that is no number, by an empty one, and by a name with no value; and by queries that do two things wrong, in either order.
///
/// Expected behavior:
/// - each is refused in the endpoint's own words, with what this test writes out beside it.
#[test]
fn a_query_that_its_endpoint_does_not_read_is_refused_by_its_first_wrong() {
    let other = "holds a name that the endpoint does not read";
    let twice = "gives `size` more than once";
    let no_number = "gives `size` a value that is no number";

    for (asked, what) in [
        ("shade=dark", other),
        ("size=7&shade=dark", other),
        ("Size=7", other),
        ("shade", other),
        ("size=7&size=7", twice),
        ("size=7&size=many", twice),
        ("size=7&tint=blue&size", twice),
        ("size=many", no_number),
        ("size=", no_number),
        ("size", no_number),
        ("tint=", "gives `tint` a value that is no tint's name"),
        ("shade=dark&size=many", other),
        ("size=many&shade=dark", no_number),
        ("size=7&size=7&shade=dark", twice),
    ] {
        assert_eq!(read(Some(asked)), Err(told(what)), "{asked}");
    }
}

/// A query that another program wrote gives each name that is read its own value, passes over every other, and is refused by the names that are read alone.
///
/// Scenario: a reader of `size`, a number, reads a query that holds it between two names of the writer's own, one of them twice; one that holds none of its own; one that gives it twice, after another name; and one that gives it a value that is no number.
///
/// Expected behavior:
/// - the first gives it its value, and the second gives it none;
/// - the third and the fourth are refused by what they do wrong with it, in the reader's own words, which are no refusal of an endpoint's.
#[test]
fn a_query_of_another_programs_passes_over_the_names_that_are_not_read() {
    let read = |asked: &str| {
        let mut size: Option<u8> = None;
        let names = [Named::new(
            "size",
            "number",
            |value| value.parse().ok(),
            &mut size,
        )];
        query_among(Some(asked), names, str::to_owned).map(|()| size)
    };

    assert_eq!(read("shade=dark&size=7&shade=light&iss"), Ok(Some(7)));
    assert_eq!(read("shade=dark"), Ok(None));
    assert_eq!(
        read("shade=dark&size=7&size=7"),
        Err("gives `size` more than once".to_owned())
    );
    assert_eq!(
        read("size=many&shade=dark"),
        Err("gives `size` a value that is no number".to_owned())
    );
}

/// A value of a query is decoded as a browser's own encoder writes a text, and as nothing where it writes none.
///
/// Scenario: the values `4%2F0A-b_c`, `a+b%2Bc`, the empty one, `%C3%A9`, `100%`, and `%FF` are decoded.
///
/// Expected behavior:
/// - each of the first five is the text that it writes: an escaped `/`, a space for a `+` and a plus for `%2B`, nothing, one letter of two bytes, and a `%` that escapes nothing as itself;
/// - the last, which is no UTF-8, is none.
#[test]
fn a_value_is_decoded_as_a_browser_writes_a_text() {
    for (value, text) in [
        ("4%2F0A-b_c", Some("4/0A-b_c")),
        ("a+b%2Bc", Some("a b+c")),
        ("", Some("")),
        ("%C3%A9", Some("\u{e9}")),
        ("100%", Some("100%")),
        ("%FF", None),
    ] {
        assert_eq!(decoded(value).as_deref(), text, "{value}");
    }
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

/// A body is waited for ten seconds at the most, however it comes, so that a request is never carried out long after what opened it has ended: a body that is still coming then is refused, as one that may be sent again.
///
/// Scenario: an endpoint reads 1024 bytes at the most, on a clock that jumps to the next end that anything waits for; a body of 9 bytes comes a byte a second, and then one of 1000 bytes does.
///
/// Expected behavior:
/// - the first is returned whole, after 9 seconds;
/// - the second is refused `busy`, after 10, with the sentence and the fix that this test writes out.
#[tokio::test(start_paused = true)]
async fn a_body_is_waited_for_ten_seconds_and_no_longer() {
    let mut answers = Vec::new();
    for length in [9, 1_000] {
        let began = Instant::now();
        let read = body(&HeaderMap::new(), Slow::of(length), LIMIT).await;
        answers.push((read, began.elapsed().as_secs()));
    }

    let refused = Stop::new(
        Code::Busy,
        "The body did not arrive whole within 10 seconds, the longest that this endpoint waits for one, so nothing that the request asks was done.",
        "Send the same request again, with the whole of its body at once, or a shorter one where the line is too slow for it.",
    );
    assert_eq!(
        answers,
        [(Ok(Bytes::from("x".repeat(9))), 9), (Err(refused), 10)]
    );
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
