// SPDX-License-Identifier: Apache-2.0
//! The flow's endpoints over HTTP: the four calls that a pool's runner (of a pool) makes, mounted where `wire::endpoints` gives their addresses. No program serves them yet.
//!
//! Each endpoint is one organisation's, the one that its path names as `{org}`, and answers on calls made for that organisation and for that request alone. A request is read in one order: its path, and one that names no organisation or no pool by a text that is an id is answered as of a pool that is not there; its body, up to its limit; and then the call is made. Each answers the envelope that every command answers, a refusal with the HTTP status of its class and a fix of its own. Nothing here asks who calls: whoever serves these endpoints first has the pool prove itself.
//!
//! A request's work ends with its caller. So a `claim` that waits is judged no more once its runner (of a pool) gave it up; and a call that is cut as it is kept is kept whole or not at all, as one whose answer was lost.
//!
//! Nothing here writes a line to either stream: no body is printed, at any level.

mod http;

use std::future::Future;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request};
use axum::response::Response;
use axum::routing::on;
use flow_application::PoolCalls;
use tokio::task::JoinSet;
use wire::access::OrganisationId;
use wire::endpoints::{Address, CLAIM_AT, REGISTER_AT, RETIRE_AT, RETURN_AT};
use wire::object::Id;

use crate::http::{Stop, body, bug, filter, no_pool, read, refused, said};

/// The four calls, each of which has an endpoint.
#[derive(Clone, Copy)]
enum Call {
    /// `register`.
    Register,
    /// `claim`.
    Claim,
    /// `return`.
    Return,
    /// `retire`.
    Retire,
}

impl Call {
    /// Every call.
    const ALL: [Self; 4] = [Self::Register, Self::Claim, Self::Return, Self::Retire];

    /// Returns its name, which its answer's envelope says.
    const fn name(self) -> &'static str {
        match self {
            Self::Register => "register",
            Self::Claim => "claim",
            Self::Return => "return",
            Self::Retire => "retire",
        }
    }

    /// Returns where its endpoint is mounted.
    const fn address(self) -> Address {
        match self {
            Self::Register => REGISTER_AT,
            Self::Claim => CLAIM_AT,
            Self::Return => RETURN_AT,
            Self::Retire => RETIRE_AT,
        }
    }
}

/// Returns the four endpoints alone, with no answer of their own to any other path. `calls` gives the calls of one organisation's pools: each request asks it once at most, for the organisation that its path names, and drops what it gave as it ends, so giving them must ask the database nothing.
pub fn endpoints<C, M>(calls: M) -> Router
where
    C: PoolCalls + 'static,
    M: Fn(&OrganisationId) -> C + Clone + Send + Sync + 'static,
{
    Call::ALL.into_iter().fold(Router::new(), |router, call| {
        let calls = calls.clone();
        let handler = move |path: Result<Path<(String, String)>, PathRejection>,
                            request: Request| {
            ended(call, taken(call, path, request, calls))
        };
        let address = call.address();
        router.route(address.path, on(filter(address.method), handler))
    })
}

/// Takes `request`, which makes `call` of the pool that `path` names, on what `calls` gives for its organisation, and returns its answer.
async fn taken<C: PoolCalls>(
    call: Call,
    path: Result<Path<(String, String)>, PathRejection>,
    request: Request,
    calls: impl Fn(&OrganisationId) -> C,
) -> Result<Response, Stop> {
    let Path((organisation, pool)) = path.map_err(|_| no_pool())?;
    let organisation: OrganisationId = organisation.parse().map_err(|_| no_pool())?;
    let pool: Id = pool.parse().map_err(|_| no_pool())?;
    let body = body(request.into_body()).await?;
    let name = call.name();
    match call {
        Call::Register => {
            let register = read(name, &body)?;
            said(name, calls(&organisation).register(&pool, register).await)
        }
        Call::Claim => {
            let claim = read(name, &body)?;
            said(name, calls(&organisation).claim(&pool, &claim).await)
        }
        Call::Return => {
            let back = read(name, &body)?;
            said(name, calls(&organisation).take_return(&pool, &back).await)
        }
        Call::Retire => {
            let retire = read(name, &body)?;
            said(name, calls(&organisation).retire(&pool, &retire).await)
        }
    }
}

/// Runs `work`, which `call` asks, in a task of its own that ends where this is dropped, as it is once the caller has gone, and returns its answer. Work that did not end is a `bug`, whose sentence never holds a panic's own words, which may hold a value from outside.
async fn ended(
    call: Call,
    work: impl Future<Output = Result<Response, Stop>> + Send + 'static,
) -> Response {
    let mut tasks = JoinSet::new();
    tasks.spawn(work);
    let stop = match tasks.join_next().await {
        Some(Ok(Ok(response))) => return response,
        Some(Ok(Err(stop))) => stop,
        Some(Err(error)) if error.is_panic() => bug("The call's work did not end: it panicked."),
        Some(Err(_)) | None => bug("The call's work did not end: it was cancelled."),
    };
    refused(call.name(), &stop)
}
