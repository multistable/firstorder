// SPDX-License-Identifier: Apache-2.0
//! What a delivery is answered: by what became of it, or by the step that it did not pass before anything took it in.

use axum::body::Body;
use axum::http::HeaderMap;
use firstorder_http::testing::of_http_alone;
use firstorder_landing_api::endpoint;
use landing_application::{Received, Unverified};
use landing_domain::InstallationId;
use serde_json::{Value, json};

use crate::asking::{Does, GITHUB, Standing, Unending, WORDS, sent};

/// The most bytes of a delivery's body that the endpoint reads.
const LIMIT: usize = 2_097_152;

/// What to do about a delivery whose headers do not say which it is.
const HEADING: &str = "Send the delivery as the forge does, with the id that the forge gave it and the name of its event.";

/// Returns the answer that says that the program took a delivery, of which `outcome` became.
fn took(outcome: &str) -> (u16, Value) {
    let result = json!({ "outcome": outcome });
    let answer = json!({ "ok": true, "command": "receive", "result": result, "next_actions": [] });
    (200, answer)
}

/// Returns the answer of `status` that refuses a delivery by `code`, of `class`, in the sentence `message`, with `fix`.
fn refused(status: u16, [code, class, message, fix]: [&str; 4]) -> (u16, Value) {
    let error = json!({
        "code": code,
        "class": class,
        "message": message,
        "retryable": class == "transient",
    });
    let answer = json!({ "ok": false, "command": "receive", "error": error, "fix": fix, "next_actions": [] });
    (status, answer)
}

/// Returns the answer to a delivery for no app whose deliveries the program takes.
fn no_such_app() -> (u16, Value) {
    let words = [
        "no_object",
        "not_found",
        "The address names no app whose deliveries the program takes.",
        "Give the program the secret that the app's deliveries are signed with, or mend the address that the app sends them to.",
    ];
    refused(404, words)
}

/// Each thing that becomes of a delivery is answered by a status of its own: 200 for one that the program took, which says what became of it, since the forge sending it again would change nothing; and otherwise the status of a refusal, whose fix is for whoever runs the forge's app. One with no signature is answered as one with a wrong signature is.
///
/// Scenario: a delivery is sent over a stand-in that says each thing that may become of one: that `local` keeps it; that it names no pull, of `local` and of nobody; that it does not read, of `local` and of nobody; that its installation, 7, is nobody's; that it carries no signature; that its signature is not the forge's; that it carries no id; that it carries no event; and that its id is too long.
///
/// Expected behavior:
/// - each of the first five is 200, with the word `kept`, `no_pull` or `unreadable`, and nothing more;
/// - the sixth is 503 `no_route`, which may be made again, with the installation's number;
/// - the seventh and the eighth are 401 `not_signed_in`, in the same words;
/// - each of the last three is 422 `bad_request`, which may not be made again as it is, with a sentence that says which it was;
/// - no fix but a `bad_request`'s names a header, a method or a path.
#[tokio::test]
async fn each_thing_that_becomes_of_a_delivery_has_its_answer() {
    let local = || "local".parse().unwrap();
    let unsigned = || {
        let words = [
            "not_signed_in",
            "unauthenticated",
            "The delivery carries no signature of the forge's of its body.",
            "Give the forge's app and the program the same secret, and have the forge send the delivery again.",
        ];
        refused(401, words)
    };
    let headless = |message| refused(422, ["bad_request", "invalid", message, HEADING]);
    let no_route = [
        "no_route",
        "transient",
        "The delivery is for the installation 7 of the app, which is no active organisation's, so nothing of it was kept.",
        "Have the forge send the delivery again once an organisation has the installation.",
    ];
    let unreadable = |organisation, field| Received::Unreadable {
        organisation,
        field,
    };
    let expected = [
        (Received::Kept(local()), took("kept")),
        (Received::NoPull(Some(local())), took("no_pull")),
        (Received::NoPull(None), took("no_pull")),
        (unreadable(Some(local()), Some("ref")), took("unreadable")),
        (unreadable(None, None), took("unreadable")),
        (
            Received::NoRoute(InstallationId::numbered(7)),
            refused(503, no_route),
        ),
        (Received::Unverified(Unverified::NoSignature), unsigned()),
        (Received::Unverified(Unverified::Mismatched), unsigned()),
        (
            Received::Unverified(Unverified::NoId),
            headless("The delivery carries no id."),
        ),
        (
            Received::Unverified(Unverified::NoEvent),
            headless("The delivery carries no name of its event."),
        ),
        (
            Received::LongId,
            headless("The delivery's id is longer than the program keeps one."),
        ),
    ];

    for (received, expected) in expected {
        let endpoint = Standing::new(Does::Says(received.clone())).endpoint();

        let answered = sent(&endpoint, GITHUB, &[], "{}").await;

        assert_eq!(answered, expected, "{received:?}");
        assert_eq!(of_http_alone(&answered.1), None, "{received:?}");
    }
}

/// A delivery is handed on as it arrived: its headers, and its body byte for byte, up to the most that the endpoint reads, since the forge's signature is of those bytes.
///
/// Scenario: a delivery is sent with two header lines and a body of white space, a byte that is no text and an escape of JSON; and one of 2097152 bytes that are no text.
///
/// Expected behavior:
/// - each is answered 200;
/// - what takes them in was handed each once, in their order, with the headers and the bytes that were sent.
#[tokio::test]
async fn a_delivery_is_handed_on_byte_for_byte() {
    let standing = Standing::new(Does::Says(Received::NoPull(None)));
    let endpoint = standing.endpoint();
    let headers = [
        ("x-github-event", "push"),
        ("x-hub-signature-256", "sha256=00"),
    ];
    let bodies = [
        b" {\"a\":\t\"\xFF\\u00e9\"}\r\n".to_vec(),
        vec![0xFF; LIMIT],
    ];

    for body in &bodies {
        let answered = sent(&endpoint, GITHUB, &headers, body.clone()).await;
        assert_eq!(answered, took("no_pull"));
    }

    let headers = headers.map(|(name, value)| (name.parse().unwrap(), value.parse().unwrap()));
    let headers = HeaderMap::from_iter(headers);
    assert_eq!(
        standing.handed(),
        bodies.map(|body| (headers.clone(), body))
    );
}

