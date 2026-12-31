// SPDX-License-Identifier: Apache-2.0
//! The endpoint that makes a pool, for a person through their laptop's token, and answers it with the pool's own token, once.
//!
//! A request is read in the one order that `firstorder_http` states for every endpoint that a token guards. It takes a laptop's token and no other; its path's pool must read as an id, the one that its maker chose; once whose the token is was read, the request must say that it makes a pool, and hold no query; and then its body is read, and the pool is made, where its maker may make one. So nothing of the body is read of a caller who is nobody here, and whoever may not make a pool is never told whether the organisation has one of that id.

use axum::Router;
use axum::extract::Request;
use axum::response::Response;
use firstorder_http::{
    Asked, ELSEWHERE, Stop, answered, body, bug, ended, endpoint, makes, query, shown,
};
use flow_application::{Failure, MakingAsked, NoBearer, PoolMaker, laptop_token_at};
use wire::Code;
use wire::access::OrganisationId;
use wire::endpoints::{LIMIT, POOL_AT};
use wire::object::{Id, PoolSpec, Write};

use crate::Named;
use crate::http::{json, unlooked, unread};

/// What to do about a body that is not the making of a pool.
const FIELDS: &str = "Send the pool's `spec` as JSON, `{}` for a pool of one slot of each kind, as the contract `contracts/pools.json` states it.";

/// Returns the endpoint that makes a pool alone, with no answer of its own to any other path. `makers` gives what makes one organisation's pools: each request asks it once at most, for the organisation that its path names, and drops what it gave as it ends, so giving it must ask the database nothing.
pub fn making<C, M>(makers: M) -> Router
where
    C: PoolMaker + 'static,
    M: Fn(&OrganisationId) -> C + Clone + Send + Sync + 'static,
{
    endpoint(
        POOL_AT,
        |_| "make",
        unread,
        move |asked, named, request| ended(asked.clone(), made(asked, named, request, makers)),
    )
}

/// Makes the pool that a path names, by the second of its two texts, as the body of `request` writes it, on what `makers` gives for the organisation, which the first names, and returns the answer to what was `asked`.
async fn made<C: PoolMaker>(
    asked: Asked,
    (organisation, pool): Named,
    request: Request,
    makers: impl Fn(&OrganisationId) -> C,
) -> Result<Response, Stop> {
    let (head, sent) = request.into_parts();
    let token = laptop_token_at(&organisation, shown(&head.headers)).map_err(unsigned)?;
    let pool: Id = pool.parse().map_err(|refusal| {
        let fix = "Name the pool in the address by an id of its own, of lower-case letters, digits and hyphens.";
        Stop::of(refusal, fix)
    })?;
    let maker = makers(token.organisation());
    let actor = maker.maker_of(&token).await;
    let actor = actor
        .map_err(|failure| unlooked(&failure))?
        .map_err(unsigned)?;
    makes(&head.headers)?;
    query(head.uri.query(), [], |wrong| {
        let message = format!("The query {wrong}: it reads none, so no pool was made.");
        let fix = "Send the request with no query, and it makes the pool: nothing tells yet what a making would do, and makes none.";
        Stop::new(Code::BadRequest, &message, fix)
    })?;
    let body = json(&asked, &body(&head.headers, sent, LIMIT).await?, FIELDS)?;
    let Write { spec } = Write::<PoolSpec>::read(&pool, &body).map_err(|refusal| {
        let fix = "Mend each place that `details` names, as the contract `contracts/pools.json` states it, and send the whole again.";
        Stop::of(*refusal, fix)
    })?;
    match maker.make(actor, &pool, spec).await {
        Ok(MakingAsked::Made(made)) => answered(&asked, made),
        Ok(MakingAsked::Kept) => Err(Stop::new(
            Code::AlreadyExists,
            "The organisation has a pool of this id already, which stays as it is, and its token with it.",
            "Make the pool under an id that no pool of the organisation has. The token of the one that is there was shown as it was made, and no endpoint shows it again.",
        )),
        Ok(MakingAsked::NotPermitted(refusal)) => Err(Stop::of(
            *refusal,
            "Leave it to whoever holds `admin` at the organisation: their laptop's token makes its first pool, and no later one. A later pool is made by a person who is signed in as themselves, and no endpoint takes such a sign-in yet.",
        )),
        Err(failure) => Err(unmade(&failure)),
    }
}

/// The refusal of a request that signs nobody in, for the reason `none`, in access's words, with a fix for whoever makes a pool.
fn unsigned(none: NoBearer) -> Stop {
    let fix = match none {
        NoBearer::Unknown => {
            "Send the request with a live laptop's token of the organisation, whose text begins with `fo_laptop_`: a pool's token makes no pool, and nor does an automation's."
        }
        NoBearer::Elsewhere => ELSEWHERE,
        NoBearer::Ended => "Send the request with a laptop's token that has not ended.",
    };
    Stop::of(none.refusal(), fix)
}

/// The refusal of a making that failed as `failure`: one that may pass says what the pool's maker does where the pool was kept and its answer lost, since no endpoint shows a token twice.
fn unmade(failure: &Failure) -> Stop {
    if !failure.may_pass() {
        return bug(failure.code());
    }
    Stop::new(
        Code::Busy,
        "The store did not answer in time, or the connection to it went, so the pool may have been made, or not.",
        "Send the same request again once the store answers. A refusal `not_permitted`, with `missing` as `ceiling` in its `details`, then says that the organisation has a pool. Where nobody else made one, this request did, and its token was shown to nobody: tell whoever runs this program, since no request gives a pool another token yet.",
    )
}
