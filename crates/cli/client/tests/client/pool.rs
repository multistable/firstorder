// SPDX-License-Identifier: Apache-2.0
//! The four calls of a pool, as its runner makes them, and the server that a runner gives, which it has as a value.

use firstorder_client::testing::{Answering, response};
use firstorder_client::{Client, Server, Source};
use serde::Serialize;
use serde_json::json;
use wire::flow::{
    Acknowledged, ClaimAnswer, ClaimCall, RegisterCall, RetireCall, ReturnAnswer, ReturnCall,
};
use wire::object::Id;
use wire::{Code, Envelope, Sample as _};

/// Returns the server that answers one call with `result`.
fn answering(result: impl Serialize) -> Answering {
    let envelope = Envelope::answered("pool", result, Vec::new());
    Answering::new(vec![Ok(response(serde_json::to_vec(&envelope).unwrap()))])
}

/// Each call of a pool is carried once, to the pool that it names, with what its runner says, and its answer is read as that call's.
///
/// Scenario: the client makes the four calls of the pool `main`, each as the published language's sample says it, of a server that answers each sample of that call's answer.
///
/// Expected behavior:
/// - each answer is read as it was written;
/// - the server was given each call once, with the pool and what the call says.
#[test]
fn each_call_of_a_pool_is_carried_once_and_its_answer_read() {
    let pool: Id = "main".to_owned().try_into().unwrap();
    let register = RegisterCall::samples().remove(0);
    let claim = ClaimCall::samples().remove(0);
    let hand_back = ReturnCall::samples().remove(0);
    let retire = RetireCall::samples().remove(0);

    let server = answering(Acknowledged::default());
    let taken = Client::new(&server).register(&pool, &register).unwrap();
    assert_eq!(taken.value, Acknowledged::default());
    assert_eq!(
        server.calls(),
        [json!({"pool": "main", "register": register})]
    );

    for answer in ClaimAnswer::samples() {
        let server = answering(&answer);
        let handed = Client::new(&server).claim(&pool, &claim).unwrap();
        assert_eq!(handed.value, answer);
        assert_eq!(server.calls(), [json!({"pool": "main", "claim": claim})]);
    }

    for answer in ReturnAnswer::samples() {
        let server = answering(answer);
        let taken = Client::new(&server).hand_back(&pool, &hand_back).unwrap();
        assert_eq!(taken.value, answer);
        assert_eq!(
            server.calls(),
            [json!({"pool": "main", "return": hand_back})]
        );
    }

    let server = answering(Acknowledged::default());
    let taken = Client::new(&server).retire(&pool, &retire).unwrap();
    assert_eq!(taken.value, Acknowledged::default());
    assert_eq!(server.calls(), [json!({"pool": "main", "retire": retire})]);
}

/// A `Debug` of an answer writes its result as the result's own type does, and never as the server wrote it, so that what the type keeps out, as an attempt's token, is written nowhere.
///
/// Scenario: the client claims for the pool `main`, of a server that answers the published language's sample of a claim that hands two attempts, each with the token `an-attempt-token`; the answer is written by `Debug`, plain and pretty.
///
/// Expected behavior:
/// - each is the result's own `Debug`, in the answer's, and says that something is left out;
/// - neither holds the token, which the answer holds as the server wrote it.
#[test]
fn no_debug_of_an_answer_writes_what_the_server_wrote() {
    let pool: Id = "main".to_owned().try_into().unwrap();
    let answer = ClaimAnswer::samples().remove(0);
    let server = answering(&answer);

    let handed = Client::new(&server)
        .claim(&pool, &ClaimCall::samples().remove(0))
        .unwrap();

    let (plain, pretty) = (format!("{handed:?}"), format!("{handed:#?}"));
    assert_eq!(plain, format!("Read {{ value: {answer:?}, .. }}"));
    for text in [&plain, &pretty] {
        assert!(!text.contains("an-attempt-token"), "{text}");
    }
    assert!(handed.written.to_string().contains("an-attempt-token"));
}

/// A server whose address and token are given as values is judged as one that is found, and a refusal of either names the place that its caller had that one from, and no command.
///
/// Scenario: a caller that had the address from `the pool's variable` and the token from `the pool's file` gives an address and a pool's token of `acme`; then an address with no port, with that token; then the address with a text that names no organisation, `d3bug`.
///
/// Expected behavior:
/// - the first is the server at that address, of the organisation `acme`, given from the first place;
/// - the two others are `usage`, for the address and for the token, each naming the place of its own in its sentence and in its fix, whole;
/// - nothing written of any of the three holds the token's text.
#[test]
fn a_server_that_is_given_is_judged_and_named_by_its_place() {
    let given = |url, token: &str| {
        Server::given(
            (url, "the pool's variable"),
            (token.to_owned(), "the pool's file"),
        )
    };

    let server = given("http://127.0.0.1:7171/", "fo_pool_acme_d3bug").unwrap();
    let refused = [
        given("http://127.0.0.1", "fo_pool_acme_d3bug"),
        given("http://127.0.0.1:7171", "d3bug"),
    ]
    .map(Result::unwrap_err);

    assert_eq!(
        (server.url(), server.token(), server.source()),
        (
            "http://127.0.0.1:7171",
            "fo_pool_acme_d3bug",
            &Source::Given("the pool's variable".to_owned())
        )
    );
    assert_eq!(server.organisation().as_str(), "acme");
    let expected = [
        (
            "The address that the pool's variable holds is neither `https://<host>`, with a port or without, nor `http://<loopback address>:<port>`.",
            "Give the pool's variable the server's address, as `https://<host>`, or, where it runs on this machine, as `http://127.0.0.1:7171`: ask whoever runs the server for it.",
        ),
        (
            "The token that the pool's file holds is no token of ours: its text names no organisation.",
            "Give the pool's file a token of the server's, whole and on one line.",
        ),
    ];
    for (stop, (sentence, fix)) in refused.iter().zip(expected) {
        assert_eq!(stop.refusal.code(), Code::Usage);
        assert_eq!(stop.refusal.to_string(), sentence);
        assert_eq!(stop.fix.as_deref(), Some(fix));
    }
    let written = format!("{server:?} {refused:?}");
    assert!(!written.contains("d3bug"), "{written}");
}
