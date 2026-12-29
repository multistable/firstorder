// SPDX-License-Identifier: Apache-2.0
//! The board's endpoints over HTTP, mounted where `wire::endpoints` declares them: a card created, a command sent to a card, a card read, by its id or its key, and an organisation's settings read.
//!
//! Each endpoint is one organisation's, the one that its path names as `{org}`, and answers on stores made for that organisation and for that request alone, so that nothing of one organisation is kept for the next request.
//!
//! Each request is read in one order: its path, and one that no endpoint reads is refused before anything else; the token that it shows, held first to the organisation that its path names, before any store is made or asked, and then read, before the board is touched; then what it asks, the command's name, its key, the revision of the card that a command's query expects, and its body, which is refused unread past its limit; then the policy in force, read from the store for that request alone, and who the caller is under it; and last the board's use case. Each answers the envelope that every command answers, a refusal with the HTTP status of its class and the fix of its code at that endpoint, never an answer in another's words. A request's work runs to its end in a task of its own, so that a caller that goes before its answer leaves nothing half done: the same request sent again under its key is answered as the first was kept.
//!
//! Nothing here writes a line to either stream: no header's value and no body is printed, at any level.

mod answer;
mod objects;
mod read;

use std::future::Future;

use axum::Router;
use axum::body::Body;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request};
use axum::http::{HeaderMap, Method, Uri};
use axum::response::Response;
use axum::routing::{MethodFilter, on};
use board_application::{
    Sender, Sent, Store, access, bearer, caller, card_addressed, card_named, commit, judging,
    token_at, view,
};
use wire::access::OrganisationId;
use wire::board::{CardId, Command};
use wire::endpoints::{CARD_AT, COMMAND_AT, CREATE_AT, SETTINGS_AT, commands};
use wire::{Code, Refusal};

pub use crate::answer::fix;
use crate::answer::{Stop, answered, refused};
use crate::read::{bad_request, body, expected, key, token};

/// The stores of one organisation, which one request asks: the board's store and access's store, both bound to it, and of one sort of unit, so that access's reads the grants in the unit of a command.
pub struct Stores<S, A> {
    /// The board's store.
    pub board: S,
    /// Access's store.
    pub access: A,
}

