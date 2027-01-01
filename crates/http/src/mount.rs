// SPDX-License-Identifier: Apache-2.0
//! How an endpoint is mounted, the same for every one that a credential opens: its row of the table is found by its address, its path is read, what was asked is named by the word of the row, and its work is run, to its own end or until its caller goes. The crate's page says where each of the two endings is right, and an endpoint's context says which one it takes.

use std::borrow::Cow;
use std::future::Future;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request};
use axum::http::header::COOKIE;
use axum::http::{Method, Uri};
use axum::response::Response;
use axum::routing::on;
use serde::de::DeserializeOwned;
use tokio::task::JoinSet;
use wire::endpoints::Address;

use crate::answer::{Asked, Stop, part, refused, unended, unstored};
use crate::read::filter;

/// The part of an address that says which of the commands that share it a request asks for.
const COMMAND: &str = "{command}";

/// Returns the endpoint at `at` alone, as [`address_as`] does, whose answers name what was asked by the word of its row of the table, or, where the address is one that commands share, by the command that the request's path names, before that is judged. An address that has no row is mounted nowhere: a request there is answered as one to any other path that no endpoint holds.
pub fn endpoint<P, F, W>(at: Address, unread: fn(&Method, &Uri) -> Response, work: W) -> Router
where
    P: DeserializeOwned + Send + 'static,
    F: Future<Output = Response> + Send + 'static,
    W: FnOnce(Asked, P, Request) -> F + Clone + Send + Sync + 'static,
{
    at.row().map_or_else(Router::new, |row| {
        address_as(at, row.answers_as, unread, work)
    })
}

/// Returns the address `at` alone, with no answer of its own to any other path or method, whose answers name what was asked as `answers_as`. It is for an address that is no endpoint of the table, as those of signing in are, and every other is mounted by [`endpoint`]. `unread` answers a request a part of whose path is no text, by the method and the address of that request, and nothing more is done of it. Of any other, `work` is given what was asked, what the path names, a text for each of its parts in braces, and the request, and answers it by one of the two endings, [`whole`] or [`ended`]. An answer to a request that shows a cookie, whichever it is, is never stored, as [`unstored`] says, so that no endpoint has to say so of its own.
pub fn address_as<P, F, W>(
    at: Address,
    answers_as: &'static str,
    unread: fn(&Method, &Uri) -> Response,
    work: W,
) -> Router
where
    P: DeserializeOwned + Send + 'static,
    F: Future<Output = Response> + Send + 'static,
    W: FnOnce(Asked, P, Request) -> F + Clone + Send + Sync + 'static,
{
    let handler = move |path: Result<Path<P>, PathRejection>, request: Request| async move {
        let by_cookie = request.headers().contains_key(COOKIE);
        let command = if at.path.contains(COMMAND) {
            part(at, COMMAND, request.uri())
        } else {
            Some(Cow::Borrowed(answers_as))
        };
        let answer = match (path, command) {
            (Ok(Path(named)), Some(command)) => {
                let asked = Asked::new(&command, at, request.uri());
                work(asked, named, request).await
            }
            (Err(_), _) | (Ok(_), None) => unread(request.method(), request.uri()),
        };
        if by_cookie { unstored(answer) } else { answer }
    };
    Router::new().route(at.path, on(filter(at.method), handler))
}

/// Runs `work`, which does what was `asked`, to its end, though its caller goes, and returns its answer, or, for work that did not end, a `bug` that says whether it panicked or was cancelled. The work is a task of its own, which a second task waits for: that one writes the answer, so that the log line of a request that failed, by a panic too, is written whether or not its caller is still there.
pub async fn whole<F>(asked: Asked, work: F) -> Response
where
    F: Future<Output = Result<Response, Stop>> + Send + 'static,
{
    let answering = asked.clone();
    let answer = async move {
        let worked = tokio::spawn(work).await;
        let done = worked.unwrap_or_else(|error| Err(unended(Some(&error))));
        done.unwrap_or_else(|stop| refused(&answering, stop))
    };
    let written = tokio::spawn(answer).await;
    written.unwrap_or_else(|error| refused(&asked, unended(Some(&error))))
}

/// Runs `work`, which does what was `asked`, in a task of its own that ends where this is dropped, as it is once the caller has gone, and returns its answer. Work that did not end is a `bug`, as it is under [`whole`].
pub async fn ended<F>(asked: Asked, work: F) -> Response
where
    F: Future<Output = Result<Response, Stop>> + Send + 'static,
{
    let mut tasks = JoinSet::new();
    tasks.spawn(work);
    let stop = match tasks.join_next().await {
        Some(Ok(Ok(response))) => return response,
        Some(Ok(Err(stop))) => stop,
        Some(Err(error)) => unended(Some(&error)),
        None => unended(None),
    };
    refused(&asked, stop)
}
