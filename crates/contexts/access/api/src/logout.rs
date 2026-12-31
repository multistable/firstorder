// SPDX-License-Identifier: Apache-2.0
//! Where a page of the app signs its browser out: the sign-in that the cookie names ends here and at once, and the browser keeps the cookie no more. No other sign-in of the person's ends, nor theirs at the issuer.

use std::sync::Arc;

use access_application::{Browsers, SignInSecret};
use axum::extract::Request;
use axum::http::header::SET_COOKIE;
use axum::response::Response;
use firstorder_http::{Asked, Cookie, Stop, answered, from_our_page};
use serde::Serialize;
use wire::access::OrganisationId;

use crate::told::not_signed_out;
use crate::{LOGOUT_AT, Parts};

/// What a page is answered whose browser is signed out: there is nothing to say of it.
#[derive(Serialize)]
struct SignedOut {}

/// Signs out the browser of `request`. One that is signed in as nobody, or shows a cookie that is no sign-in's, is signed out already, and is answered as one that was not.
///
/// # Errors
///
/// `bad_request` where the request does not come from a page of the program's own; and what [`not_signed_out`] says where the store failed, and then the browser keeps its cookie, since the sign-in may stand.
pub(crate) async fn signed_out<I, B, M>(
    parts: Arc<Parts<I, M>>,
    request: Request,
) -> Result<Response, Stop>
where
    I: Send + Sync,
    B: Browsers,
    M: Fn(&OrganisationId) -> B + Send + Sync,
{
    let asked = Asked::new(&LOGOUT_AT.to_string(), LOGOUT_AT, request.uri());
    from_our_page(request.headers(), &parts.signs_in.public)?;
    let shown = Cookie::SignIn.shown(request.headers());
    let held = shown.and_then(|text| SignInSecret::read_beside(text).ok());
    if let Some((organisation, secret)) = held {
        let ended = (parts.browsers)(&organisation).sign_out(&secret).await;
        ended.map_err(|failure| not_signed_out(&failure))?;
    }
    let mut answer = answered(&asked, SignedOut {})?;
    let gone = Cookie::SignIn.taken_back()?;
    answer.headers_mut().append(SET_COOKIE, gone);
    Ok(answer)
}
