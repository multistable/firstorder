// SPDX-License-Identifier: Apache-2.0
//! What each endpoint of the table answers a request whose work panics, by which word it names itself there, and what is logged of it, asked over HTTP of the router of access's endpoint, of the board's, of flow's and of landing's, served in the test's own process over stores whose making panics. The built program is not run, since no request is known to make it panic, and no database is asked.

use std::collections::BTreeMap;
use std::future::{Future, ready};
use std::net::SocketAddr;

use access_api::CallersOwn;
use access_application::TokenType;
use access_infrastructure::{ClusterIssuers, PostgresStore as AccessStore};
use axum::Router;
use axum::http::HeaderMap;
use board_api::Stores;
use board_application::PolicyNames;
use board_infrastructure::PostgresStore as BoardStore;
use flow_application::{CardParts, Means, PoolParts, TurnParts, Waited};
use flow_infrastructure::{PostgresAttempts, PostgresPools};
use landing_application::{App, Failure, Received, Receiving};
use serde_json::Value;
use tokio::net::TcpListener;
use wire::access::{KeyId, KnownKeys, OrganisationId, Signature, Signatures, Unsigned};
use wire::endpoints::{Asks, declared};

use super::failed::line;
use crate::calls::attempts::{FAR, signed};
use crate::calls::table::{Asked, asked};
use crate::calls::{CARD, made_up, made_up_of, parsed};
use crate::logged::{captured, logged};
use crate::serve::{LOCAL, LOOPBACK};

/// The marked words of the panic.
const WORDS: &str = "Tapirwords";

/// The word by which each endpoint of the table names itself in its answers, beside the endpoint's name. It is written by hand, from no row and no answer, so that an endpoint that is added fails the walk until its word stands here.
const NAMED: [(&str, &str); 88] = [
    ("caller.read", "caller"),
    ("cards.list", "cards"),
    ("cards.create", "create"),
    ("cards.edit", "edit"),
    ("cards.move", "move"),
    ("cards.accept", "accept"),
    ("cards.decline", "decline"),
    ("cards.close", "close"),
    ("cards.reopen", "reopen"),
    ("cards.split", "split"),
    ("cards.take", "take"),
    ("cards.hand-back", "hand-back"),
    ("cards.assign", "assign"),
    ("cards.set-owner", "set-owner"),
    ("cards.comment", "comment"),
    ("cards.edit-comment", "edit-comment"),
    ("cards.withdraw-comment", "withdraw-comment"),
    ("cards.pass", "pass"),
    ("cards.note", "note"),
    ("cards.tag", "tag"),
    ("cards.untag", "untag"),
    ("cards.pause", "pause"),
    ("cards.resume", "resume"),
    ("cards.link", "link"),
    ("cards.unlink", "unlink"),
    ("cards.attach", "attach"),
    ("cards.ask", "ask"),
    ("cards.answer", "answer"),
    ("cards.withdraw-ask", "withdraw-ask"),
    ("cards.confirm-shown", "confirm-shown"),
    ("cards.check", "check"),
    ("cards.waive", "waive"),
    ("cards.proof", "proof"),
    ("cards.consult", "consult"),
    ("cards.read", "card"),
    ("cards.why", "why"),
    ("state.read", "state"),
    ("asks.list", "asks"),
    ("feed.read", "feed"),
    ("settings.read", "settings"),
    ("boards.list", "boards"),
    ("boards.read", "board"),
    ("tags.list", "tags"),
    ("tags.read", "tag"),
    ("repositories.list", "repositories"),
    ("repositories.read", "repository"),
    ("policy.read", "policy"),
    ("pools.make", "make"),
    ("pools.runner-register", "register"),
    ("pools.runner-claim", "claim"),
    ("pools.runner-return", "return"),
    ("pools.runner-retire", "retire"),
    ("turns.card", "card"),
    ("turns.report", "report"),
    ("turns.end", "end"),
    ("deliveries.receive", "receive"),
    ("turns.create", "create"),
    ("turns.edit", "edit"),
    ("turns.move", "move"),
    ("turns.accept", "accept"),
    ("turns.decline", "decline"),
    ("turns.close", "close"),
    ("turns.reopen", "reopen"),
    ("turns.split", "split"),
    ("turns.take", "take"),
    ("turns.hand-back", "hand-back"),
    ("turns.assign", "assign"),
    ("turns.set-owner", "set-owner"),
    ("turns.comment", "comment"),
    ("turns.edit-comment", "edit-comment"),
    ("turns.withdraw-comment", "withdraw-comment"),
    ("turns.pass", "pass"),
    ("turns.note", "note"),
    ("turns.tag", "tag"),
    ("turns.untag", "untag"),
    ("turns.pause", "pause"),
    ("turns.resume", "resume"),
    ("turns.link", "link"),
    ("turns.unlink", "unlink"),
    ("turns.attach", "attach"),
    ("turns.ask", "ask"),
    ("turns.answer", "answer"),
    ("turns.withdraw-ask", "withdraw-ask"),
    ("turns.confirm-shown", "confirm-shown"),
    ("turns.check", "check"),
    ("turns.waive", "waive"),
    ("turns.proof", "proof"),
    ("turns.consult", "consult"),
];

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
}

impl KnownKeys for Unmade {
    fn holds(&self, _: &KeyId, _: &[u8], _: &Signature) -> bool {
        match *self {}
    }
}

