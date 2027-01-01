// SPDX-License-Identifier: Apache-2.0
//! Why a question has no answer, told by its type, and how often it was asked until then.

use firstorder_outward::{Does, TestServer, Unanswered, called, may_be_asked};

use crate::given::{PLAIN, SECRET, answering, authority, proof, question, written};

/// A question that nobody takes, or whose connection breaks, has no answer, and is told as the one or the other, since only the second may have been heard; and it is asked no second time, since whether to ask again is its caller's.
///
/// Scenario: a question is asked where nobody is; then of a server that hears it and ends the connection with no word, and that would answer a second one well; and then of one that ends the connection three bytes into a body of sixteen, and that would answer a second one well too.
///
/// Expected behavior:
/// - the first is `Unconnected`, and each of the others `Unreachable`;
/// - each of the two servers heard the question once.
#[tokio::test(start_paused = true)]
async fn a_question_that_nobody_answers_is_asked_once() {
    let (_nobody, outward) = TestServer::start(Vec::new(), None).unwrap();
    assert_eq!(
        outward.ask(question(PLAIN)).await,
        Err(Unanswered::Unconnected)
    );

    for broken in [Vec::new(), written("200 OK\ncontent-length: 16", "abc")] {
        let well = written("200 OK\ncontent-length: 2", "ok");
        let does = vec![Does::Answers(broken.clone()), Does::Answers(well)];
        let (mut server, outward) = TestServer::start(does, None).unwrap();

        let answer = outward.ask(question(PLAIN)).await;

        assert_eq!(answer, Err(Unanswered::Unreachable), "{broken:?}");
        assert_eq!(server.heard().len(), 1, "{broken:?}");
    }
}

/// A server is asked over TLS only where an authority that the caller believes vouches for its certificate, for the name that is asked.
///
/// Scenario: a question to `forge.example` over TLS is taken by a server with a certificate for that name of the believed authority; then by one with a certificate for that name of another authority; and then by one with a certificate for `other.example` of the believed one.
///
/// Expected behavior:
/// - the first answers;
/// - the other two are `Unbelieved`, and neither heard the question.
#[tokio::test(start_paused = true)]
async fn a_server_that_is_not_believed_hears_no_question() {
    let (believed, other) = (authority(), authority());
    let well = vec![Does::Answers(written("200 OK\ncontent-length: 2", "ok"))];
    let shown = proof("forge.example", &believed, &believed);
    let (mut server, outward) = TestServer::start(well.clone(), Some(&shown)).unwrap();

    let answer = outward.ask(question(SECRET)).await.unwrap();

    assert_eq!(answer.body, "ok");
    assert_eq!(server.heard().len(), 1);
    for (host, signer) in [("forge.example", &other), ("other.example", &believed)] {
        let shown = proof(host, signer, &believed);
        let (mut server, outward) = TestServer::start(well.clone(), Some(&shown)).unwrap();

        let answer = outward.ask(question(SECRET)).await;

        assert_eq!(answer, Err(Unanswered::Unbelieved), "{host}");
        assert_eq!(server.heard(), Vec::<String>::new(), "{host}");
    }
}

