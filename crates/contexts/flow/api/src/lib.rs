// SPDX-License-Identifier: Apache-2.0
//! The flow's endpoints over HTTP: the making of a pool, by [`making`], and the four calls that a pool's runner (of a pool) makes, by [`endpoints`], mounted where `wire::endpoints` gives their addresses.
//!
//! Each endpoint is one organisation's, the one that its path names as `{org}`, and answers on calls made for that organisation and for that request alone. The making of a pool, which is a person's to ask, is read as the file `make` says. A call is read in one order: its token, a pool's and no other, held to the organisation that the path names; the path's pool, whose id reads as one; the pool that the token is of, which is the path's; its body, up to its limit; and then the call is made. So nothing of the body is read of a caller that is not the pool's own, and a pool that is another's is answered as one that is not there. Each answers the envelope that every command answers, a refusal with the HTTP status of its class and a fix of its own.
//!
//! A request's work ends with its caller: a pool whose maker has gone before it is kept is not made. So a `claim` that waits is judged no more once its runner (of a pool) gave it up; and a call that is cut as it is kept is kept whole or not at all, as one whose answer was lost.
//!
//! Nothing here writes a line to either stream: no body is printed, at any level.

mod http;
mod make;

use std::future::Future;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request};
use axum::http::{HeaderMap, Uri};
use axum::response::Response;
use axum::routing::on;
use flow_application::{PoolCalls, pool_token_at};
use tokio::task::JoinSet;
use wire::access::OrganisationId;
use wire::endpoints::{Address, CLAIM_AT, REGISTER_AT, RETIRE_AT, RETURN_AT};
use wire::flow::{ClaimCall, RegisterCall, RetireCall, ReturnCall};
use wire::object::Id;

use crate::http::{
    Stop, body, bounded, bug, failed, filter, no_pool, read, refused, said, shown, unproven,
};

pub use make::making;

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
            ended(call.name(), taken(call, path, request, calls))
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
    let (calls, pool) = entered(path, request.uri(), request.headers(), calls).await?;
    let body = body(request.into_body()).await?;
    let name = call.name();
    match call {
        Call::Register => {
            let register: RegisterCall = read(name, &body)?;
            bounded(&register.runner)?;
            said(name, calls.register(&pool, register).await)
        }
        Call::Claim => {
            let claim: ClaimCall = read(name, &body)?;
            bounded(&claim.runner)?;
            said(name, calls.claim(&pool, &claim).await)
        }
        Call::Return => {
            let back: ReturnCall = read(name, &body)?;
            bounded(&back.runner)?;
            said(name, calls.take_return(&pool, &back).await)
        }
        Call::Retire => {
            let retire: RetireCall = read(name, &body)?;
            bounded(&retire.runner)?;
            said(name, calls.retire(&pool, &retire).await)
        }
    }
}

/// Returns the calls that `calls` gives for the organisation that `path` names, and the pool of its that the path names, once the token that `headers` show is that pool's own.
///
/// # Errors
///
/// What [`unproven`] refuses, where they show no live token of a pool of that organisation; `no_pool` where the path's pool is no id, or is not the token's; and what [`failed`] refuses, where the token could not be looked up.
async fn entered<C: PoolCalls>(
    path: Result<Path<(String, String)>, PathRejection>,
    uri: &Uri,
    headers: &HeaderMap,
    calls: impl Fn(&OrganisationId) -> C,
) -> Result<(C, Id), Stop> {
    let (organisation, pool) = named(path, uri);
    let token = pool_token_at(&organisation, shown(headers)).map_err(unproven)?;
    let pool = pool
        .and_then(|pool| pool.parse::<Id>().ok())
        .ok_or_else(no_pool)?;
    let calls = calls(token.organisation());
    let own = calls
        .pool_of(&token)
        .await
        .map_err(|failure| failed(&failure))?;
    if own.map_err(unproven)? != pool {
        return Err(no_pool());
    }
    Ok((calls, pool))
}

/// Returns the texts by which `path`, that of `uri`, names an organisation and a pool. A path that is no text once it is read names no pool, and its organisation by what was sent, which no token's text is where it needed reading.
fn named(
    path: Result<Path<(String, String)>, PathRejection>,
    uri: &Uri,
) -> (String, Option<String>) {
    path.map_or_else(
        |_| {
            (
                uri.path().split('/').nth(3).unwrap_or_default().to_owned(),
                None,
            )
        },
        |Path((organisation, pool))| (organisation, Some(pool)),
    )
}

/// Runs `work`, which the request `name` asks, in a task of its own that ends where this is dropped, as it is once the caller has gone, and returns its answer. Work that did not end is a `bug`, whose sentence never holds a panic's own words, which may hold a value from outside.
async fn ended(
    name: &str,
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
    refused(name, &stop)
}
