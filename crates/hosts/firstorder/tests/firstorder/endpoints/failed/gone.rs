// SPDX-License-Identifier: Apache-2.0
//! What is logged of a request of the board's that fails once its caller is gone: its work runs to its end, and whoever runs the program is told that it failed, though nobody is answered. The endpoints are served in the test's own process, so that the caller is gone before the server reads a byte. Flow's endpoints are not asked: the work of theirs ends with its caller, and leaves nothing to tell.

use std::future::ready;
use std::io::Write as _;
use std::net::TcpStream;

use access_infrastructure::PostgresStore as AccessStore;
use axum::Router;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware::{Next, from_fn};
use board_api::Stores;
use board_infrastructure::PostgresStore as BoardStore;
use serde_json::Value;
use tokio::net::TcpListener;
use tokio::task::yield_now;
use tokio::time::timeout;
use wire::access::OrganisationId;

use super::line;
use crate::calls::{CARD, by, cards_of, made_up, pairs, request};
use crate::endpoints::panicked::endpoints_over;
use crate::logged::{captured, logged};
use crate::running::WAIT;
use crate::serve::{LOCAL, LOOPBACK, fresh, local};

/// The endpoint that is asked, as a log line names it.
const CARD_READ: &str = "GET /v1/orgs/{org}/cards/{card}";

/// Asks `endpoints` for the card 1 of `local`, by a token of that organisation, on a connection that is shut before the server takes it, and returns each log line, once there is one, within [`WAIT`].
async fn logged_of_one_gone(endpoints: Router) -> Vec<Value> {
    let socket = TcpListener::bind(LOOPBACK).await.unwrap();
    let mut gone = TcpStream::connect(socket.local_addr().unwrap()).unwrap();
    let signed = by(&made_up(LOCAL), None);
    let card = format!("{}/{CARD}", cards_of(LOCAL));
    let asked = request("GET", &card, &pairs(&signed), "");
    gone.write_all(asked.as_bytes()).unwrap();
    drop(gone);

    let captured = captured();
    let told = async {
        while captured.lines().is_empty() {
            yield_now().await;
        }
    };
    tokio::select! {
        _ = timeout(WAIT, told) => {}
        ended = axum::serve(socket, endpoints) => panic!("the server ended: {ended:?}"),
    }
    captured.lines().iter().map(|line| logged(line)).collect()
}

/// A request that its store fails once its caller is gone is one log line, as one whose caller waits is.
///
/// Scenario: the board's endpoints are served over the stores of an empty test database, which has no table, so that Postgres refuses to look any token up; a card is asked for on a connection that is shut before the server takes it.
///
/// Expected behavior:
/// - there is one line, at `error`, with the organisation, the endpoint and the failure's code, `access_corrupt`, since access's table is the first that is asked for.
#[tokio::test]
async fn a_request_that_the_store_fails_once_its_caller_is_gone_is_one_log_line() {
    let test = fresh().await;
    let bound = local(&test);
    let stores = move |_: &OrganisationId| Stores {
        board: BoardStore::new(bound.clone()),
        access: AccessStore::new(bound.clone()),
    };
    let endpoints = board_api::endpoints(stores, None);

    let lines = logged_of_one_gone(endpoints).await;
    test.remove().await.unwrap();

    assert_eq!(lines, [line(CARD_READ, "access_corrupt")]);
}

/// Lets a request go once its work is begun, and before that work runs, as the server lets one go whose caller it finds gone. The server finds that only while the work waits for something, and work that panics at once waits for nothing.
async fn let_go(asked: Request, next: Next) -> StatusCode {
    tokio::select! {
        biased;
        answer = next.run(asked) => answer.status(),
        () = ready(()) => StatusCode::NO_CONTENT,
    }
}

/// A request whose work panics once its caller is gone is one log line, as one whose caller waits is.
///
/// Scenario: the endpoints are served over stores whose making panics; a card is asked for on a connection that is shut before the server takes it, and the request is let go once its work is begun, so that nobody waits for its answer as the work panics.
///
/// Expected behavior:
/// - there is one line, at `error`, with the organisation, the endpoint and the code `panicked`.
#[tokio::test]
async fn a_request_that_panics_once_its_caller_is_gone_is_one_log_line() {
    let endpoints = endpoints_over(|| -> ! { panic!("A store was asked for, which none makes.") });

    let lines = logged_of_one_gone(endpoints.layer(from_fn(let_go))).await;

    assert_eq!(lines, [line(CARD_READ, "panicked")]);
}
