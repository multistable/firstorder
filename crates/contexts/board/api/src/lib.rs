// SPDX-License-Identifier: Apache-2.0
//! The board's endpoints over HTTP, as `wire::endpoints` names them: a card created, a command sent to a card, and a card read, by its id or its key.
//!
//! Each request is read in one order: its path, and one that no endpoint reads is refused before anything else; the token that it shows, before the board is touched; then what it asks, the command's name, its key, the revision of the card that a command's query expects, and its body, which is refused unread past its limit; then the policy in force, read from the store for that request alone, and who the caller is under it; and last the board's use case. Each answers the envelope that every command answers, a refusal with the HTTP status of its class and the fix of its code at that endpoint, never an answer in another's words. A request's work runs to its end in a task of its own, so that a caller that goes before its answer leaves nothing half done: the same request sent again under its key is answered as the first was kept.
//!
//! Nothing here writes a line to either stream: no header's value and no body is printed, at any level.

mod answer;
mod read;

use std::future::Future;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request};
use axum::http::{HeaderMap, Method, Uri};
use axum::response::Response;
use axum::routing::{get, post};
use board_application::{Store, access, bearer, caller, card_named, commit, judging, view};
use wire::board::{CardId, Command};
use wire::endpoints::{CARD, COMMAND, CREATE, commands};
use wire::{Code, Refusal};

pub use crate::answer::{Endpoint, fix};
use crate::answer::{Stop, answered, refused};
use crate::read::{bad_request, body, expected, key, token};

/// What every endpoint is handed: the board's store and access's store.
struct Stores<S, A> {
    /// The board's store.
    board: S,
    /// Access's store.
    access: A,
}

/// Returns the board's endpoints on `board`, the board's store, and `access`, access's store: those that `wire::endpoints` names, and an answer `bad_request` to any other path or method.
pub fn endpoints<S, A>(board: S, access: A) -> Router
where
    S: Store + Send + Sync + 'static,
    A: access::Store + Send + Sync + 'static,
{
    let stores = Arc::new(Stores { board, access });
    let (creating, sending, reading) = (Arc::clone(&stores), Arc::clone(&stores), stores);
    Router::new()
        .route(
            CREATE,
            post(move |request: Request| {
                let (head, body) = request.into_parts();
                whole(
                    "create".to_owned(),
                    Endpoint::Create,
                    created(creating, head.headers, body),
                )
            }),
        )
        .route(
            COMMAND,
            post(
                move |path: Result<Path<(String, String)>, PathRejection>, request: Request| {
                    let (head, body) = request.into_parts();
                    async move {
                        match path {
                            Ok(Path((card, name))) => {
                                whole(
                                    name.clone(),
                                    Endpoint::Command,
                                    sent(sending, card, name, head.uri, head.headers, body),
                                )
                                .await
                            }
                            Err(_) => unread(&head.method, &head.uri),
                        }
                    }
                },
            ),
        )
        .route(
            CARD,
            get(
                move |path: Result<Path<String>, PathRejection>,
                      method: Method,
                      uri: Uri,
                      headers: HeaderMap| async move {
                    match path {
                        Ok(Path(card)) => {
                            whole(
                                "card".to_owned(),
                                Endpoint::Read,
                                shown(reading, card, headers),
                            )
                            .await
                        }
                        Err(_) => unread(&method, &uri),
                    }
                },
            ),
        )
        .fallback(nowhere)
        .method_not_allowed_fallback(nowhere)
}

/// Runs `work` to its end in a task of its own, so that it ends though its caller goes, and returns its answer, as the command `command` answers it at `endpoint`.
async fn whole<F>(command: String, endpoint: Endpoint, work: F) -> Response
where
    F: Future<Output = Response> + Send + 'static,
{
    match tokio::spawn(work).await {
        Ok(response) => response,
        Err(error) => refused(
            &command,
            endpoint,
            Stop::from(Box::new(Refusal::new(
                Code::Bug,
                &format!("The request's work did not end: {error}."),
            ))),
        ),
    }
}

