// SPDX-License-Identifier: Apache-2.0
//! Where a person's browser begins to sign in: a request to sign in is asked of the organisation that they name, and the browser is sent to the issuer with it, or, for a page that shows the code of their invitation, the page is told where to go. Whether there is such an organisation is in neither answer.

use std::sync::Arc;

use access_application::{Browsers, Draws, InvitationCode, Issuer, Secret, SignInAddress};
use access_domain::sign_in;
use axum::extract::Request;
use axum::http::header::SET_COOKIE;
use axum::response::Response;
use firstorder_http::{
    Asked, Cookie, Named, PublicAddress, Stop, answered, body, from_our_page, query,
};
use serde::{Deserialize, Serialize};
use wire::Code;
use wire::access::OrganisationId;

use crate::told::{sent_to, turned_away};
use crate::why::NotBegun;
use crate::{Draw, Parts};

/// The most bytes that a page's request to begin holds: an organisation's id and a code are far fewer.
const LIMIT: usize = 1_024;

/// What a page sends for a person who shows a code: that of their invitation, or, at `up`, that of its opening. It has no `Debug`, since the code is a secret.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Shown {
    /// The organisation's id, as the person wrote it.
    pub(crate) organisation: String,
    /// The code, as the person wrote it.
    pub(crate) code: String,
}

/// Returns what `request` sends for a person who shows a code, where it comes from a page of the program's own, at `public`.
///
/// # Errors
///
/// `bad_request` where it does not come from such a page, or its body is not what a page sends.
pub(crate) async fn shown(public: &PublicAddress, request: Request) -> Result<Shown, Stop> {
    let (head, sent) = request.into_parts();
    from_our_page(&head.headers, public)?;
    let sent = body(&head.headers, sent, LIMIT).await?;
    // What the reader of JSON says of a body may hold a word of it, and so the code: it is told to nobody.
    serde_json::from_slice(&sent).map_err(|_| misread())
}

/// What a page is answered.
#[derive(Serialize)]
struct Begun<'a> {
    /// The address at the issuer that the page has the browser go to.
    address: &'a str,
}

/// Begins to sign in, for a browser that goes here, to the organisation that the query names as `org`, and sends it to the issuer; or, where that cannot be, to the app's page of signing in.
///
/// # Errors
///
/// `bad_request` where the query is not one `org` alone, which no person can mend at that page.
pub(crate) async fn begun<I, B, M>(
    parts: Arc<Parts<I, M>>,
    request: Request,
) -> Result<Response, Stop>
where
    I: Issuer,
    B: Browsers,
    M: Fn(&OrganisationId) -> B + Send + Sync,
{
    let mut given = None;
    let whole = |value: &str| Some(value.to_owned());
    let names = [Named::new("org", "text", whole, &mut given)];
    query(request.uri().query(), names, misnamed)?;
    let organisation = given.ok_or_else(|| misnamed("holds no `org`"))?;
    let organisation: Option<OrganisationId> = organisation.parse().ok();
    let begun = match &organisation {
        Some(organisation) => begins(&parts, organisation, None).await,
        None => Err(NotBegun::NoId),
    };
    match begun {
        Ok((address, secret)) => {
            let cookie = Cookie::REQUEST.given(secret.written(), sign_in::Request::LASTS)?;
            let mut answer = sent_to(address.written())?;
            answer.headers_mut().append(SET_COOKIE, cookie);
            Ok(answer)
        }
        Err(why) => turned_away(why.case(), organisation.as_ref()),
    }
}

/// Begins to sign in, for a page of the app that calls here with an organisation's id and the code of an invitation, and answers what was `asked` with the address at the issuer to go to.
///
/// # Errors
///
/// `bad_request` where the request does not come from a page of the program's own, or its body is not what a page sends; and what [`NotBegun::stop`] says where the sign-in did not begin.
pub(crate) async fn begun_by_code<I, B, M>(
    parts: Arc<Parts<I, M>>,
    asked: Asked,
    request: Request,
) -> Result<Response, Stop>
where
    I: Issuer,
    B: Browsers,
    M: Fn(&OrganisationId) -> B + Send + Sync,
{
    let Shown { organisation, code } = shown(&parts.signs_in.public, request).await?;
    let organisation: Option<OrganisationId> = organisation.parse().ok();
    let begun = match (&organisation, InvitationCode::read(&code)) {
        (None, _) => Err(NotBegun::NoId),
        (Some(_), Err(_)) => Err(NotBegun::NoCode),
        (Some(organisation), Ok(code)) => begins(&parts, organisation, Some(&code)).await,
    };
    let (address, secret) = begun.map_err(|why| why.stop(organisation.as_ref()))?;
    let cookie = Cookie::REQUEST.given(secret.written(), sign_in::Request::LASTS)?;
    let address = address.written();
    let mut answer = answered(&asked, Begun { address })?;
    answer.headers_mut().append(SET_COOKIE, cookie);
    Ok(answer)
}

/// Asks to sign in to `organisation`, for a person who showed `invitation`, where they showed one, and returns the address at the issuer that their browser goes to, with the secret that it keeps. The request is kept before the issuer is asked anything, and no unit of the store is held while it is.
///
/// # Errors
///
/// The case of [`NotBegun`] that holds: that there is no such organisation is none of them.
async fn begins<I, B, M>(
    parts: &Parts<I, M>,
    organisation: &OrganisationId,
    invitation: Option<&InvitationCode>,
) -> Result<(SignInAddress, Secret), NotBegun>
where
    I: Issuer,
    B: Browsers,
    M: Fn(&OrganisationId) -> B + Send + Sync,
{
    let draws = drawn(parts.draw).ok_or(NotBegun::NotDrawn)?;
    let browsers = (parts.browsers)(organisation);
    let asked = browsers.ask(organisation, invitation, &draws).await;
    let asked = asked.map_err(NotBegun::Store)?;
    let address = parts.signs_in.issuer.begin(&asked).await;
    Ok((address.map_err(NotBegun::Away)?, asked.secret))
}

/// Returns the random bytes of one request to sign in, which `draw` draws; none where it draws none.
fn drawn(draw: Draw) -> Option<Draws> {
    Some(Draws {
        state: draw()?,
        secret: draw()?,
        nonce: draw()?,
        verifier: draw()?,
    })
}

/// The refusal of a request to begin whose query does `what` wrong.
fn misnamed(what: &str) -> Stop {
    Stop::new(
        Code::BadRequest,
        &format!("The query {what}."),
        "Give the id of the organisation to sign in to, once, as `org`, and nothing beside it.",
    )
}

/// The refusal of a request to begin whose body is not what a page sends.
fn misread() -> Stop {
    Stop::new(
        Code::BadRequest,
        "The body is not what this endpoint takes.",
        "Send one object of JSON, with the organisation's id as `organisation`, the code that the person shows as `code`, each a text, and nothing beside them.",
    )
}
