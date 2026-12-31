// SPDX-License-Identifier: Apache-2.0
//! What a server hears of a question: what its caller wrote, and what is added to it.

use firstorder_outward::called;
use http::{HeaderValue, StatusCode};

use crate::given::{answering, question};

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