/// Creates the card that the body's arguments of `create` name.
async fn created<S: Store, A: access::Store>(
    stores: Arc<Stores<S, A>>,
    headers: HeaderMap,
    args: Body,
) -> Response {
    let work = async {
        let bearer = bearer(&stores.access, token(&headers)).await?;
        let key = key(&headers)?;
        let args = body(&headers, args).await?;
        let create =
            wire::endpoints::create(&args).map_err(|why| not_the_arguments("create", &why))?;
        let judging = judging(&stores.board, &stores.access).await?;
        let caller = caller(bearer, &judging);
        Ok::<_, Stop>(
            commit(
                &stores.board,
                &judging,
                create.id,
                &Command::Create(create),
                &caller,
                &key,
                None,
            )
            .await?,
        )
    };
    match work.await {
        Ok(committed) => answered("create", committed),
        Err(stop) => refused("create", Endpoint::Create, stop),
    }
}

/// Sends the command `name` to the card that `card` names, by its id or its key, with the body's arguments, expecting the revision of the card that `uri`'s query names, where it names one.
async fn sent<S: Store, A: access::Store>(
    stores: Arc<Stores<S, A>>,
    card: String,
    name: String,
    uri: Uri,
    headers: HeaderMap,
    args: Body,
) -> Response {
    let work = async {
        let bearer = bearer(&stores.access, token(&headers)).await?;
        if !commands().contains(&name.as_str()) {
            return Err(unknown(&name));
        }
        let key = key(&headers)?;
        let expect = expected(uri.query())?;
        let args = body(&headers, args).await?;
        let command =
            wire::endpoints::read(&name, &args).map_err(|why| not_the_arguments(&name, &why))?;
        let judging = judging(&stores.board, &stores.access).await?;
        let caller = caller(bearer, &judging);
        let id = match card.parse::<CardId>() {
            Ok(id) => id,
            Err(_) => card_named(&stores.board, &judging, &card).await?.id,
        };
        Ok::<_, Stop>(commit(&stores.board, &judging, id, &command, &caller, &key, expect).await?)
    };
    match work.await {
        Ok(committed) => answered(&name, committed),
        Err(stop) => refused(&name, Endpoint::Command, stop),
    }
}

/// Reads the card that `card` names, by its id or its key, as its view.
async fn shown<S: Store, A: access::Store>(
    stores: Arc<Stores<S, A>>,
    card: String,
    headers: HeaderMap,
) -> Response {
    let work = async {
        let bearer = bearer(&stores.access, token(&headers)).await?;
        let judging = judging(&stores.board, &stores.access).await?;
        let caller = caller(bearer, &judging);
        let read = card_named(&stores.board, &judging, &card).await?;
        Ok::<_, Stop>(view(read, &judging, &caller)?)
    };
    match work.await {
        Ok(view) => answered("card", view),
        Err(stop) => refused("card", Endpoint::Read, stop),
    }
}

/// Answers a path that an endpoint holds, whose `{card}` or command is no text once its percent-encoding is read: `bad_request`, before anything else is read.
fn unread(method: &Method, uri: &Uri) -> Response {
    let asked = format!("{method} {}", uri.path());
    refused(
        &asked,
        Endpoint::Read,
        bad_request(
            &format!(
                "No endpoint reads `{asked}`: a `{{card}}` or a command of its path is no text of UTF-8 once its percent-encoding is read."
            ),
            &format!(
                "Name the card by its id or its key, and the command by its name, as `POST {COMMAND}` and `GET {CARD}` take them."
            ),
        ),
    )
}

/// Answers a path or a method that no endpoint holds: `bad_request`, with the endpoints.
async fn nowhere(method: Method, uri: Uri) -> Response {
    let asked = format!("{method} {}", uri.path());
    refused(
        &asked,
        Endpoint::Read,
        bad_request(
            &format!("No endpoint answers `{asked}`."),
            &format!(
                "Send one of the endpoints: `POST {CREATE}`, `POST {COMMAND}` and `GET {CARD}`."
            ),
        ),
    )
}

/// The refusal of a command that this program does not know, with the commands that it knows.
fn unknown(name: &str) -> Stop {
    bad_request(
        &format!("This program knows no command `{name}` that `POST {COMMAND}` sends."),
        &format!(
            "Send one of the commands `{}` to `POST {COMMAND}`, or `create` to `POST {CREATE}`.",
            commands().join("`, `")
        ),
    )
}

/// The refusal of a body that is not the arguments of the command `name`, for the reason `why`.
fn not_the_arguments(name: &str, why: &str) -> Stop {
    bad_request(
        &format!("The body is not the arguments of `{name}`: {why}."),
        &format!(
            "Send the arguments of `{name}` as JSON, as the contract `contracts/commands.json` states them."
        ),
    )
}
