// SPDX-License-Identifier: Apache-2.0
//! The flow's endpoints over HTTP: the making of a pool, by [`making`], the four calls that a pool's runner (of a pool) makes, by [`endpoints`], the four of a turn host, which reads its card, sends the board's commands for its turn, reports how its turn goes and says how its attempt ended, by [`turn_endpoints`], the one that says why a card waits, by [`card_endpoints`], and the one that says how an organisation stands, by [`state_endpoint`], mounted where `wire::endpoints` gives their addresses.
//!
//! Each endpoint is one organisation's, the one that its path names as `{org}`, and answers on calls made for that organisation and for that request alone. A request is read in the one order that `firstorder_http` states for every endpoint that a credential opens, and answered as it says. What a making reads in that order is in the file `make`, what a turn host's request does in the file `turns`, what a read of why a card waits does in the file `why`, and what a read of how an organisation stands does in the file `state`. A call takes a pool's token, or, of a pool that is kept with an issuer and a subject, a token that this issuer signed for it, and no other; its path's pool must read as an id, and be the one that the token is of; and then its body is read, and the call is made. So nothing of the body is read of a caller that is not the pool's own, and a pool that is another's is answered as one that is not there. Each refusal has a fix for whoever runs the pool's runner (of a pool); that of a read of a card, or of how an organisation stands, by its code, is in the file `fixes`.
//!
//! A request's work ends with its caller: a pool whose maker has gone before it is kept is not made. So a `claim` that waits is judged no more once its runner (of a pool) gave it up; and a call that is cut as it is kept is kept whole or not at all, as one whose answer was lost; and so is what a turn host tells. A command that a turn sends is the one work that goes on to its end, as a person's does.
//!
//! Nothing here writes a line to either stream: the one line of a call that the program failed is `firstorder_http`'s, and no body is printed, at any level.

mod fixes;
mod http;
mod make;
mod state;
mod turns;
mod why;

use axum::Router;
use axum::extract::Request;
use axum::response::Response;
use firstorder_http::{Asked, PublicAddress, Stop, body, ended, endpoint, shown};
use flow_application::{NoBearer, PoolCalls, Proving, Token, has_signed_form, token_at};
use wire::access::OrganisationId;
use wire::endpoints::{Address, CLAIM_AT, LIMIT, REGISTER_AT, RETIRE_AT, RETURN_AT};
use wire::flow::{ClaimCall, RegisterCall, RetireCall, ReturnCall};
use wire::object::Id;

use crate::http::{
    WHOSE_TOKEN, away, bounded, failed, no_pool, read, said, unlooked, unproven, unread,
};

pub use make::making;
pub use state::state_endpoint;
pub use turns::{turn_endpoints, turns_fix};
pub use why::card_endpoints;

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

/// The texts by which a path names an organisation, and a pool or a card of its.
type Named = (String, String);

/// What opened a call: the calls of its organisation's pools, its pool, and the pool's token that it showed; none where the pool's issuer vouched for it.
type Entered<C> = (C, Id, Option<Token>);

/// Returns the four endpoints alone, with no answer of their own to any other path. `calls` gives the calls of one organisation's pools: each request asks it once at most, for the organisation that its path names, and drops what it gave as it ends, so giving them must ask the database nothing. `public` is the address at which people's browsers reach the program, or none where nobody signs in to it from one: no browser's sign-in opens a call, and a request that shows one beside a token is refused here as everywhere.
pub fn endpoints<C, M>(calls: M, public: Option<PublicAddress>) -> Router
where
    C: PoolCalls + 'static,
    M: Fn(&OrganisationId) -> C + Clone + Send + Sync + 'static,
{
    let given = (calls, public);
    Call::ALL.into_iter().fold(Router::new(), |router, call| {
        let (calls, public) = given.clone();
        router.merge(endpoint(
            call.address(),
            unread,
            move |asked, named, request| {
                let taken = taken(call, asked.clone(), named, request, calls, public);
                ended(asked, taken)
            },
        ))
    })
}

