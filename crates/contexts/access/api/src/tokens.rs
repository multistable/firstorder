// SPDX-License-Identifier: Apache-2.0
//! The endpoints of an organisation's tokens, for a person at a page or by their laptop's token, and for an automation: the list of the live ones, and the end of one by its id.
//!
//! A request is read in the one order that `firstorder_http` states for every endpoint that a credential opens, and neither of the two takes a body. No answer holds a token's text or its hash, and no refusal says back what a path named as a token, which may be a token's own text that was put there by mistake.

use std::sync::Arc;

use access_application::{
    EndAsked, NoBearer, NoSignIn, SignedIn, TokenCalls, sign_in_at, signed_in_as, signed_in_by,
    token_at,
};
use axum::Router;
use axum::extract::Request;
use axum::http::{HeaderMap, Method, Uri};
use axum::response::Response;
use firstorder_http::{
    Asked, NOT_SIGNED_IN, PublicAddress, Stop, addresses, answered, endpoint, listed,
    not_looked_up, query, whole, whose,
};
use wire::Code;
use wire::access::OrganisationId;
use wire::endpoints::{Address, TOKEN_AT, TOKENS_AT};

use crate::caller::{WHO, no_bearer, not_told};

/// What the two endpoints answer on.
struct Parts<M> {
    /// Gives what they ask of one organisation.
    calls: M,
    /// The address at which people's browsers reach the program; none where nobody signs in to it from one.
    public: Option<PublicAddress>,
}

/// Returns the two endpoints of the tokens alone, with no answer of their own to any other path or method. `calls` gives what they ask of one organisation: each request asks it once at most, for the organisation that its path names, and drops what it was given as it ends, so giving it must ask the database nothing. A browser's sign-in opens them where `public` is the address at which browsers reach the program.
pub fn tokens<C, M>(calls: M, public: Option<PublicAddress>) -> Router
where
    C: TokenCalls + 'static,
    M: Fn(&OrganisationId) -> C + Send + Sync + 'static,
{
    let parts = Arc::new(Parts { calls, public });
    let ending = Arc::clone(&parts);
    let list = move |asked: Asked, org: String, request: Request| {
        whole(asked.clone(), page(parts, asked, org, request))
    };
    let end = move |asked: Asked, named: (String, String), request: Request| {
        whole(asked.clone(), ended(ending, asked, named, request))
    };
    endpoint(TOKENS_AT, unread, list).merge(endpoint(TOKEN_AT, unread, end))
}

/// Returns the answer to what was `asked`, the list: the page that the query of `request` names of those live tokens of the organisation `org` that the caller may read.
async fn page<C: TokenCalls, M: Fn(&OrganisationId) -> C>(
    parts: Arc<Parts<M>>,
    asked: Asked,
    org: String,
    request: Request,
) -> Result<Response, Stop> {
    let head = request.into_parts().0;
    let (calls, by) = signed_in(&parts, &asked, &org, &head.headers).await?;
    let (after, limit) = listed(head.uri.query())?;
    let page = calls.list(by, after, limit).await.map_err(|failure| {
        let unsaid = "which tokens the organisation has";
        not_told(&failure, not_looked_up(unsaid))
    })?;
    answered(&asked, page)
}

/// Ends the token that a path names, by the second of its two texts, of the organisation that the first names, and returns the answer to what was `asked`.
async fn ended<C: TokenCalls, M: Fn(&OrganisationId) -> C>(
    parts: Arc<Parts<M>>,
    asked: Asked,
    (org, token): (String, String),
    request: Request,
) -> Result<Response, Stop> {
    let head = request.into_parts().0;
    let (calls, by) = signed_in(&parts, &asked, &org, &head.headers).await?;
    query(head.uri.query(), [], |wrong| {
        let message = format!("The query {wrong}: it reads none, so no token was ended.");
        let fix = "Send the request with no query, and it ends the token: nothing tells what an end would do, and ends none.";
        Stop::new(Code::BadRequest, &message, fix)
    })?;
    let ended = calls.end(by, &token).await.map_err(|failure| {
        let unsaid = Stop::new(
            Code::Busy,
            "The store did not say that the token was ended: it did not answer in time, the connection to it went, or a policy was kept meanwhile.",
            "Send the same request again: a token that was ended is answered as it stands, and one that was not is ended then; and where it was the one that you call by, the refusal `token_ended` says that it was ended.",
        );
        not_told(&failure, unsaid)
    })?;
    match ended {
        EndAsked::Ended(token) => answered(&asked, token),
        EndAsked::NotPermitted(refusal) => Err(Stop::of(
            *refusal,
            "End a token of your own, by its id as the list of the tokens gives it. Any other is ended by whoever holds `admin` at the organisation, signed in from a browser, or by an automation, and never by a laptop's token.",
        )),
        EndAsked::NotKept => Err(Stop::new(
            Code::NoObject,
            "The organisation keeps no token of the id that the address names.",
            "Name the token by its id, as the list of the tokens gives it, and never by its text.",
        )),
    }
}

/// Returns who calls, by the one credential that `headers` show, held to the organisation `org` of the request's path, with what the endpoints ask of that organisation.
async fn signed_in<C: TokenCalls, M: Fn(&OrganisationId) -> C>(
    Parts { calls, public }: &Parts<M>,
    asked: &Asked,
    org: &str,
    headers: &HeaderMap,
) -> Result<(C, SignedIn), Stop> {
    whose(
        headers,
        public.as_ref(),
        |held| sign_in_at(org, held),
        |(organisation, secret)| async move {
            let calls = calls(&organisation);
            let member = signed_in_as(calls.access(), &secret).await;
            let member = member.map_err(|failure| not_told(&failure, not_looked_up(WHO)))?;
            let by = member.map(SignedIn::Page).ok_or(NoSignIn::Gone);
            Ok(by.map(|by| (calls, by)))
        },
        NoSignIn::refusal,
        |text| async move {
            let token = token_at(org, Some(text), asked.opened_by()).map_err(no_bearer)?;
            let calls = calls(token.organisation());
            let by = signed_in_by(calls.access(), &token).await;
            let by = by.map_err(|failure| not_told(&failure, not_looked_up(WHO)))?;
            Ok((calls, by.map_err(no_bearer)?))
        },
        (NoBearer::Unknown.refusal(), NOT_SIGNED_IN),
    )
    .await
}

/// Answers a request of `method` to `uri` whose `{org}` or `{token}` is no text once its percent-encoding is read: `bad_request`, before anything else is read.
fn unread(method: &Method, uri: &Uri) -> Response {
    let rows = [TOKENS_AT, TOKEN_AT].into_iter().filter_map(Address::row);
    let fix = format!(
        "Name the organisation by its id, and the token by the id that the list of the tokens gives it, as {} take them.",
        addresses(rows)
    );
    firstorder_http::unread(method, uri, "an `{org}` or a `{token}`", &fix)
}
