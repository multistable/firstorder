// SPDX-License-Identifier: Apache-2.0
//! The endpoint that says how an organisation stands, for whoever may read its boards, at a page or through a laptop's token.
//!
//! A request is read in the one order that `firstorder_http` states for every endpoint that a credential opens: the credential by its text, then whose it is, and then that the request holds no query. Whether whoever asks may be told is judged last, by access's check, and an automation, whose token opens the endpoint as it opens each read, is refused there. It keeps nothing, so a request whose caller has gone is given up.

use axum::Router;
use axum::extract::Request;
use axum::http::{Method, Uri};
use axum::response::Response;
use firstorder_http::{
    Asked, NOT_SIGNED_IN, PublicAddress, Stop, answered, ended, endpoint, judged, query, whose,
};
use flow_application::{NoBearer, NoSignIn, OrganisationCalls, sign_in_at, token_at};
use wire::access::OrganisationId;
use wire::endpoints::STATE_AT;
use wire::{Code, Refusal};

use crate::fixes::{BUSY, of_state};
use crate::http::failing;

/// Returns the endpoint that says how an organisation stands alone, with no answer of its own to any other path. `calls` gives what is asked of one organisation: each request asks it once at most, for the organisation that its path and its credential both name, and drops what it gave as it ends, so giving it must ask the database nothing. `public` is the address at which people's browsers reach the program, or none where nobody signs in to it from one, and then a browser's sign-in reads nothing.
pub fn state_endpoint<C, M>(calls: M, public: Option<PublicAddress>) -> Router
where
    C: OrganisationCalls + 'static,
    M: Fn(&OrganisationId) -> C + Clone + Send + Sync + 'static,
{
    endpoint(STATE_AT, unread, move |asked, named, request| {
        let told = told(asked.clone(), named, request, calls, public);
        ended(asked, told)
    })
}

/// Answers a request of `method` to `uri`, whose path the endpoint holds, and whose `{org}` is no text once its percent-encoding is read: `bad_request`, before anything else is read.
fn unread(method: &Method, uri: &Uri) -> Response {
    firstorder_http::unread(
        method,
        uri,
        "an `{org}`",
        &format!("Name the organisation by its id, as `{STATE_AT}` takes it."),
    )
}

/// Says how the organisation stands that a path names, as `organisation`, on what `calls` gives for it, and returns the answer to what was `asked`. `public` is as [`state_endpoint`] says.
async fn told<C: OrganisationCalls>(
    asked: Asked,
    organisation: String,
    request: Request,
    calls: impl Fn(&OrganisationId) -> C,
    public: Option<PublicAddress>,
) -> Result<Response, Stop> {
    let (head, _) = request.into_parts();
    let (org, calls) = (organisation.as_str(), &calls);
    let opened_by = asked.opened_by();
    let (calls, reader) = whose(
        &head.headers,
        public.as_ref(),
        |held| sign_in_at(org, held),
        |(organisation, secret)| async move {
            let calls = calls(&organisation);
            let reader = calls.member_at_a_page(&secret).await.map_err(fixed)?;
            Ok(reader.map(|reader| (calls, reader)))
        },
        NoSignIn::refusal,
        |text| async move {
            let token = token_at(org, Some(text), opened_by);
            let token = token.map_err(|none| fixed(Box::new(none.refusal())))?;
            let calls = calls(token.organisation());
            let reader = calls.member_of(&token).await.map_err(fixed)?;
            Ok::<_, Stop>((calls, reader))
        },
        (NoBearer::Unknown.refusal(), NOT_SIGNED_IN),
    )
    .await?;
    query(head.uri.query(), [], |wrong| {
        let message = format!("The query {wrong}: this read takes none.");
        Stop::new(
            Code::BadRequest,
            &message,
            "Send the request with no query.",
        )
    })?;
    let state = calls.state(reader).await;
    let state = state.map_err(|failure| failing(&failure, busy()))?;
    answered(&asked, state.map_err(fixed)?)
}

/// The refusal of a read by whoever may be told how the organisation stands, and of which a store did not say it.
fn busy() -> Stop {
    Stop::new(
        Code::Busy,
        "The store was busy, or its connection went, before how the organisation stands was read. Ask for it again.",
        BUSY,
    )
}

/// Returns `refusal`, which a use case gave, with what its code says to do about it, as [`judged`] answers it.
fn fixed(refusal: Box<Refusal>) -> Stop {
    judged(*refusal, of_state)
}
