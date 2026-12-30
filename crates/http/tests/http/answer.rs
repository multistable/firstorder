// SPDX-License-Identifier: Apache-2.0
//! How an answer is written alike at every endpoint, held to each byte of its body, to its status and to its media type.

use std::collections::BTreeMap;
use std::future::pending;

use axum::body::to_bytes;
use axum::http::{Method, Uri, header};
use axum::response::Response;
use firstorder_http::{Stop, answered, bug, lines, refused, unended, unread};
use serde_json::json;
use wire::Code;

/// Returns the status of `response`, its media type, and its body as text.
async fn read(response: Response) -> (u16, String, String) {
    let status = response.status().as_u16();
    let media = response.headers()[header::CONTENT_TYPE].to_str().unwrap();
    let media = media.to_owned();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, media, String::from_utf8(body.into()).unwrap())
}

/// Returns what [`read`] gives of an answer of `status` whose body is `body`, one object of JSON.
fn object(status: u16, body: &str) -> (u16, String, String) {
    (status, "application/json".to_owned(), body.to_owned())
}

/// A result is answered 200, in the envelope that every command answers.
///
/// Scenario: the command `edit` gives the revision 2.
///
/// Expected behavior:
/// - the answer is 200, and its one object of JSON says that `edit` did what was asked, with the result, and nothing to run next.
#[tokio::test]
async fn a_result_is_answered_in_the_envelope() {
    let answer = read(answered("edit", json!({ "revision": 2 }))).await;

    let body = r#"{"ok":true,"command":"edit","result":{"revision":2},"next_actions":[]}"#;
    assert_eq!(answer, object(200, body));
}

/// A refusal is answered with the HTTP status of its class, in the envelope that every command answers, with its fix.
///
/// Scenario: the command `edit` is refused by a code of each class: `no_card`, `stale`, `not_signed_in`, `person_only`, `bad_request`, `busy`, `bug` and `usage`.
///
/// Expected behavior:
/// - the statuses are 404, 409, 401, 403, 422, 503, 500 and 400;
/// - the first answer's one object of JSON holds the command, the code, its class, the sentence, that it is not worth sending again, the fix, and nothing to run next.
#[tokio::test]
async fn a_refusal_is_answered_with_its_classs_status() {
    let mut answers = Vec::new();
    for code in [
        Code::NoCard,
        Code::Stale,
        Code::NotSignedIn,
        Code::PersonOnly,
        Code::BadRequest,
        Code::Busy,
        Code::Bug,
        Code::Usage,
    ] {
        let stop = Stop::new(code, "It was not done.", "Do it otherwise.");
        answers.push(read(refused("edit", stop)).await);
    }

    let statuses: Vec<u16> = answers.iter().map(|(status, _, _)| *status).collect();
    assert_eq!(statuses, [404, 409, 401, 403, 422, 503, 500, 400]);
    let body = r#"{"ok":false,"command":"edit","error":{"code":"no_card","class":"not_found","message":"It was not done.","retryable":false},"fix":"Do it otherwise.","next_actions":[]}"#;
    assert_eq!(answers[0], object(404, body));
}

/// A page of lines is answered 200, each line one object of JSON that a line feed ends.
///
/// Scenario: a page of two lines is answered, and then one of none.
///
/// Expected behavior:
/// - the first holds the two in their order, each ended by a line feed, and the second nothing;
/// - each says that it is lines of JSON.
#[tokio::test]
async fn a_page_is_answered_as_lines() {
    let two = read(lines(&[json!({ "seq": 1 }), json!({ "seq": 2 })])).await;
    let none = read(lines::<u8>(&[])).await;

    let page = |text: &str| (200, "application/x-ndjson".to_owned(), text.to_owned());
    assert_eq!(two, page("{\"seq\":1}\n{\"seq\":2}\n"));
    assert_eq!(none, page(""));
}

/// What does not write as JSON is answered as a fault of the program's own, and never as a part of what was to be said.
///
/// Scenario: a map whose names are no text, which JSON cannot hold, is given as a command's result, and then as the second line of a page whose first line does write.
///
/// Expected behavior:
/// - each is 500, and its one object of JSON is a `bug` that says that the answer did not write, with nothing of the first line.
#[tokio::test]
async fn an_answer_that_does_not_write_is_a_bug() {
    let unnamed = BTreeMap::from([((1, 2), 3)]);

    let result = read(answered("edit", &unnamed)).await;
    let page = read(lines(&[BTreeMap::new(), unnamed])).await;

    let body = r#"{"ok":false,"command":"","error":{"code":"bug","class":"bug","message":"The answer did not write as JSON.","retryable":false},"next_actions":[]}"#;
    assert_eq!(result, object(500, body));
    assert_eq!(page, object(500, body));
}

/// A path that is no text is refused in one sentence, which names the parts that such a path has, with the fix that the endpoint's context gives.
///
/// Scenario: a `GET` of `/v1/things/%FF?page=1` is answered as one whose path is no text, where the path of such an endpoint holds a `{thing}`.
///
/// Expected behavior:
/// - it is 422 `bad_request`, of the method and the path as they were sent, without the query;
/// - its sentence names the part, and its fix is the one that was given.
#[tokio::test]
async fn a_path_that_is_no_text_is_refused_in_one_sentence() {
    let uri = Uri::from_static("/v1/things/%FF?page=1");

    let answer = read(unread(
        &Method::GET,
        &uri,
        "a `{thing}`",
        "Name the thing by its id.",
    ))
    .await;

    let body = r#"{"ok":false,"command":"GET /v1/things/%FF","error":{"code":"bad_request","class":"invalid","message":"No endpoint reads `GET /v1/things/%FF`: a `{thing}` of its path is no text of UTF-8 once its percent-encoding is read.","retryable":false},"fix":"Name the thing by its id.","next_actions":[]}"#;
    assert_eq!(answer, object(422, body));
}

/// Work that did not end is refused as a fault of the program's own, by a sentence that says whether it panicked or was cancelled, and that holds none of the panic's words.
///
/// Scenario: a task panics with marked words, and another is cancelled; the refusal is asked for each, and for a task that is gone.
///
/// Expected behavior:
/// - the first says that the work panicked, and nothing of the marked words;
/// - each other says that it was cancelled;
/// - each says to report the refusal, with the request that met it.
#[tokio::test]
async fn work_that_did_not_end_is_refused_by_how_it_stopped() {
    let panicked = tokio::spawn(async { panic!("marked words") }).await;
    let cancelled = tokio::spawn(pending::<()>());
    cancelled.abort();
    let cancelled = cancelled.await.unwrap_err();

    let refusals = [
        unended(panicked.as_ref().err()),
        unended(Some(&cancelled)),
        unended(None),
    ];

    let because = |why: &str| {
        Stop::new(
            Code::Bug,
            &format!("The request's work did not end: it {why}."),
            "Report the refusal, with the request that met it.",
        )
    };
    let [panicked, cancelled, gone] = ["panicked", "was cancelled", "was cancelled"].map(because);
    assert_eq!(refusals, [panicked.clone(), cancelled, gone]);
    assert_eq!(
        bug("The request's work did not end: it panicked."),
        panicked
    );
}