/// Takes `request`, which makes `call` of the pool that its path names, by `named`, on what `calls` gives for its organisation, and returns the answer to what was `asked`. `public` is as [`endpoints`] says.
async fn taken<C: PoolCalls>(
    call: Call,
    asked: Asked,
    named: Named,
    request: Request,
    calls: impl Fn(&OrganisationId) -> C,
    public: Option<PublicAddress>,
) -> Result<Response, Stop> {
    let (head, sent) = request.into_parts();
    let shown = shown(&head.headers, public.as_ref())?.token();
    let (calls, pool, token) = entered(&asked, &named, shown, calls).await?;
    let body = body(&head.headers, sent, LIMIT).await?;
    match call {
        Call::Register => {
            let register: RegisterCall = read(&asked, &body)?;
            bounded(&register.runner)?;
            said(&asked, calls.register(&pool, register).await)
        }
        Call::Claim => {
            let claim: ClaimCall = read(&asked, &body)?;
            bounded(&claim.runner)?;
            let claimed = calls.claim(&pool, token.as_ref(), &claim).await;
            let claimed = claimed.map_err(|failure| failed(&failure))?;
            said(&asked, Ok(claimed.map_err(unproven)?))
        }
        Call::Return => {
            let back: ReturnCall = read(&asked, &body)?;
            bounded(&back.runner)?;
            said(&asked, calls.take_return(&pool, &back).await)
        }
        Call::Retire => {
            let retire: RetireCall = read(&asked, &body)?;
            bounded(&retire.runner)?;
            said(&asked, calls.retire(&pool, &retire).await)
        }
    }
}

/// Returns the calls that `calls` gives for the organisation that a path names, by the first of `named`, the pool of its that the path names, by the second, and its token, once the token that the request shows, as `shown`, is that pool's own, and of a type that opens the endpoint that was `asked`. A text that is no pool's token is one that the pool's issuer signed, or none, as [`vouched`] says.
///
/// # Errors
///
/// What [`unproven`] refuses, where it is no live token of a pool of that organisation, nor one that proves the pool; `no_pool` where the path's pool is no id, or is not the token's; [`away`] where the pool's issuer is; and what [`unlooked`] refuses, where the token could not be looked up.
async fn entered<C: PoolCalls>(
    asked: &Asked,
    named: &Named,
    shown: Option<&str>,
    calls: impl Fn(&OrganisationId) -> C,
) -> Result<Entered<C>, Stop> {
    let (organisation, pool) = named;
    let token = match token_at(organisation, shown, asked.opened_by()) {
        Ok(token) => token,
        Err(NoBearer::Unknown) => return vouched(named, shown, calls).await,
        Err(why @ (NoBearer::Elsewhere | NoBearer::Ended(_))) => return Err(unproven(why)),
    };
    let pool: Id = pool.parse().map_err(|_| no_pool())?;
    let calls = calls(token.organisation());
    let own = calls
        .pool_of(&token)
        .await
        .map_err(|failure| unlooked(&failure, WHOSE_TOKEN))?;
    if own.map_err(unproven)? != pool {
        return Err(no_pool());
    }
    Ok((calls, pool, Some(token)))
}

/// Returns the calls and the pool that `named` names, as [`entered`] does, once the text that the request shows, as `shown`, which is no token of ours, is one by which that pool's issuer vouches for its runner (of a pool). Only a text of the form of such a token is judged, and only where the path names an organisation and a pool each by an id, so that no other asks the store.
///
/// # Errors
///
/// What [`unproven`] refuses of a text that is no token of ours, whichever of all of that fails, so that nobody learns from it which pools there are; [`away`] where the pool's issuer is; and what [`unlooked`] refuses, where the pool could not be read.
async fn vouched<C: PoolCalls>(
    (organisation, pool): &Named,
    shown: Option<&str>,
    calls: impl Fn(&OrganisationId) -> C,
) -> Result<Entered<C>, Stop> {
    let unknown = || unproven(NoBearer::Unknown);
    let shown = shown.filter(|shown| has_signed_form(shown));
    let shown = shown.ok_or_else(unknown)?;
    let organisation: OrganisationId = organisation.parse().map_err(|_| unknown())?;
    let pool: Id = pool.parse().map_err(|_| unknown())?;
    let calls = calls(&organisation);
    let proving = calls
        .proven(&pool, shown)
        .await
        .map_err(|failure| unlooked(&failure, WHOSE_TOKEN))?;
    match proving {
        Proving::Proven => Ok((calls, pool, None)),
        Proving::Refused => Err(unknown()),
        Proving::Away => Err(away()),
    }
}