/// Returns the board's endpoints, those that `wire::endpoints` names, and an answer `bad_request` to any other path or method. `stores` makes an organisation's stores: each request calls it once at most, for the organisation that its path and its token both name, and drops what it made as it ends, so making them must ask the database nothing.
pub fn endpoints<S, A, M>(stores: M) -> Router
where
    S: Store + Send + Sync + 'static,
    A: access::Store<Unit = S::Unit> + Send + Sync + 'static,
    M: Fn(&OrganisationId) -> Stores<S, A> + Clone + Send + Sync + 'static,
{
    let (creating, sending, reading) = (stores.clone(), stores.clone(), stores.clone());
    Router::new()
        .route(
            CREATE_AT.path,
            on(
                filter(CREATE_AT.method),
                move |path: Result<Path<String>, PathRejection>, request: Request| {
                    let (head, body) = request.into_parts();
                    async move {
                        match path {
                            Ok(Path(org)) => {
                                whole(
                                    "create".to_owned(),
                                    CREATE_AT.method,
                                    created(creating, org, head.headers, body),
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
            COMMAND_AT.path,
            on(
                filter(COMMAND_AT.method),
                move |path: Result<Path<(String, String, String)>, PathRejection>,
                      request: Request| {
                    let (head, body) = request.into_parts();
                    async move {
                        match path {
                            Ok(Path((org, card, name))) => {
                                whole(
                                    name.clone(),
                                    COMMAND_AT.method,
                                    sent(sending, org, (card, name), head.uri, head.headers, body),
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
            CARD_AT.path,
            on(
                filter(CARD_AT.method),
                move |path: Result<Path<(String, String)>, PathRejection>,
                      method: Method,
                      uri: Uri,
                      headers: HeaderMap| async move {
                    match path {
                        Ok(Path((org, card))) => {
                            whole(
                                "card".to_owned(),
                                CARD_AT.method,
                                shown(reading, org, card, headers),
                            )
                            .await
                        }
                        Err(_) => unread(&method, &uri),
                    }
                },
            ),
        )
        .merge(objects::endpoints(stores))
        .fallback(nowhere)
        .method_not_allowed_fallback(nowhere)
}

/// Returns what the router matches a request's method by, for a `method` that the table of the endpoints declares.
fn filter(method: wire::endpoints::Method) -> MethodFilter {
    match method {
        wire::endpoints::Method::Get => MethodFilter::GET,
        wire::endpoints::Method::Post => MethodFilter::POST,
    }
}

/// Returns the bearer of the token that `headers` show, and the stores of its organisation, which `stores` makes. The token is held to `org`, the text of the path's `{org}`, before any store is made, and is the one thing that the stores are asked here.
///
/// # Errors
///
/// `not_signed_in` where `headers` show no token of ours, one that is not kept, or one of an organisation that was removed, live or ended; `no_organisation` where it is a token of ours and `org` is not its organisation's id; `token_ended` where any other has ended; `busy` or `bug` where access's store failed.
async fn entered<S: Store, A: access::Store>(
    stores: impl Fn(&OrganisationId) -> Stores<S, A>,
    org: &str,
    headers: &HeaderMap,
) -> Result<(access::Bearer, Stores<S, A>), Stop> {
    let token = token_at(org, token(headers))?;
    let stores = stores(token.organisation());
    let bearer = bearer(&stores.access, &token).await?;
    Ok((bearer, stores))
}

/// Returns the organisation that `org`, a path's `{org}`, names, which the caller's token was held to by [`entered`].
///
/// # Errors
///
/// The refusal of a text that is no organisation's id, which no token is held to.
fn its(org: &str) -> Result<OrganisationId, Box<Refusal>> {
    org.parse().map_err(Box::new)
}

/// Runs `work` to its end in a task of its own, so that it ends though its caller goes, and returns its answer, as the command `command` answers it at an endpoint of `method`. Work that did not end is a `bug`, whose sentence says whether it panicked or was cancelled and never writes `error`, whose own text holds the panic's message, which may hold a value from outside.
async fn whole<F>(command: String, method: wire::endpoints::Method, work: F) -> Response
where
    F: Future<Output = Response> + Send + 'static,
{
    match tokio::spawn(work).await {
        Ok(response) => response,
        Err(error) => {
            let why = if error.is_panic() {
                "The request's work did not end: it panicked."
            } else {
                "The request's work did not end: it was cancelled."
            };
            refused(
                &command,
                method,
                Stop::from(Box::new(Refusal::new(Code::Bug, why))),
            )
        }
    }
}

/// Creates, in the organisation that `org` names, the card that the body's arguments of `create` name.
async fn created<S: Store, A: access::Store<Unit = S::Unit>>(
    stores: impl Fn(&OrganisationId) -> Stores<S, A>,
    org: String,
    headers: HeaderMap,
    args: Body,
) -> Response {
    let work = async {
        let (bearer, stores) = entered(stores, &org, &headers).await?;
        let key = key(&headers)?;
        let args = body(&headers, args).await?;
        let create =
            wire::endpoints::create(&args).map_err(|why| not_the_arguments("create", &why))?;
        let judging = judging(&stores.board, &stores.access).await?;
        let sender = Sender {
            organisation: &its(&org)?,
            caller: &caller(bearer, &judging),
        };
        let sent = Sent {
            card: create.id,
            command: &Command::Create(create),
            key: &key,
            expect: None,
        };
        Ok::<_, Stop>(commit(&stores.board, &stores.access, &judging, &sender, &sent).await?)
    };
    match work.await {
        Ok(committed) => answered("create", committed),
        Err(stop) => refused("create", CREATE_AT.method, stop),
    }
}

/// Sends the command `name` to the card of the organisation that `org` names that `card` names, by its id or its key, with the body's arguments, expecting the revision of the card that `uri`'s query names, where it names one.
async fn sent<S: Store, A: access::Store<Unit = S::Unit>>(
    stores: impl Fn(&OrganisationId) -> Stores<S, A>,
    org: String,
    (card, name): (String, String),
    uri: Uri,
    headers: HeaderMap,
    args: Body,
) -> Response {
    let work = async {
        let (bearer, stores) = entered(stores, &org, &headers).await?;
        if !commands().contains(&name.as_str()) {
            return Err(unknown(&name));
        }
        let key = key(&headers)?;
        let expect = expected(uri.query())?;
        let args = body(&headers, args).await?;
        let command =
            wire::endpoints::read(&name, &args).map_err(|why| not_the_arguments(&name, &why))?;
        let judging = judging(&stores.board, &stores.access).await?;
        let sender = Sender {
            organisation: &its(&org)?,
            caller: &caller(bearer, &judging),
        };
        let by_id = card.parse::<CardId>().ok();
        let sent = Sent {
            card: match by_id {
                Some(id) => id,
                None => {
                    card_addressed(&stores.board, &stores.access, &judging, &sender, &card).await?
                }
            },
            command: &command,
            key: &key,
            expect,
        };
        let committed = commit(&stores.board, &stores.access, &judging, &sender, &sent).await;
        Ok::<_, Stop>(committed.map_err(|refusal| {
            // A card found by its key and hidden from the caller answers as a key that no card has.
            if by_id.is_none() && refusal.code() == Code::NoCard {
                let sentence = format!("No card is named `{card}`.");
                Box::new(Refusal::new(Code::NoCard, &sentence))
            } else {
                refusal
            }
        })?)
    };
    match work.await {
        Ok(committed) => answered(&name, committed),
        Err(stop) => refused(&name, COMMAND_AT.method, stop),
    }
}

/// Reads the card of the organisation that `org` names that `card` names, by its id or its key, as its view.
async fn shown<S: Store, A: access::Store>(
    stores: impl Fn(&OrganisationId) -> Stores<S, A>,
    org: String,
    card: String,
    headers: HeaderMap,
) -> Response {
    let work = async {
        let (bearer, stores) = entered(stores, &org, &headers).await?;
        let judging = judging(&stores.board, &stores.access).await?;
        let caller = caller(bearer, &judging);
        let read = card_named(&stores.board, &judging, &card).await?;
        Ok::<_, Stop>(view(read, &judging, &caller)?)
    };
    match work.await {
        Ok(view) => answered("card", view),
        Err(stop) => refused("card", CARD_AT.method, stop),
    }
}

/// Answers a path that an endpoint holds, whose `{org}`, `{card}` or command is no text once its percent-encoding is read: `bad_request`, before anything else is read.
fn unread(method: &Method, uri: &Uri) -> Response {
    let asked = format!("{method} {}", uri.path());
    refused(
        &asked,
        CARD_AT.method,
        bad_request(
            &format!(
                "No endpoint reads `{asked}`: an `{{org}}`, a `{{card}}` or a command of its path is no text of UTF-8 once its percent-encoding is read."
            ),
            &format!(
                "Name the organisation by its id, the card by its id or its key, and the command by its name, as `{CREATE_AT}`, `{COMMAND_AT}`, `{CARD_AT}` and `{SETTINGS_AT}` take them."
            ),
        ),
    )
}

/// Answers a path or a method that no endpoint holds: `bad_request`, with the endpoints.
async fn nowhere(method: Method, uri: Uri) -> Response {
    let asked = format!("{method} {}", uri.path());
    refused(
        &asked,
        CARD_AT.method,
        bad_request(
            &format!("No endpoint answers `{asked}`."),
            &format!(
                "Send one of the endpoints: `{CREATE_AT}`, `{COMMAND_AT}`, `{CARD_AT}` and `{SETTINGS_AT}`."
            ),
        ),
    )
}

/// The refusal of a command that this program does not know, with the commands that it knows.
fn unknown(name: &str) -> Stop {
    bad_request(
        &format!("This program knows no command `{name}` that `{COMMAND_AT}` sends."),
        &format!(
            "Send one of the commands `{}` to `{COMMAND_AT}`, or `create` to `{CREATE_AT}`.",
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
