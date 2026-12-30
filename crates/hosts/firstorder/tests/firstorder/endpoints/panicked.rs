// SPDX-License-Identifier: Apache-2.0
//! What the board's endpoints answer a request whose work panics, asked over HTTP of the board's router, served in the test's own process over stores whose making panics. The built program is not run, since no request is known to make it panic, and no database is asked.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};

use tokio::net::TcpListener;
use wire::access::OrganisationId;

use crate::calls::{CARD, by, cards_of, made_up, pairs, parsed, request};
use crate::running::WAIT;
use crate::serve::{LOCAL, LOOPBACK};

/// The marked words of the panic.
const WORDS: &str = "Tapirwords";

/// Panics with the marked words where a request's work asks for its organisation's stores.
fn panics(
    _: &OrganisationId,
) -> board_api::Stores<board_infrastructure::PostgresStore, access_infrastructure::PostgresStore> {
    panic!("{WORDS}")
}

/// Sends `method` to `path` at `listen`, by a token of `local`, and returns the whole of what it answers, its head too.
fn answered(listen: SocketAddr, method: &str, path: &str) -> String {
    let mut stream = TcpStream::connect(listen).unwrap();
    stream.set_read_timeout(Some(WAIT)).unwrap();
    let headers = by(&made_up(LOCAL), None);
    write!(stream, "{}", request(method, path, &pairs(&headers), "{}")).unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    answer
}

/// A request whose work panics is answered as the program's own failure, at each endpoint, and nothing of the panic's words, which may hold a value from outside, reaches its caller.
///
/// Scenario: the board's router is served over stores whose making panics with marked words; a card is created, the cards listed, a comment sent to a card, a card read, the feed read, the settings read, the tags listed, a tag read and the whole policy read, each by a token of the organisation that its address names, so that the work of each comes to ask for its stores.
///
/// Expected behavior:
/// - each is answered 500 `bug`, for the reason `panicked`, by a sentence that says that the request's work panicked, and nothing more;
/// - the marked words are in no byte of any answer, its head or its body.
#[tokio::test]
async fn a_request_whose_work_panics_is_answered_a_bug_with_none_of_its_words() {
    let socket = TcpListener::bind(LOOPBACK).await.unwrap();
    let listen = socket.local_addr().unwrap();
    let card = format!("{}/{CARD}", cards_of(LOCAL));
    let asked = [
        ("POST", cards_of(LOCAL)),
        ("GET", cards_of(LOCAL)),
        ("POST", format!("{card}/comment")),
        ("GET", card),
        ("GET", format!("/v1/orgs/{LOCAL}/feed")),
        ("GET", format!("/v1/orgs/{LOCAL}/settings")),
        ("GET", format!("/v1/orgs/{LOCAL}/tags")),
        ("GET", format!("/v1/orgs/{LOCAL}/tags/paused")),
        ("GET", format!("/v1/orgs/{LOCAL}/policy")),
    ];

    let asking = tokio::task::spawn_blocking(move || {
        asked.map(|(method, path)| answered(listen, method, &path))
    });
    let answers = tokio::select! {
        answers = asking => answers.unwrap(),
        ended = axum::serve(socket, board_api::endpoints(panics)) => panic!("the server ended: {ended:?}"),
    };

    for answer in answers {
        assert!(!answer.contains(WORDS), "{answer}");
        let (status, body) = parsed(&answer);
        assert_eq!(status, 500, "{body}");
        assert_eq!(body["error"]["code"], "bug", "{body}");
        assert_eq!(body["error"]["reason"], "panicked", "{body}");
        assert_eq!(
            body["error"]["message"], "The request's work did not end: it panicked.",
            "{body}"
        );
    }
}
