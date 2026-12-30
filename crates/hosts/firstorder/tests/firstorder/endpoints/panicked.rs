// SPDX-License-Identifier: Apache-2.0
//! What each endpoint of the table answers a request whose work panics, asked over HTTP of the router of the board's endpoints and of flow's, served in the test's own process over stores whose making panics. The built program is not run, since no request is known to make it panic, and no database is asked.

use std::net::SocketAddr;

use access_application::TokenType;
use access_infrastructure::PostgresStore as AccessStore;
use axum::Router;
use board_api::Stores;
use board_infrastructure::PostgresStore as BoardStore;
use flow_application::{Means, PoolParts, Waited};
use flow_infrastructure::PostgresPools;
use tokio::net::TcpListener;
use wire::access::{KeyId, OrganisationId, Signature, Signatures, Unsigned};
use wire::endpoints::{Asks, declared};

use crate::calls::table::{Asked, asked};
use crate::calls::{made_up, made_up_of, parsed};
use crate::serve::{LOCAL, LOOPBACK};

/// The marked words of the panic.
const WORDS: &str = "Tapirwords";

/// What a pool's calls take of a program, and its keys, of which there is none, since no call is ever made.
enum Unmade {}

impl Means for Unmade {
    async fn second(&self) -> Waited {
        match *self {}
    }

    fn drawn(&self) -> Option<[u8; 32]> {
        match *self {}
    }
}

impl Signatures for Unmade {
    fn signing_key(&self) -> &KeyId {
        match *self {}
    }

    async fn sign(&self, _: &[u8]) -> Result<Signature, Unsigned> {
        match *self {}
    }

    fn holds(&self, _: &KeyId, _: &[u8], _: &Signature) -> bool {
        match *self {}
    }
}

/// Returns the board's endpoints and flow's over stores that each request asks of `made`, which never gives any.
pub(super) fn endpoints_over(made: impl Fn() -> ! + Clone + Send + Sync + 'static) -> Router {
    let unmade = made.clone();
    let stores = move |_: &OrganisationId| -> Stores<BoardStore, AccessStore> { unmade() };
    let parts = move |_: &OrganisationId| -> PoolParts<
        AccessStore,
        BoardStore,
        PostgresPools,
        Unmade,
        Unmade,
    > { made() };
    board_api::endpoints(stores)
        .merge(flow_api::making(parts.clone()))
        .merge(flow_api::endpoints(parts))
}

/// Sends `request` at `listen`, by a token of `local` of the type that its endpoint takes, which none keeps, and returns the whole of what it answers, its head too.
fn answered(listen: SocketAddr, request: &Asked) -> String {
    let token = match request.asks {
        Asks::Permission(_) | Asks::Connector => made_up(LOCAL),
        Asks::Pool => made_up_of(TokenType::Pool, LOCAL),
    };
    request.answered(listen, &token)
}

/// A request whose work panics is answered as the program's own failure, at each endpoint, and nothing of the panic's words, which may hold a value from outside, reaches its caller.
///
/// Scenario: the board's endpoints and flow's are served over stores whose making panics with marked words; for each row of the table of the endpoints, one request that the endpoint reads is made from the row, and is sent by a token of the type that the endpoint takes and of the organisation that its address names, so that the work of each comes to ask for its stores.
///
/// Expected behavior:
/// - a request is made for every row of the table, and there is one row at least;
/// - each is answered 500 `bug`, for the reason `panicked`, by a sentence that says that the request's work panicked, and nothing more;
/// - the marked words are in no byte of any answer, its head or its body.
#[tokio::test]
async fn a_request_whose_work_panics_is_answered_a_bug_with_none_of_its_words() {
    let socket = TcpListener::bind(LOOPBACK).await.unwrap();
    let listen = socket.local_addr().unwrap();
    let requests: Vec<Asked> = declared().map(|row| asked(row).unwrap()).collect();
    assert_ne!(requests, []);

    let asking = tokio::task::spawn_blocking(move || {
        let each = requests.iter();
        each.map(|request| (request.name.clone(), answered(listen, request)))
            .collect::<Vec<_>>()
    });
    let endpoints = endpoints_over(|| -> ! { panic!("{WORDS}") });
    let answers = tokio::select! {
        answers = asking => answers.unwrap(),
        ended = axum::serve(socket, endpoints) => panic!("the server ended: {ended:?}"),
    };

    for (name, answer) in answers {
        assert!(!answer.contains(WORDS), "{name}: {answer}");
        let (status, body) = parsed(&answer);
        assert_eq!(status, 500, "{name}: {body}");
        assert_eq!(body["error"]["code"], "bug", "{name}: {body}");
        assert_eq!(body["error"]["reason"], "panicked", "{name}: {body}");
        assert_eq!(
            body["error"]["message"], "The request's work did not end: it panicked.",
            "{name}: {body}"
        );
    }
}
