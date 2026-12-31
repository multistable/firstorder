// SPDX-License-Identifier: Apache-2.0
//! The board's endpoints over HTTP, mounted where `wire::endpoints` declares them: a card created, a command sent to a card, a card read, by its id or its key, a page of the open cards listed, or of the asks that wait on them, a page of the feed read, an organisation's settings read, its tags read, a page of them or one, and the policy in force read whole.
//!
//! Each endpoint is one organisation's, the one that its path names as `{org}`, and answers on stores made for that organisation and for that request alone, so that nothing of one organisation is kept for the next request.
//!
//! Each request is read in the one order that `firstorder_http` states for every endpoint, and answered as it says, while whoever mounts the endpoints answers a path or a method that none of them holds. The token is a laptop's or an automation's and no other type's, held to the organisation that the path names before any store is made or asked, and then read, before the board is touched. Once the request is read whole, the policy in force is, from the store for that request alone, and who the caller is under it; and last comes the board's use case. Each answers the envelope, but the feed, whose page is lines; a refusal has the fix of its code at that endpoint, never an answer in another's words. A request's work runs to its end in a task of its own, so that a caller that goes before its answer leaves nothing half done: the same request sent again under its key is answered as the first was kept.
//!
//! Nothing here writes a line to either stream: the one line of a request that the program failed is `firstorder_http`'s, and no header's value and no body is printed, at any level.

mod answer;
mod feed;
mod listed;
mod objects;
mod policy;
mod read;

use std::future::Future;

use axum::Router;
use axum::body::Body;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request};
use axum::http::{HeaderMap, Method, Uri};
use axum::response::Response;
use axum::routing::on;
use board_application::{
    Addressed, Doing, Sender, Sent, SignedIn, Store, access, bearer, caller, card_addressed,
    commit, judging, token_at, view,
};
use firstorder_http::{Asked, answered, body, filter, unended};
use wire::Code;
use wire::access::OrganisationId;
use wire::board::Command;
use wire::endpoints::{
    ASKS_AT, CARD_AT, CARDS_AT, COMMAND_AT, CREATE_AT, FEED_AT, LIMIT, POLICY_AT, SETTINGS_AT,
    TAG_AT, TAGS_AT, commands,
};

pub use crate::answer::fix;
use crate::answer::{Stop, refused};
use crate::read::{expected, key};

/// The stores of one organisation, which one request asks: the board's store and access's store, both bound to it, and of one sort of unit, so that access's reads the grants in the unit of a command.
pub struct Stores<S, A> {
    /// The board's store.
    pub board: S,
    /// Access's store.
    pub access: A,
}

/// Returns the board's endpoints, those that `wire::endpoints` names of the cards, of the asks, of the feed, of the settings, of the tags and of the policy, and no answer to any other path or method, which is for whoever mounts them to give. `stores` makes an organisation's stores: each request calls it once at most, for the organisation that its path and its token both name, and drops what it made as it ends, so making them must ask the database nothing.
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
                                let asked = Asked::new("create", CREATE_AT, &head.uri);
                                whole(asked, created(creating, org, head.headers, body)).await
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
                                    Asked::new(&name, COMMAND_AT, &head.uri),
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
                            let asked = Asked::new("card", CARD_AT, &uri);
                            whole(asked, shown(reading, org, card, headers)).await
                        }
                        Err(_) => unread(&method, &uri),
                    }
                },
            ),
        )
        .merge(listed::endpoints(stores.clone()))
        .merge(feed::endpoints(stores.clone()))
        .merge(objects::endpoints(stores.clone()))
        .merge(policy::endpoints(stores))
}

/// Returns whose token `headers` show, the token's organisation, and that organisation's stores, which `stores` makes, for a request that does `doing`. The token is held to `org`, the text of the path's `{org}`, before any store is made, and is the one thing that the stores are asked here.
///
/// # Errors
///
/// `not_signed_in` where `headers` show no token of ours, one of a type that is not taken here, as a pool's, one that is not kept, or one of an organisation that was removed, live or ended; `no_organisation` where it is a token of ours and `org` is not its organisation's id; `token_ended` where any other has ended; `busy` or `bug` where access's store failed.
async fn entered<S: Store, A: access::Store>(
    stores: impl Fn(&OrganisationId) -> Stores<S, A>,
    org: &str,
    headers: &HeaderMap,
    doing: Doing,
) -> Result<(SignedIn, OrganisationId, Stores<S, A>), Stop> {
    let token = token_at(org, firstorder_http::shown(headers))?;
    let organisation = token.organisation().clone();
    let stores = stores(&organisation);
    let signed_in = bearer(&stores.access, &token, doing).await?;
    Ok((signed_in, organisation, stores))
}

/// Runs `work`, which does what was `asked`, to its end, though its caller goes, and returns its answer, or, for work that did not end, the `bug` that [`unended`] says. The work is a task of its own, which a second task waits for: that one writes the answer, so that the log line of a request that failed, by a panic too, is written whether or not its caller is still there.
async fn whole<F>(asked: Asked, work: F) -> Response
where
    F: Future<Output = Result<Response, Stop>> + Send + 'static,
{
    let answering = asked.clone();
    let answer = async move {
        let ended = tokio::spawn(work).await;
        let done = ended.unwrap_or_else(|error| Err(unended(Some(&error)).into()));
        done.unwrap_or_else(|stop| refused(&answering, stop))
    };
    let written = tokio::spawn(answer).await;
    written.unwrap_or_else(|error| refused(&asked, unended(Some(&error)).into()))
}

