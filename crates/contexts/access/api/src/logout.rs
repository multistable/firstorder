// SPDX-License-Identifier: Apache-2.0
//! Where a page of the app signs its browser out: the sign-in that the cookie names ends here and at once, and the browser keeps the cookie no more. No other sign-in of the person's ends, nor theirs at the issuer.

use access_application::{Browsers, SignInSecret};
use axum::extract::Request;
use axum::http::header::SET_COOKIE;
use axum::response::Response;
use firstorder_http::{Asked, PublicAddress, Stop, answered, from_our_page};
use serde::Serialize;
use wire::access::OrganisationId;

use crate::told::not_signed_out;

/// What a page is answered whose browser is signed out: there is nothing to say of it.
#[derive(Serialize)]
struct SignedOut {}

/// Signs out the browser of `request`, which reaches the program at `public`, on the browsers that `browsers` gives of the organisation that its cookie names, and answers what was `asked`. One that is signed in as nobody, or shows a cookie that is no sign-in's, is signed out already, and is answered as one that was not.
///
/// # Errors
///
/// `bad_request` where the request does not come from a page of the program's own; and what [`not_signed_out`] says where the store failed, and then the browser keeps its cookie, since the sign-in may stand.
pub(crate) async fn signed_out<B, M>(
    public: &PublicAddress,
    browsers: &M,
    asked: Asked,
    request: Request,
) -> Result<Response, Stop>
where
    B: Browsers,
    M: Fn(&OrganisationId) -> B + Send + Sync,
{
    from_our_page(request.headers(), public)?;
    let shown = public.sign_in().shown(request.headers());
    let held = shown.and_then(|text| SignInSecret::read_beside(text).ok());
    if let Some((organisation, secret)) = held {
        let ended = browsers(&organisation).sign_out(&secret).await;
        ended.map_err(|failure| not_signed_out(&failure))?;
    }
    let mut answer = answered(&asked, SignedOut {})?;
    let gone = public.sign_in().taken_back()?;
    answer.headers_mut().append(SET_COOKIE, gone);
    Ok(answer)
}
