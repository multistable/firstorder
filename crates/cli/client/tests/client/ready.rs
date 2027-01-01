// SPDX-License-Identifier: Apache-2.0
//! What the client reads of a server's readiness, by the status and the body of its answer, and of whom the server takes its caller for.

use firstorder_client::testing::{Answering, response};
use firstorder_client::{Client, Ready, Response, Stop};
use serde_json::json;
use wire::access::CallerView;
use wire::{Code, Envelope, Readiness, Sample};

/// A server says by its status whether it reaches its database, and by its body which build it is; what says neither as the server does is something else, and a call that nothing answered is none of the three.
///
/// Scenario: the client asks whether the server is ready where a build is answered with 200, with 503 and with 500, a page that holds no build with 200 and with 503, and where nothing answers.
///
/// Expected behavior:
/// - the first is ready and the second is not, each of the build that it answered, a field unknown here passed over;
/// - each of the next three is something else, in the transport's words for an answer that is no envelope;
/// - the last is the transport's refusal.
#[test]
fn readiness_is_told_by_the_status_and_the_build_by_the_body() {
    let build = json!({"version": "1.2.4", "build": "unreleased", "newer": true}).to_string();
    let read = Readiness {
        version: "1.2.4".to_owned(),
        build: "unreleased".to_owned(),
    };
    let another = Ready::Another(Box::new(response(Vec::new()).unread));
    let answers = [
        (200, build.as_str(), Ready::Yes(read.clone())),
        (503, build.as_str(), Ready::No(read)),
        (500, build.as_str(), another.clone()),
        (200, "<html>Another program</html>", another.clone()),
        (503, r#"{"status": "down"}"#, another),
    ];

    for (status, body, expected) in answers {
        let answer = Response {
            status,
            ..response(body.as_bytes().to_vec())
        };
        let transport = Answering::new(vec![Ok(answer)]);

        let ready = Client::new(&transport).ready();

        assert_eq!(ready, Ok(expected), "{status} {body}");
        assert_eq!(transport.calls(), [json!("ready")]);
    }

    let away = Box::new(Stop::new(Code::Away, "Nothing answered.", "Ask again."));
    let transport = Answering::new(vec![Err(away.clone())]);

    assert_eq!(Client::new(&transport).ready(), Err(away));
}

/// Whom the server takes its caller for is read as the server wrote it.
///
/// Scenario: the client asks who the caller is, and the server answers each caller of the samples.
///
/// Expected behavior:
/// - each is read, and written again as it came, after one call.
#[test]
fn the_caller_is_read_as_the_server_says() {
    for caller in CallerView::samples() {
        let envelope = Envelope::answered("caller", &caller, Vec::new());
        let body = serde_json::to_vec(&envelope).unwrap();
        let transport = Answering::new(vec![Ok(response(body))]);

        let read = Client::new(&transport).caller().unwrap();

        assert_eq!(json!(read.value), json!(caller));
        assert_eq!(read.written, json!(caller));
        assert_eq!(transport.calls(), [json!("caller")]);
    }
}
