// SPDX-License-Identifier: Apache-2.0
//! What a server hears of a question: what its caller wrote, and what is added to it, on a connection of its own.

use std::time::Duration;

use firstorder_outward::{Does, TestServer, called};
use http::{HeaderValue, StatusCode};
use tokio::time::sleep;

use crate::given::{PLAIN, answering, question, written};

/// Each question goes by a connection of its own, though the server leaves the one before it open, since a client that keeps a connection may send a question again by itself where that one breaks.
///
/// Scenario: a server answers whatever comes by its first connection with `one`, and whatever comes by its second with `two`, and leaves each open; it is asked a question, and a second one a second later, when nothing is left to be done for the first.
///
/// Expected behavior:
/// - the answer of the first question is `one`, and that of the second is `two`;
/// - the server heard two questions.
#[tokio::test(start_paused = true)]
async fn each_question_goes_by_a_connection_of_its_own() {
    let stays = |body: &str| Does::AnswersAndStays(written("200 OK\ncontent-length: 3", body));
    let does = vec![stays("one"), stays("two")];
    let (mut server, outward) = TestServer::start(does, None).unwrap();

    let first = outward.ask(question(PLAIN)).await.unwrap();
    sleep(Duration::from_secs(1)).await;
    let second = outward.ask(question(PLAIN)).await.unwrap();

    assert_eq!(first.body, "one");
    assert_eq!(second.body, "two");
    assert_eq!(server.heard().len(), 2);
}

/// A question is sent as its caller wrote it, with the server's name and the body's length added, and its answer is given as it came, whatever its status.
///
/// Scenario: a question by `POST` to a path with a query, with a header and a body of its own, is answered 418 with a header and a body.
///
/// Expected behavior:
/// - the server heard the method, the path and the query, then the header given, the server's name and port and the body's length and no other header, and then the body;
/// - the answer has the status 418, the header and the body.
#[tokio::test(start_paused = true)]
async fn a_question_is_sent_as_it_was_written_and_its_answer_given_as_it_came() {
    let (mut server, outward) =
        answering("418 I'm a teapot\nx-kind: a\ncontent-length: 5", "short");
    let mut asked = question("http://127.0.0.1:8080/things?of=7");
    asked.called = called!(POST, "/things");
    asked
        .headers
        .insert("x-given", HeaderValue::from_static("one"));
    asked.body = "stout".into();

    let answer = outward.ask(asked).await.unwrap();

    let sent = server.heard().concat();
    let (head, body) = sent.split_once("\r\n\r\n").unwrap();
    let mut lines: Vec<&str> = head.split("\r\n").collect();
    assert_eq!(lines.remove(0), "POST /things?of=7 HTTP/1.1");
    lines.sort_unstable();
    assert_eq!(
        lines,
        ["content-length: 5", "host: 127.0.0.1:8080", "x-given: one"]
    );
    assert_eq!(body, "stout");
    assert_eq!(answer.status, StatusCode::IM_A_TEAPOT);
    assert_eq!(answer.headers["x-kind"], "a");
    assert_eq!(answer.body, "short");
}
