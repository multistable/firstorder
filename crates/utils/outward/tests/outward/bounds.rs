// SPDX-License-Identifier: Apache-2.0
//! The two bounds of a question: how many bytes of an answer are read, and how long the whole may take.

use std::time::Duration;

use firstorder_outward::{Answer, Does, TestServer, Unanswered};
use http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use tokio::time::Instant;

use crate::given::{PLAIN, answering, question, written};

/// Returns `headers`, each a name and its value.
fn headers(headers: &[(&'static str, &'static str)]) -> HeaderMap {
    headers
        .iter()
        .map(|(name, value)| {
            (
                HeaderName::from_static(name),
                HeaderValue::from_static(value),
            )
        })
        .collect()
}

/// An answer of the greatest length comes whole, and one that is a byte longer is none, whether its head says its length or not.
///
/// Scenario: a question that takes sixteen bytes is answered 200 with a body of sixteen, and then with one of seventeen; each once with a head that says the length, and once with one that says none, so that the body ends as the connection does.
///
/// Expected behavior:
/// - both bodies of sixteen come whole;
/// - both of seventeen are `TooLong`, with the status 200 and the headers that they came with.
#[tokio::test(start_paused = true)]
async fn an_answer_is_read_up_to_the_greatest_and_no_byte_further() {
    for (stated, body) in [(Some("16"), "0123456789abcdef"), (None, "0123456789abcdef")] {
        let head = stated.map_or("200 OK".to_owned(), |length| {
            format!("200 OK\ncontent-length: {length}")
        });
        let (_server, outward) = answering(&head, body);

        let answer = outward.ask(question(PLAIN)).await;

        let whole = Answer {
            status: StatusCode::OK,
            headers: headers(stated.map(|length| ("content-length", length)).as_slice()),
            body: body.into(),
        };
        assert_eq!(answer, Ok(whole), "{stated:?}");
    }
    for (stated, body) in [
        (Some("17"), "0123456789abcdefg"),
        (None, "0123456789abcdefg"),
    ] {
        let head = stated.map_or("200 OK".to_owned(), |length| {
            format!("200 OK\ncontent-length: {length}")
        });
        let (_server, outward) = answering(&head, body);

        let answer = outward.ask(question(PLAIN)).await;

        let long = Unanswered::TooLong {
            status: StatusCode::OK,
            headers: headers(stated.map(|length| ("content-length", length)).as_slice()),
        };
        assert_eq!(answer, Err(long), "{stated:?}");
    }
}

/// An answer whose head says that it is too long is refused at its head, before any of its body has come.
///
/// Scenario: a question that takes sixteen bytes and waits ten seconds is answered 503, with a head that says a body of a gibibyte, whose bytes come one a second.
///
/// Expected behavior:
/// - it is `TooLong`, with the status 503 and the headers, which its caller reads as it would those of a short one;
/// - no time has passed.
#[tokio::test(start_paused = true)]
async fn an_answer_that_says_it_is_too_long_is_refused_before_its_body() {
    let head = written("503 Service Unavailable\ncontent-length: 1073741824", "");
    let does = vec![Does::Trickles(head, vec![b'a'; 60])];
    let (_server, outward) = TestServer::start(does, None).unwrap();
    let began = Instant::now();

    let answer = outward.ask(question(PLAIN)).await;

    let long = Unanswered::TooLong {
        status: StatusCode::SERVICE_UNAVAILABLE,
        headers: headers(&[("content-length", "1073741824")]),
    };
    assert_eq!(answer, Err(long));
    assert_eq!(began.elapsed(), Duration::ZERO);
}

/// The longest wait is of the whole call, so that an answer which goes on coming ends it as one that never begins does.
///
/// Scenario: three servers are each asked a question that waits ten seconds: one answers a head at once and its body of sixteen bytes one a second, one hears the question and says nothing, and one sends its body of eight bytes one a second. The clock is the test's, and moves where every task waits.
///
/// Expected behavior:
/// - the first two are `Late`, each ten seconds after it was asked;
/// - the third comes whole, seven seconds after it was asked.
#[tokio::test(start_paused = true)]
async fn an_answer_that_is_not_whole_by_the_longest_wait_is_late() {
    let trickling = |length: usize| {
        let head = written(&format!("200 OK\ncontent-length: {length}"), "");
        Does::Trickles(head, vec![b'a'; length])
    };

    for does in [trickling(16), Does::KeepsSilent] {
        let (_server, outward) = TestServer::start(vec![does.clone()], None).unwrap();
        let began = Instant::now();
        let answer = outward.ask(question(PLAIN)).await;

        assert_eq!(answer, Err(Unanswered::Late), "{does:?}");
        assert_eq!(began.elapsed(), Duration::from_secs(10), "{does:?}");
    }
    let (_server, outward) = TestServer::start(vec![trickling(8)], None).unwrap();
    let began = Instant::now();
    let answer = outward.ask(question(PLAIN)).await.unwrap();

    assert_eq!(answer.body, "aaaaaaaa");
    assert_eq!(began.elapsed(), Duration::from_secs(7));
}