/// A question goes over TLS, or in the clear to a loopback address that is written as an address, and nowhere else.
///
/// Scenario: a server that would answer each is asked in the clear by a name, by `localhost`, by an address of a private network, by one of every machine's, and by a loopback address with an empty pair of brackets after it, which is looked up as a name, with a port and with none; by an address with a user before its host, over TLS and at a loopback address; by another scheme; and by a path with no server.
///
/// Expected behavior:
/// - each is `Address`, and the server heard none;
/// - an address of `https`, and each form of a loopback address in the clear, is one that may be asked.
#[tokio::test(start_paused = true)]
async fn a_question_in_the_clear_goes_to_a_loopback_address_alone() {
    let (mut server, outward) = answering("200 OK\ncontent-length: 2", "ok");

    for address in [
        "http://forge.example/things/7",
        "http://localhost/things/7",
        "http://10.0.0.7/things/7",
        "http://0.0.0.0/things/7",
        "http://127.0.0.1[]/things/7",
        "http://127.0.0.1[]:8080/things/7",
        "https://someone@forge.example/things/7",
        "http://someone@127.0.0.1/things/7",
        "ftp://127.0.0.1/things/7",
        "/things/7",
    ] {
        let answer = outward.ask(question(address)).await;

        assert_eq!(answer, Err(Unanswered::Address), "{address}");
    }
    assert_eq!(server.heard(), Vec::<String>::new());
    for address in [
        "https://forge.example/things/7",
        "https://10.0.0.7:8443/",
        "http://127.0.0.1:8080/",
        "http://127.8.8.8/",
        "http://[::1]:8080/",
    ] {
        assert!(may_be_asked(&address.parse().unwrap()), "{address}");
    }
}

/// A question by `CONNECT`, which asks for a way through a server and for no answer, is refused before anything is sent, since the library would write its path and its query into a log line.
///
/// Scenario: a server that would answer it is asked a question by `CONNECT` at a loopback address.
///
/// Expected behavior:
/// - it is `Address`, and the server heard nothing.
#[tokio::test(start_paused = true)]
async fn a_question_by_connect_is_refused() {
    let (mut server, outward) = answering("200 OK\ncontent-length: 2", "ok");
    let mut asked = question(PLAIN);
    asked.called = called!(CONNECT, "/things/{thing}");

    let answer = outward.ask(asked).await;

    assert_eq!(answer, Err(Unanswered::Address));
    assert_eq!(server.heard(), Vec::<String>::new());
}

/// What a caller could write into a log line of an answer, or of why there is none, holds no header, no part of a body and no word of a library's.
///
/// Scenario: a question whose address holds a word is answered 200, and then 200 with a body that is too long, each with a header that holds a secret; it is asked where nobody is, of a server that ends the connection with no word, of one that is silent, at an address that may not be asked, and of a server that is not believed; and each outcome is written by its `Debug`.
///
/// Expected behavior:
/// - each is exactly its case, with the status where there is one, and the count of the body's bytes where it came whole.
#[tokio::test(start_paused = true)]
async fn an_outcome_is_written_in_the_crate_s_own_words() {
    let (believed, other) = (authority(), authority());
    let shown = proof("forge.example", &other, &believed);
    let well = Does::Answers(written(
        "200 OK\nset-cookie: secret\ncontent-length: 6",
        "secret",
    ));
    let long = Does::Answers(written(
        "200 OK\nset-cookie: secret\ncontent-length: 17",
        "",
    ));

    for (does, shown, address, expected) in [
        (
            vec![well.clone()],
            None,
            "http://127.0.0.1/?secret",
            "Ok(Answer { status: 200, bytes: 6, .. })",
        ),
        (
            vec![long],
            None,
            "http://127.0.0.1/?secret",
            "Err(TooLong { status: 200, .. })",
        ),
        (
            Vec::new(),
            None,
            "http://127.0.0.1/?secret",
            "Err(Unconnected)",
        ),
        (
            vec![Does::Answers(Vec::new())],
            None,
            "http://127.0.0.1/?secret",
            "Err(Unreachable)",
        ),
        (
            vec![Does::KeepsSilent],
            None,
            "http://127.0.0.1/?secret",
            "Err(Late)",
        ),
        (
            Vec::new(),
            None,
            "http://forge.example/?secret",
            "Err(Address)",
        ),
        (
            vec![well],
            Some(&shown),
            "https://forge.example/?secret",
            "Err(Unbelieved)",
        ),
    ] {
        let (_server, outward) = TestServer::start(does, shown).unwrap();

        let answer = outward.ask(question(address)).await;

        assert_eq!(format!("{answer:?}"), expected);
    }
}
