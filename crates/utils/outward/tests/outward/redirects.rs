// SPDX-License-Identifier: Apache-2.0
//! Where an answer that leads elsewhere is followed, and where it is the answer.

use firstorder_outward::{Does, Question, Redirects, TestServer, called};
use http::{HeaderValue, StatusCode};

use crate::given::{PLAIN, question, written};

/// Returns a question with a token, which follows a redirect once on the server that it asks.
fn following() -> Question {
    let mut asked = question(PLAIN);
    asked.redirects = Redirects::OnceOnTheSameServer;
    asked
        .headers
        .insert("authorization", HeaderValue::from_static("Bearer made-up"));
    asked
}

/// Returns a server that answers its first question `status` with the location `location`, and a second 200, and what asks it.
fn leading(status: &str, location: &str) -> (TestServer, firstorder_outward::Outward) {
    let does = vec![
        Does::Answers(written(
            &format!("{status}\nlocation: {location}\ncontent-length: 5"),
            "moved",
        )),
        Does::Answers(written("200 OK\ncontent-length: 5", "found")),
    ];
    TestServer::start(does, None).unwrap()
}

/// Returns the first line of each question that `server` heard.
fn asked(server: &mut TestServer) -> Vec<String> {
    let heard = server.heard();
    heard
        .iter()
        .map(|question| question.lines().next().unwrap().to_owned())
        .collect()
}

/// A redirect to the server that was asked is followed as part of the one call, with what the question carries.
///
/// Scenario: a question that follows one redirect is answered by each status that leads elsewhere, 301, 302, 303, 307 and 308, once with a path of the same server and once with its whole address, whose name and port are written otherwise.
///
/// Expected behavior:
/// - the answer is that of the second address, 200;
/// - the server was asked at the first address and then at the second, and heard the token at both.
#[tokio::test(start_paused = true)]
async fn a_redirect_to_the_same_server_is_followed() {
    for status in [
        "301 Moved Permanently",
        "302 Found",
        "303 See Other",
        "307 Temporary Redirect",
        "308 Permanent Redirect",
    ] {
        for location in ["/things/8?of=all", "http://127.0.0.1:80/things/8?of=all"] {
            let (mut server, outward) = leading(status, location);

            let answer = outward.ask(following()).await.unwrap();

            let heard = server.heard();
            assert_eq!(answer.body, "found", "{status} {location}");
            assert_eq!(heard.len(), 2, "{status} {location}");
            for (question, line) in heard.iter().zip([
                "GET /things/7 HTTP/1.1\r\n",
                "GET /things/8?of=all HTTP/1.1\r\n",
            ]) {
                assert!(question.starts_with(line), "{question}");
                assert!(
                    question.contains("\r\nauthorization: Bearer made-up\r\n"),
                    "{question}"
                );
            }
        }
    }
}

/// A redirect to another server, or to an address that may not be asked, is never followed, so that what a question carries reaches nobody but the server that it was meant for.
///
/// Scenario: a question with a token, which follows one redirect on the same server, is answered 301 with a location of another name, of another port, of another scheme, of another name with no scheme before it, in two forms that name no whole address and no path from the root, and on the same server with a user before its name.
///
/// Expected behavior:
/// - each time the redirect is the answer, with its status and its location;
/// - each time one question was heard, at the first address.
#[tokio::test(start_paused = true)]
async fn a_redirect_to_another_server_is_the_answer() {
    for location in [
        "http://127.0.0.2/things/8",
        "http://127.0.0.1:8080/things/8",
        "https://127.0.0.1/things/8",
        "//127.0.0.2/things/8",
        "8",
        "?of=8",
        "http://someone@127.0.0.1/things/8",
    ] {
        let (mut server, outward) = leading("301 Moved Permanently", location);

        let answer = outward.ask(following()).await.unwrap();

        assert_eq!(answer.status, StatusCode::MOVED_PERMANENTLY, "{location}");
        assert_eq!(answer.headers["location"], location);
        assert_eq!(asked(&mut server), ["GET /things/7 HTTP/1.1"], "{location}");
    }
}

/// A redirect is followed once, and only for a question by `GET` whose caller asked for it, by an answer whose status leads elsewhere.
///
/// Scenario: a server that answers a second question 200 is asked by a question that follows none; by one by `POST`; and by one whose answer has a location and the status 201, and then 304. Then a server that leads each question on to another path is asked by one that follows one redirect.
///
/// Expected behavior:
/// - each of the first four has the first answer, and asked once;
/// - the last has the second redirect as its answer, and asked twice.
#[tokio::test(start_paused = true)]
async fn a_redirect_is_followed_once_and_only_where_it_was_asked_for() {
    let mut none = following();
    none.redirects = Redirects::None;
    let mut post = following();
    post.called = called!(POST, "/things");
    for (question, status, line) in [
        (none, "301 Moved Permanently", "GET /things/7 HTTP/1.1"),
        (post, "307 Temporary Redirect", "POST /things/7 HTTP/1.1"),
        (following(), "201 Created", "GET /things/7 HTTP/1.1"),
        (following(), "304 Not Modified", "GET /things/7 HTTP/1.1"),
    ] {
        let (mut server, outward) = leading(status, "/things/8");

        let answer = outward.ask(question).await.unwrap();

        assert!(status.starts_with(answer.status.as_str()), "{answer:?}");
        assert_eq!(asked(&mut server), [line], "{status}");
    }

    let on = |to: &str| {
        let head = format!("302 Found\nlocation: {to}\ncontent-length: 0");
        Does::Answers(written(&head, ""))
    };
    let does = vec![on("/things/8"), on("/things/9"), on("/things/10")];
    let (mut server, outward) = TestServer::start(does, None).unwrap();

    let answer = outward.ask(following()).await.unwrap();

    assert_eq!(answer.headers["location"], "/things/9");
    assert_eq!(
        asked(&mut server),
        ["GET /things/7 HTTP/1.1", "GET /things/8 HTTP/1.1"]
    );
}
