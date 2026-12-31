// SPDX-License-Identifier: Apache-2.0
//! The two bounds of a question: how many bytes of an answer are read, and how long the whole may take.

use std::time::Duration;

use firstorder_outward::{Answer, Does, Redirects, TestServer, Unanswered};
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

/// A length that a head states is not believed for the memory that it asks, so that no server ends the program's task by it, whatever a caller takes.
///
/// Scenario: a question that takes as many bytes as a number can count is answered with a head that says the greatest length that the library reads, three bytes, and the connection's end.
///
/// Expected behavior:
/// - it is `Unreachable`, as any answer whose connection breaks before it is whole, with no panic.
#[tokio::test(start_paused = true)]
async fn a_length_that_no_memory_holds_ends_as_its_body_does() {
    let (_server, outward) = answering("200 OK\ncontent-length: 18446744073709551613", "abc");
    let mut asked = question(PLAIN);
    asked.greatest = usize::MAX;

    let answer = outward.ask(asked).await;

    assert_eq!(answer, Err(Unanswered::Unreachable));
}

/// Returns what a server does that sends `answer` at once but for its last `slow` bytes, and those one a second, the first of them at once.
fn ending_slowly(mut answer: Vec<u8>, slow: usize) -> Does {
    let slowly = answer.split_off(answer.len() - slow);
    Does::Trickles(answer, slowly)
}

/// The longest wait is one for the head and the body together, so that a call is late though neither alone took so long.
///
/// Scenario: a server whose head is whole six seconds after it was asked, and whose body of six bytes is whole six seconds after that, is asked a question that waits ten seconds, and one that waits thirteen.
///
/// Expected behavior:
/// - the first is `Late`, ten seconds after it was asked;
/// - the second comes whole, twelve seconds after it was asked.
#[tokio::test(start_paused = true)]
async fn a_head_and_a_body_have_one_longest_wait_between_them() {
    let whole = written("200 OK\ncontent-length: 6", "abcdef");
    let does = ending_slowly(whole, 13);

    assert_eq!(
        asked_within(10, vec![does.clone()]).await,
        (Err(Unanswered::Late), Duration::from_secs(10))
    );
    let (answer, after) = asked_within(13, vec![does]).await;
    assert_eq!(answer.unwrap().body, "abcdef");
    assert_eq!(after, Duration::from_secs(12));
}

/// The longest wait is one for a redirect and the answer that it leads to together, so that a server which leads a question on gives it no more time.
///
/// Scenario: a server whose redirect is whole six seconds after it was asked, and whose answer at the second address is whole six seconds after that, is asked a question that follows one redirect and waits ten seconds, and one that waits thirteen.
///
/// Expected behavior:
/// - the first is `Late`, ten seconds after it was asked;
/// - the second comes whole, twelve seconds after it was asked.
#[tokio::test(start_paused = true)]
async fn a_redirect_and_its_answer_have_one_longest_wait_between_them() {
    let moved = "301 Moved Permanently\nlocation: /things/8\ncontent-length: 0";
    let does = vec![
        ending_slowly(written(moved, ""), 7),
        ending_slowly(written("200 OK\ncontent-length: 5", "found"), 7),
    ];

    assert_eq!(
        asked_within(10, does.clone()).await,
        (Err(Unanswered::Late), Duration::from_secs(10))
    );
    let (answer, after) = asked_within(13, does).await;
    assert_eq!(answer.unwrap().body, "found");
    assert_eq!(after, Duration::from_secs(12));
}

/// Asks a server that does `does` a question that follows one redirect and waits `longest` seconds, and returns what it came to, and how long after it was asked.
async fn asked_within(longest: u64, does: Vec<Does>) -> (Result<Answer, Unanswered>, Duration) {
    let (_server, outward) = TestServer::start(does, None).unwrap();
    let mut asked = question(PLAIN);
    asked.longest = Duration::from_secs(longest);
    asked.redirects = Redirects::OnceOnTheSameServer;
    let began = Instant::now();
    let answer = outward.ask(asked).await;
    (answer, began.elapsed())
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