/// Creates, in the organisation that `org` names, the card that the body's arguments of `create` name.
async fn created<S: Store, A: access::Store<Unit = S::Unit>>(
    stores: impl Fn(&OrganisationId) -> Stores<S, A>,
    org: String,
    headers: HeaderMap,
    args: Body,
) -> Result<Response, Stop> {
    let (signed_in, organisation, stores) = entered(stores, &org, &headers, Doing::Sending).await?;
    let key = key(&headers)?;
    let args = body(&headers, args, LIMIT).await?;
    let create = wire::endpoints::create(&args).map_err(|why| not_the_arguments("create", &why))?;
    let judging = judging(&stores.board, &stores.access, Doing::Sending).await?;
    let sender = Sender {
        organisation: &organisation,
        caller: &caller(signed_in, &judging),
    };
    let sent = Sent {
        card: &Addressed::Id(create.id),
        command: &Command::Create(create),
        key: &key,
        expect: None,
    };
    let committed = commit(&stores.board, &stores.access, &judging, &sender, &sent).await?;
    Ok(answered("create", committed)?)
}

/// Sends the command `name` to the card of the organisation that `org` names that `card` names, by its id or its key, with the body's arguments, expecting the revision of the card that `uri`'s query names, where it names one.
async fn sent<S: Store, A: access::Store<Unit = S::Unit>>(
    stores: impl Fn(&OrganisationId) -> Stores<S, A>,
    org: String,
    (card, name): (String, String),
    uri: Uri,
    headers: HeaderMap,
    args: Body,
) -> Result<Response, Stop> {
    let (signed_in, organisation, stores) = entered(stores, &org, &headers, Doing::Sending).await?;
    if !commands().contains(&name.as_str()) {
        return Err(unknown(&name).into());
    }
    let key = key(&headers)?;
    let expect = expected(uri.query())?;
    let args = body(&headers, args, LIMIT).await?;
    let command =
        wire::endpoints::read(&name, &args).map_err(|why| not_the_arguments(&name, &why))?;
    let judging = judging(&stores.board, &stores.access, Doing::Sending).await?;
    let sender = Sender {
        organisation: &organisation,
        caller: &caller(signed_in, &judging),
    };
    let sent = Sent {
        card: &card_addressed(&stores.board, &stores.access, &judging, &sender, &card).await?,
        command: &command,
        key: &key,
        expect,
    };
    let committed = commit(&stores.board, &stores.access, &judging, &sender, &sent).await?;
    Ok(answered(&name, committed)?)
}

/// Reads the card of the organisation that `org` names that `card` names, by its id or its key, as its view, for a caller who may read it.
async fn shown<S: Store, A: access::Store<Unit = S::Unit>>(
    stores: impl Fn(&OrganisationId) -> Stores<S, A>,
    org: String,
    card: String,
    headers: HeaderMap,
) -> Result<Response, Stop> {
    let (signed_in, organisation, stores) = entered(stores, &org, &headers, Doing::Reading).await?;
    let judging = judging(&stores.board, &stores.access, Doing::Reading).await?;
    let sender = Sender {
        organisation: &organisation,
        caller: &caller(signed_in, &judging),
    };
    let view = view(&stores.board, &stores.access, &judging, &sender, &card).await?;
    Ok(answered("card", view)?)
}

/// Answers a path that an endpoint holds, whose `{org}`, `{card}`, `{tag}` or command is no text once its percent-encoding is read: `bad_request`, before anything else is read.
fn unread(method: &Method, uri: &Uri) -> Response {
    firstorder_http::unread(
        method,
        uri,
        "an `{org}`, a `{card}`, a `{tag}` or a command",
        &format!(
            "Name the organisation by its id, the card by its id or its key, the tag by its id, and the command by its name, as `{CARDS_AT}`, `{CREATE_AT}`, `{COMMAND_AT}`, `{CARD_AT}`, `{ASKS_AT}`, `{FEED_AT}`, `{SETTINGS_AT}`, `{TAGS_AT}`, `{TAG_AT}` and `{POLICY_AT}` take them."
        ),
    )
}

/// The refusal of a command that this program does not know, with the commands that it knows.
fn unknown(name: &str) -> firstorder_http::Stop {
    firstorder_http::Stop::new(
        Code::BadRequest,
        &format!("This program knows no command `{name}` that `{COMMAND_AT}` sends."),
        &format!(
            "Send one of the commands `{}` to `{COMMAND_AT}`, or `create` to `{CREATE_AT}`.",
            commands().join("`, `")
        ),
    )
}

/// The refusal of a body that is not the arguments of the command `name`, for the reason `why`.
fn not_the_arguments(name: &str, why: &str) -> firstorder_http::Stop {
    firstorder_http::Stop::new(
        Code::BadRequest,
        &format!("The body is not the arguments of `{name}`: {why}."),
        &format!(
            "Send the arguments of `{name}` as JSON, as the contract `contracts/commands.json` states them."
        ),
    )
}