/// Keys that know every signature and make none, so that a request by an attempt's token comes to ask for its stores, which it does before it asks for a signature.
#[derive(Clone)]
struct Credulous;

impl Signatures for Credulous {
    fn signing_key(&self) -> &KeyId {
        panic!("a turn host's request asks for no signature")
    }

    fn sign(&self, _: &[u8]) -> impl Future<Output = Result<Signature, Unsigned>> + Send {
        ready(Err(Unsigned))
    }
}

impl KnownKeys for Credulous {
    fn holds(&self, _: &KeyId, _: &[u8], _: &Signature) -> bool {
        true
    }
}

/// The taking in of the deliveries of the app at GitHub, which each one asks of its function, that never gives any.
struct Unreceived<M>(M);

impl<M: Fn() -> ! + Send + Sync> Receiving for Unreceived<M> {
    fn app(&self) -> App {
        App::GitHub
    }

    async fn receive(&self, _: &HeaderMap, _: &[u8]) -> Result<Received, Failure> {
        ready(()).await;
        (self.0)()
    }
}

/// Returns access's endpoint, the board's, flow's and landing's over stores that each request asks of `made`, which never gives any.
pub(super) fn endpoints_over(made: impl Fn() -> ! + Clone + Send + Sync + 'static) -> Router {
    let (unmade, unreceived) = (made.clone(), Unreceived(made.clone()));
    let own =
        move |_: &OrganisationId| -> CallersOwn<AccessStore, PolicyNames<BoardStore>> { unmade() };
    let unmade = made.clone();
    let stores = move |_: &OrganisationId| -> Stores<BoardStore, AccessStore> { unmade() };
    let unmade = made.clone();
    let cards = move |_: &OrganisationId| -> CardParts<AccessStore, BoardStore, PostgresAttempts> {
        unmade()
    };
    let unmade = made.clone();
    let hosts = move |_: &OrganisationId| -> TurnParts<
        AccessStore,
        BoardStore,
        PostgresPools,
        PostgresAttempts,
        Credulous,
    > { unmade() };
    let parts = move |_: &OrganisationId| -> PoolParts<
        AccessStore,
        BoardStore,
        PostgresPools,
        Unmade,
        Unmade,
        ClusterIssuers,
    > { made() };
    access_api::caller(own, None)
        .merge(board_api::endpoints(stores, None))
        .merge(flow_api::making(parts.clone(), None))
        .merge(flow_api::endpoints(parts, None))
        .merge(flow_api::turn_endpoints(Credulous, hosts, None))
        .merge(flow_api::card_endpoints(cards.clone(), None))
        .merge(flow_api::state_endpoint(cards, None))
        .merge(landing_api::endpoint(Some(unreceived)))
}

/// Sends `request` at `listen`, by a token of `local` of the type that its endpoint takes, which none keeps, or by a laptop's to the one that takes none, and returns the whole of what it answers, its head too.
fn answered(listen: SocketAddr, request: &Asked) -> String {
    let token = match request.asks {
        Asks::Permissions { first: _, also: _ }
        | Asks::Connector
        | Asks::Themselves
        | Asks::Signature => made_up(LOCAL),
        Asks::Pool => made_up_of(TokenType::Pool, LOCAL),
        Asks::Attempt => signed(LOCAL, CARD, FAR),
    };
    request.answered(listen, &token)
}

/// A request whose work panics is answered as the program's own failure, at each endpoint, and nothing of the panic's words, which may hold a value from outside, reaches its caller; and the answer and the log line each name the endpoint that was asked, and no other.
///
/// Scenario: access's endpoint, the board's, flow's and landing's are served over stores whose making panics with marked words; for each row of the table of the endpoints, one request that the endpoint reads is made from the row, and is sent by a token of the type that the endpoint takes and of the organisation that its address names, so that the work of each comes to ask for its stores.
///
/// Expected behavior:
/// - a request is made for every row of the table, and there is one row at least;
/// - each is answered 500 `bug`, for the reason `panicked`, by a sentence that says that the request's work panicked, and nothing more;
/// - the marked words are in no byte of any answer, its head or its body;
/// - each answer names its endpoint by the word that [`NAMED`] gives it, which holds a word for every row and for nothing else;
/// - there is one log line for each row, in the table's order, and none besides: at `error`, with the organisation `local`, where the row's path names one, the row's own address and the code `panicked`; but that of the delivery holds no organisation, since whose it is was not found.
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
    let captured = captured();
    let answers = tokio::select! {
        answers = asking => answers.unwrap(),
        ended = axum::serve(socket, endpoints) => panic!("the server ended: {ended:?}"),
    };

    let mut words = BTreeMap::new();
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
        words.insert(name, body["command"].as_str().unwrap().to_owned());
    }
    let named = NAMED.map(|(name, word)| (name.to_owned(), word.to_owned()));
    assert_eq!(words, BTreeMap::from(named));
    let lines = captured.lines();
    let lines: Vec<Value> = lines.iter().map(|line| logged(line)).collect();
    let each = declared().map(|row| {
        let mut line = line(&row.address.to_string(), "panicked");
        if !row.names_its_organisation() {
            line.as_object_mut().unwrap().remove("org");
        }
        line
    });
    assert_eq!(lines, each.collect::<Vec<_>>());
}
