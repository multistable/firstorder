// SPDX-License-Identifier: Apache-2.0
//! The endpoint that makes a pool, for a person at a page or through their laptop's token, and answers it with the pool's own token, once.
//!
//! A request is read in the one order that `firstorder_http` states for every endpoint that a credential opens. It takes the sign-in of a person's browser, or a laptop's token, and no other; its path's pool must read as an id, the one that its maker chose; once whose the credential is was read, the request must say that it makes a pool, and hold no query; and then its body is read, and the pool is made, where its maker may make one. So nothing of the body is read of a caller who is nobody here, and whoever may not make a pool is never told whether the organisation has one of that id.

use axum::Router;
use axum::extract::Request;
use axum::response::Response;
use firstorder_http::{
    AGAIN, Asked, ELSEWHERE, PublicAddress, Stop, answered, body, ended, endpoint, makes, query,
    whose,
};
use flow_application::{
    MakingAsked, NoBearer, NoSignIn, PoolMaker, Unmade, laptop_token_at, sign_in_at,
};
use wire::Code;
use wire::access::OrganisationId;
use wire::endpoints::{LIMIT, POOL_AT};
use wire::object::{Id, PoolSpec, Write};

use crate::Named;
use crate::http::{WHOSE_TOKEN, failing, json, unlooked, unread};

/// What to do about a body that is not the making of a pool.
const FIELDS: &str = "Send the pool's `spec` as JSON, `{}` for a pool of one slot of each kind, as the contract `contracts/pools.json` states it.";

/// Returns the endpoint that makes a pool alone, with no answer of its own to any other path. `makers` gives what makes one organisation's pools: each request asks it once at most, for the organisation that its path names, and drops what it gave as it ends, so giving it must ask the database nothing. `public` is the address at which people's browsers reach the program, or none where nobody signs in to it from one, and then a browser's sign-in makes no pool.
pub fn making<C, M>(makers: M, public: Option<PublicAddress>) -> Router
where
    C: PoolMaker + 'static,
    M: Fn(&OrganisationId) -> C + Clone + Send + Sync + 'static,
{
    endpoint(
        POOL_AT,
        |_| "make",
        unread,
        move |asked, named, request| {
            let made = made(asked.clone(), named, request, makers, public);
            ended(asked, made)
        },
    )
}

/// Makes the pool that a path names, by the second of its two texts, as the body of `request` writes it, on what `makers` gives for the organisation, which the first names, and returns the answer to what was `asked`. `public` is as [`making`] says.
async fn made<C: PoolMaker>(
    asked: Asked,
    (organisation, pool): Named,
    request: Request,
    makers: impl Fn(&OrganisationId) -> C,
    public: Option<PublicAddress>,
) -> Result<Response, Stop> {
    let (head, sent) = request.into_parts();
    let (org, makers) = (organisation.as_str(), &makers);
    let named = || {
        pool.parse::<Id>().map_err(|refusal| {
            let fix = "Name the pool in the address by an id of its own, of lower-case letters, digits and hyphens.";
            Stop::of(refusal, fix)
        })
    };
    let (maker, by, pool) = whose(
        &head.headers,
        public.as_ref(),
        |held| sign_in_at(org, held),
        |(organisation, secret)| async move {
            let pool = named()?;
            let maker = makers(&organisation);
            let by = maker.maker_at_a_page(&secret).await;
            let by = by.map_err(|failure| unlooked(&failure, WHOSE_BROWSER))?;
            Ok(by.map(|by| (maker, by, pool)))
        },
        NoSignIn::refusal,
        |text| async move {
            let token = laptop_token_at(org, Some(text)).map_err(unsigned)?;
            let pool = named()?;
            let maker = makers(token.organisation());
            let by = maker.maker_of(&token).await;
            let by = by.map_err(|failure| unlooked(&failure, WHOSE_TOKEN))?;
            Ok::<_, Stop>((maker, by.map_err(unsigned)?, pool))
        },
        (NoBearer::Unknown.refusal(), NO_LAPTOP),
    )
    .await?;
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
    match maker.make(by, &pool, spec).await {
        Ok(MakingAsked::Made(made)) => answered(&asked, made),
        Ok(MakingAsked::Kept) => Err(Stop::new(
            Code::AlreadyExists,
            "The organisation has a pool of this id already, which stays as it is, and its token with it.",
            "Make the pool under an id that no pool of the organisation has. The token of the one that is there was shown as it was made, and no endpoint shows it again.",
        )),
        Ok(MakingAsked::NotPermitted(refusal)) => Err(Stop::of(
            *refusal,
            "Leave it to whoever holds `admin` at the organisation: their laptop's token makes its first pool, and no later one. A person makes each later pool signed in from a browser: at a program that is told of an issuer, or at `up`, by the address that it says at their terminal.",
        )),
        Err(why) => Err(unmade(&why)),
    }
}

/// What a store that did not answer had to say of a browser's sign-in.
const WHOSE_BROWSER: &str = "whom the browser is signed in as";

/// What to do about a request that shows no laptop's token that the program keeps.
const NO_LAPTOP: &str = "Send the request with a live laptop's token of the organisation, whose text begins with `fo_laptop_`: a pool's token makes no pool, and nor does an automation's.";

/// The refusal of a request whose token signs nobody in, for the reason `none`, in access's words, with a fix for whoever makes a pool.
fn unsigned(none: NoBearer) -> Stop {
    let fix = match none {
        NoBearer::Unknown => NO_LAPTOP,
        NoBearer::Elsewhere => ELSEWHERE,
        NoBearer::Ended => "Send the request with a laptop's token that has not ended.",
    };
    Stop::of(none.refusal(), fix)
}

/// The refusal of a making that made no pool, or is not known to have made one, for the reason `why`. One whose answer was lost is `answer_lost`, and not `busy`, since no endpoint shows a token twice: where the pool was kept, the same request is refused, and its maker is told what that then means. One that failed before kept nothing, and may be sent again where its failure may pass.
fn unmade(why: &Unmade) -> Stop {
    match why {
        Unmade::Unknown => Stop::new(
            Code::AnswerLost,
            "The making of the pool was sent to the store, and its answer was lost: the pool and its token may both have been kept, or neither, and which it was is not known.",
            "Send the same request again once the store answers. A refusal `already_exists`, or `not_permitted` with `missing` as `ceiling` in its `details`, then says that the organisation has a pool. Where nobody else made one, this request did, and its token was shown to nobody: tell whoever runs the server, since no request gives a pool another token yet.",
        ),
        Unmade::Failed(failure) => {
            let busy = Stop::new(
                Code::Busy,
                "The store did not answer in time, or the connection to it went, before the pool was kept, so nothing was kept.",
                AGAIN,
            );
            failing(failure, busy)
        }
    }
}
