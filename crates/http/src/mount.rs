// SPDX-License-Identifier: Apache-2.0
//! How an endpoint is mounted, the same for every one that a credential opens: its path is read, what was asked is named, and its work is run, to its own end or until its caller goes. The crate's page says where each of the two endings is right, and an endpoint's context says which one it takes.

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

use crate::answer::{Asked, Stop, refused, unended, unstored};
use crate::read::filter;

/// Returns the endpoint at `at` alone, with no answer of its own to any other path or method. `unread` answers a request a part of whose path is no text, by the method and the address of that request, and nothing more is done of it. Of any other, `name` says which command it asks for, by what its path names, before any of that is judged; and `work` is given what was asked, what the path names, a text for each of its parts in braces, and the request, and answers it by one of the two endings, [`whole`] or [`ended`]. An answer to a request that shows a cookie, whichever it is, is never stored, as [`unstored`] says, so that no endpoint has to say so of its own.
pub fn endpoint<P, N, F, W>(
    at: Address,
    name: N,
    unread: fn(&Method, &Uri) -> Response,
    work: W,
) -> Router
where
    P: DeserializeOwned + Send + 'static,
    N: Fn(&P) -> &str + Clone + Send + Sync + 'static,
    F: Future<Output = Response> + Send + 'static,
    W: FnOnce(Asked, P, Request) -> F + Clone + Send + Sync + 'static,
{
    let handler = move |path: Result<Path<P>, PathRejection>, request: Request| async move {
        let by_cookie = request.headers().contains_key(COOKIE);
        let answer = match path {
            Ok(Path(named)) => {
                let asked = Asked::new(name(&named), at, request.uri());
                work(asked, named, request).await
            }
            Err(_) => unread(request.method(), request.uri()),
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
