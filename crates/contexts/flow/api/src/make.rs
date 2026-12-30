// SPDX-License-Identifier: Apache-2.0
//! The endpoint that makes a pool, for a person through their laptop's token, and answers it with the pool's own token, once.
//!
//! A request is read in one order: its token, a laptop's and no other, held to the organisation that the path names; the path's pool, the id that its maker chose; whose the token is; its body, up to its limit; and then the pool is made, where its maker may make one. So nothing of the body is read of a caller who is nobody here, and whoever may not make a pool is never told whether the organisation has one of that id.

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::on;
use flow_application::{Failure, MakingAsked, NoBearer, PoolMaker, laptop_token_at};
use wire::access::OrganisationId;
use wire::endpoints::POOL_AT;
use wire::object::{Id, PoolSpec};
use wire::{Code, Envelope};

use crate::http::{Stop, body, failed, filter, json, shown, written};
use crate::{ended, named};

/// The endpoint's name, which its answer's envelope says.
const MAKE: &str = "make";

/// What to do about a body that is not the making of a pool.
const FIELDS: &str = "Send the pool's `spec` as JSON, `{}` for a pool of one slot of each kind, as the contract `contracts/pools.json` states it.";

/// Returns the endpoint that makes a pool alone, with no answer of its own to any other path. `makers` gives what makes one organisation's pools: each request asks it once at most, for the organisation that its path names, and drops what it gave as it ends, so giving it must ask the database nothing.
pub fn making<C, M>(makers: M) -> Router
where
    C: PoolMaker + 'static,
    M: Fn(&OrganisationId) -> C + Clone + Send + Sync + 'static,
{
    let handler = move |path: Result<Path<(String, String)>, PathRejection>, request: Request| {
        ended(MAKE, made(path, request, makers))
    };
    Router::new().route(POOL_AT.path, on(filter(POOL_AT.method), handler))
}

/// Makes the pool that `path` names as the body of `request` writes it, on what `makers` gives for its organisation, and returns its answer.
async fn made<C: PoolMaker>(
    path: Result<Path<(String, String)>, PathRejection>,
    request: Request,
    makers: impl Fn(&OrganisationId) -> C,
) -> Result<Response, Stop> {
    let (organisation, pool) = named(path, request.uri());
    let token = laptop_token_at(&organisation, shown(request.headers())).map_err(unsigned)?;
    let pool: Id = pool.unwrap_or_default().parse().map_err(|refusal| {
        let fix = "Name the pool in the address by an id of its own, of lower-case letters, digits and hyphens.";
        Stop::of(refusal, fix)
    })?;
    let maker = makers(token.organisation());
    let actor = maker.maker_of(&token).await;
    let actor = actor
        .map_err(|failure| failed(&failure))?
        .map_err(unsigned)?;
    let body = json(MAKE, &body(request.into_body()).await?, FIELDS)?;
    let spec = PoolSpec::written(&pool, &body).map_err(|refusal| {
        let fix = "Mend each place that `details` names, as the contract `contracts/pools.json` states it, and send the whole again.";
        Stop::of(*refusal, fix)
    })?;
    match maker.make(actor, &pool, spec).await {
        Ok(MakingAsked::Made(made)) => Ok(written(
            StatusCode::OK,
            &Envelope::answered(MAKE, made, Vec::new()),
        )),
        Ok(MakingAsked::Kept) => Err(Stop::new(
            Code::AlreadyExists,
            "The organisation has a pool of this id already, which stays as it is, and its token with it.",
            "Make the pool under an id that no pool of the organisation has. The token of the one that is there was shown as it was made, and no endpoint shows it again.",
        )),
        Ok(MakingAsked::NotPermitted(refusal)) => Err(Stop::of(
            *refusal,
            "Leave it to whoever holds `admin` at the organisation, whom its people file lists as an `owner`. Their laptop's token makes the organisation's first pool alone: any later one is for a person signed in as themselves.",
        )),
        Err(failure) => Err(unmade(&failure)),
    }
}

/// The refusal of a request that signs nobody in, for the reason `none`, in access's words, with a fix for whoever makes a pool. The fix for a token of another organisation is, word for word, the one that every context's endpoints give.
fn unsigned(none: NoBearer) -> Stop {
    let fix = match none {
        NoBearer::Unknown => {
            "Send the request with a live laptop's token of the organisation, as `Authorization: Bearer fo_laptop_…`: a pool's token makes no pool."
        }
        NoBearer::Elsewhere => {
            "Name the organisation that the token is of, which the token's own text names after its type."
        }
        NoBearer::Ended => "Send the request with a laptop's token that has not ended.",
    };
    Stop::of(none.refusal(), fix)
}

/// The refusal of a making that failed as `failure`: one that may pass says what the pool's maker does where the pool was kept and its answer lost, since no endpoint shows a token twice.
fn unmade(failure: &Failure) -> Stop {
    if !failure.may_pass() {
        return failed(failure);
    }
    Stop::new(
        Code::Busy,
        "The store did not answer in time, or the connection to it went, so the pool may have been made, or not.",
        "Send the same request again once the store answers. Where it is then refused, since the organisation has a pool, and nobody else made one, this request made it, and its token was shown to nobody: tell whoever runs this program, since no request gives a pool another token yet.",
    )
}
