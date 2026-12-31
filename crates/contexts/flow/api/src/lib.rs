// SPDX-License-Identifier: Apache-2.0
//! The flow's endpoints over HTTP: the making of a pool, by [`making`], the four calls that a pool's runner (of a pool) makes, by [`endpoints`], and the three of a turn host, which reads its work order, reports how its turn goes and says how its attempt ended, by [`turn_endpoints`], mounted where `wire::endpoints` gives their addresses.
//!
//! Each endpoint is one organisation's, the one that its path names as `{org}`, and answers on calls made for that organisation and for that request alone. A request is read in the one order that `firstorder_http` states for every endpoint, and answered as it says. What a making reads in that order is in the file `make`, and what a turn host's request does in the file `turns`. A call takes a pool's token and no other; its path's pool must read as an id, and be the one that the token is of; and then its body is read, and the call is made. So nothing of the body is read of a caller that is not the pool's own, and a pool that is another's is answered as one that is not there. Each refusal has a fix for whoever runs the pool's runner (of a pool).
//!
//! A request's work ends with its caller: a pool whose maker has gone before it is kept is not made. So a `claim` that waits is judged no more once its runner (of a pool) gave it up; and a call that is cut as it is kept is kept whole or not at all, as one whose answer was lost; and so is what a turn host tells.
//!
//! Nothing here writes a line to either stream: the one line of a call that the program failed is `firstorder_http`'s, and no body is printed, at any level.

mod http;
mod make;
mod turns;

use std::future::Future;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request};
use axum::http::{HeaderMap, Method, Uri};
use axum::response::Response;
use axum::routing::on;
use firstorder_http::{Asked, Stop, body, filter, refused, shown, unended};
use flow_application::{PoolCalls, pool_token_at};
use serde::de::DeserializeOwned;
use tokio::task::JoinSet;
use wire::access::OrganisationId;
use wire::endpoints::{Address, CLAIM_AT, LIMIT, REGISTER_AT, RETIRE_AT, RETURN_AT};
use wire::flow::{ClaimCall, RegisterCall, RetireCall, ReturnCall};
use wire::object::Id;

use crate::http::{bounded, no_pool, read, said, unlooked, unproven, unread};

pub use make::making;
pub use turns::turn_endpoints;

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

/// The texts by which a path names an organisation, and a pool of its.
type Named = (String, String);

/// Returns the four endpoints alone, with no answer of their own to any other path. `calls` gives the calls of one organisation's pools: each request asks it once at most, for the organisation that its path names, and drops what it gave as it ends, so giving them must ask the database nothing.
pub fn endpoints<C, M>(calls: M) -> Router
where
    C: PoolCalls + 'static,
    M: Fn(&OrganisationId) -> C + Clone + Send + Sync + 'static,
{
    Call::ALL.into_iter().fold(Router::new(), |router, call| {
        let calls = calls.clone();
        router.merge(endpoint(
            call.address(),
            call.name(),
            unread,
            move |named, request| taken(call, named, request, calls),
        ))
    })
}

/// Returns the endpoint at `at` alone, which answers as the command `name`: `work` is given what the path names, a text for each of its parts in braces, and the request, and ends with its caller. `unread` answers a request a part of whose path is no text.
fn endpoint<P, F, W>(
    at: Address,
    name: &'static str,
    unread: fn(&Method, &Uri) -> Response,
    work: W,
) -> Router
where
    P: DeserializeOwned + Send + 'static,
    F: Future<Output = Result<Response, Stop>> + Send + 'static,
    W: FnOnce(P, Request) -> F + Clone + Send + Sync + 'static,
{
    let handler = move |path: Result<Path<P>, PathRejection>, request: Request| async move {
        match path {
            Ok(Path(named)) => {
                let asked = Asked::new(name, at, request.uri());
                ended(&asked, work(named, request)).await
            }
            Err(_) => unread(request.method(), request.uri()),
        }
    };
    Router::new().route(at.path, on(filter(at.method), handler))
}

/// Takes `request`, which makes `call` of the pool that its path names, by `named`, on what `calls` gives for its organisation, and returns its answer.
async fn taken<C: PoolCalls>(
    call: Call,
    named: Named,
    request: Request,
    calls: impl Fn(&OrganisationId) -> C,
) -> Result<Response, Stop> {
    let (head, sent) = request.into_parts();
    let (calls, pool) = entered(&named, &head.headers, calls).await?;
    let body = body(&head.headers, sent, LIMIT).await?;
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

/// Returns the calls that `calls` gives for the organisation that a path names, by the first of `named`, and the pool of its that the path names, by the second, once the token that `headers` show is that pool's own.
///
/// # Errors
///
/// What [`unproven`] refuses, where they show no live token of a pool of that organisation; `no_pool` where the path's pool is no id, or is not the token's; and what [`unlooked`] refuses, where the token could not be looked up.
async fn entered<C: PoolCalls>(
    (organisation, pool): &Named,
    headers: &HeaderMap,
    calls: impl Fn(&OrganisationId) -> C,
) -> Result<(C, Id), Stop> {
    let token = pool_token_at(organisation, shown(headers)).map_err(unproven)?;
    let pool: Id = pool.parse().map_err(|_| no_pool())?;
    let calls = calls(token.organisation());
    let own = calls
        .pool_of(&token)
        .await
        .map_err(|failure| unlooked(&failure))?;
    if own.map_err(unproven)? != pool {
        return Err(no_pool());
    }
    Ok((calls, pool))
}

/// Runs `work`, which does what was `asked`, in a task of its own that ends where this is dropped, as it is once the caller has gone, and returns its answer. Work that did not end is a `bug`, as [`unended`] says.
async fn ended(
    asked: &Asked,
    work: impl Future<Output = Result<Response, Stop>> + Send + 'static,
) -> Response {
    let mut tasks = JoinSet::new();
    tasks.spawn(work);
    let stop = match tasks.join_next().await {
        Some(Ok(Ok(response))) => return response,
        Some(Ok(Err(stop))) => stop,
        Some(Err(error)) => unended(Some(&error)),
        None => unended(None),
    };
    refused(asked, stop)
}
