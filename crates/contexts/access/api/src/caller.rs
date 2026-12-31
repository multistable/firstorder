// SPDX-License-Identifier: Apache-2.0
//! The endpoint at which a caller asks who they are, by the one credential that they show: it reads the credential, and has access's use case answer for the organisation that the credential's own text names. It reads nothing else of the request, so nothing that a request writes beside its credential names an organisation or a person here.

use std::sync::Arc;

use access_application::{
    Callers, Failure, Names, NoBearer, NoSignIn, TokenType, caller_by_sign_in, caller_by_token,
    own_sign_in, own_token,
};
use axum::Router;
use axum::extract::Request;
use axum::http::HeaderMap;
use axum::response::Response;
use firstorder_http::{
    Asked, ELSEWHERE, NOT_SIGNED_IN, PublicAddress, Shown, Stop, TOKEN_ENDED, answered, bug,
    endpoint, not_looked_up, shown, shows_nothing, signed_in_as_nobody, whole,
};
use wire::access::OrganisationId;
use wire::endpoints::CALLER_AT;

use crate::told::Told;
use crate::unread;
use crate::why::store;

/// The types of token that open the endpoint.
const TAKES: [TokenType; 2] = [TokenType::Laptop, TokenType::Automation];

/// What the endpoint reads of one organisation.
pub struct CallersOwn<S, N> {
    /// Access's store of it.
    pub access: S,
    /// What its policy in force calls it and its people.
    pub names: N,
}

/// Returns the endpoint at which a caller asks who they are, [`CALLER_AT`], and no answer to any other path or method, which is for whoever mounts it to give. `own` gives what it reads of one organisation: each request asks it once at most, for the organisation that its credential names, which there may be none of, and drops what it was given as it ends, so giving it must ask the database nothing. `public` is the address at which people's browsers reach the program; none where nobody signs in to it from one, and then a token alone opens it.
pub fn caller<S, N, M>(own: M, public: Option<PublicAddress>) -> Router
where
    S: Callers + 'static,
    N: Names + 'static,
    M: Fn(&OrganisationId) -> CallersOwn<S, N> + Send + Sync + 'static,
{
    let parts = Arc::new((own, public));
    let work = move |asked: Asked, (): (), request: Request| {
        let headers = request.into_parts().0.headers;
        let working = asked.clone();
        whole(asked, async move {
            let (own, public) = &*parts;
            told(own, public.as_ref(), &working, &headers).await
        })
    };
    endpoint(CALLER_AT, |(): &()| "caller", unread, work)
}

/// Returns the answer to what was `asked`: who calls, by the one credential that `headers` show.
///
/// # Errors
///
/// `bad_request` where `headers` show two credentials, or a browser's in a request that does not come from a page of the program's own; `not_signed_in` where they show none, one that is not taken here, as a pool's or a turn's, or one that is live nowhere; `token_ended` where they show a token of ours that has ended; `busy` or `bug` where a store failed.
async fn told<S: Callers, N: Names>(
    own: &impl Fn(&OrganisationId) -> CallersOwn<S, N>,
    public: Option<&PublicAddress>,
    asked: &Asked,
    headers: &HeaderMap,
) -> Result<Response, Stop> {
    let caller = match shown(headers, public)? {
        Shown::Token(text) => {
            let token = own_token(Some(text), &TAKES).map_err(no_bearer)?;
            let CallersOwn { access, names } = own(token.organisation());
            let told = caller_by_token(&access, &names, &token).await;
            told.map_err(|failure| not_told(&failure))?
                .map_err(no_bearer)?
        }
        Shown::SignIn(browser) => {
            let (organisation, secret) = own_sign_in(browser.held()?).map_err(nobody)?;
            let CallersOwn { access, names } = own(&organisation);
            let told = caller_by_sign_in(&access, &names, &organisation, &secret).await;
            told.map_err(|failure| not_told(&failure))?
                .map_err(nobody)?
        }
        Shown::Nothing => {
            let refusal = NoBearer::Unknown.refusal();
            return Err(shows_nothing(refusal, NOT_SIGNED_IN, public));
        }
    };
    answered(asked, caller)
}

/// Returns the refusal of a token that signs nobody in, for the reason `why`, with what every endpoint that takes the same types of token says to do about it.
fn no_bearer(why: NoBearer) -> Stop {
    let fix = match why {
        NoBearer::Unknown => NOT_SIGNED_IN,
        NoBearer::Elsewhere => ELSEWHERE,
        NoBearer::Ended => TOKEN_ENDED,
    };
    Stop::of(why.refusal(), fix)
}

/// Returns the refusal of a browser that is signed in as nobody, for the reason `why`.
fn nobody(why: NoSignIn) -> Stop {
    signed_in_as_nobody(why.refusal())
}

/// Returns the refusal of a request that a store failed as `failure`, access's or the one that keeps the policy: the same request may be made again where the failure may pass, and any other is told by its word alone.
fn not_told(failure: &Failure) -> Stop {
    let case = store(failure);
    match case.told {
        Told::Busy => not_looked_up("who calls"),
        Told::NotSignedIn | Told::Away | Told::AwayUntilMended | Told::Bug => bug(case.word),
    }
}