/// A body that is longer than the endpoint reads is refused, and nothing takes the delivery in; one that says so itself is refused before any of it is read.
///
/// Scenario: a delivery is sent whose body is 2097153 bytes, one past the most, and states no length; and one that states that length, of whose body nothing ever comes.
///
/// Expected behavior:
/// - each is 422 `bad_request`, with a fix that says the most;
/// - nothing was handed either.
#[tokio::test(start_paused = true)]
async fn a_body_past_the_most_is_refused_and_nothing_takes_it_in() {
    let standing = Standing::new(Does::Says(Received::NoPull(None)));
    let endpoint = standing.endpoint();
    let stated = (LIMIT + 1).to_string();

    let longer = sent(&endpoint, GITHUB, &[], vec![b' '; LIMIT + 1]).await;
    let unread = [("content-length", stated.as_str())];
    let unread = sent(&endpoint, GITHUB, &unread, Body::new(Unending)).await;

    let words = [
        "bad_request",
        "invalid",
        "The body was not read whole: it holds more than 2097152 bytes, the most that this endpoint reads, or did not arrive whole.",
        "Send a body of 2097152 bytes at most, whole.",
    ];
    assert_eq!(longer, refused(422, words));
    let words = [
        "bad_request",
        "invalid",
        "The body holds more than 2097152 bytes, the most that this endpoint reads.",
        "Send a body of 2097152 bytes at most.",
    ];
    assert_eq!(unread, refused(422, words));
    assert_eq!(standing.handed(), []);
}

/// A delivery for an app whose deliveries the program does not take is refused with its body unread, in the same words whether there is no such app or the program was given no secret of that app's. The app's name is read as an address writes it.
///
/// Scenario: a delivery of whose body nothing ever comes is sent to the app `gitlab`, to `GitHub`, and to `github` of a program that takes no app's deliveries; and one with a body to `%67ithub`, which is `github` once its percent-encoding is read.
///
/// Expected behavior:
/// - each of the first three is 404 `no_object`, in one sentence with one fix, and nothing was handed them;
/// - the last is answered 200.
#[tokio::test(start_paused = true)]
async fn an_app_that_the_program_takes_none_of_is_refused_unread() {
    let standing = Standing::new(Does::Says(Received::NoPull(None)));
    let own = standing.endpoint();
    let deaf = endpoint(None::<Standing>);
    let asks = [
        (&own, "/v1/deliveries/gitlab"),
        (&own, "/v1/deliveries/GitHub"),
        (&deaf, GITHUB),
    ];

    for (endpoint, path) in asks {
        let answered = sent(endpoint, path, &[], Body::new(Unending)).await;
        assert_eq!(answered, no_such_app(), "{path}");
        assert_eq!(of_http_alone(&answered.1), None, "{path}");
    }
    assert_eq!(standing.handed(), []);

    let encoded = sent(&own, "/v1/deliveries/%67ithub", &[], "{}").await;
    assert_eq!(encoded, took("no_pull"));
}

/// An address whose app is no text once its percent-encoding is read is refused as one that no endpoint reads, by a program that takes deliveries and by one that takes none.
///
/// Scenario: a delivery is sent to `/v1/deliveries/%ff` of each.
///
/// Expected behavior:
/// - each is 422 `bad_request`, with the path as it was sent and a fix that says how the app is named;
/// - nothing was handed it.
#[tokio::test]
async fn an_app_that_is_no_text_is_refused_before_anything_is_read() {
    let standing = Standing::new(Does::Says(Received::NoPull(None)));

    for endpoint in [standing.endpoint(), endpoint(None::<Standing>)] {
        let (status, answer) = sent(&endpoint, "/v1/deliveries/%ff", &[], "{}").await;

        assert_eq!(status, 422);
        assert_eq!(answer["error"]["code"], "bad_request");
        assert_eq!(
            answer["error"]["message"],
            "No endpoint reads `POST /v1/deliveries/%ff`: an `{app}` of its path is no text of UTF-8 once its percent-encoding is read."
        );
        assert_eq!(
            answer["fix"],
            "Name the app by its word, as `POST /v1/deliveries/{app}` takes it."
        );
    }
    assert_eq!(standing.handed(), []);
}

/// A delivery whose taking in panics is answered as the program's own failure, and nothing of the panic's words reaches its caller.
///
/// Scenario: a delivery is sent over a stand-in that panics with marked words.
///
/// Expected behavior:
/// - it is 500 `bug`, whose sentence says that the request's work panicked, and the marked words are nowhere in it.
#[tokio::test]
async fn a_delivery_whose_work_panics_is_answered_a_bug_with_none_of_its_words() {
    let endpoint = Standing::new(Does::Panics).endpoint();

    let (status, answer) = sent(&endpoint, GITHUB, &[], "{}").await;

    assert_eq!((status, &answer["error"]["code"]), (500, &json!("bug")));
    let message = &answer["error"]["message"];
    assert_eq!(message, "The request's work did not end: it panicked.");
    assert!(!answer.to_string().contains(WORDS), "{answer}");
}
