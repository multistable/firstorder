// SPDX-License-Identifier: Apache-2.0
//! Where the issuer sends a person's browser back: the return is judged, the issuer is asked who the person is, and they are admitted, all by one use case, which answers a sign-in only once it is kept. Then alone is the browser given the cookie by which it is known as signed in.

use std::sync::Arc;

use access_application::{Browsers, Issuer, IssuerCode, RequestState, Return, Secret, returning};
use access_domain::sign_in::SignIn;
use axum::extract::Request;
use axum::http::HeaderMap;
use axum::http::header::SET_COOKIE;
use axum::response::Response;
use firstorder_http::{Cookie, Named, Stop, decoded, query_among};
use wire::access::OrganisationId;

use crate::told::{sent_to, turned_away};
use crate::why::NotBack;
use crate::{FIRST_PAGE, Parts};

/// What the query of a return holds, each where it reads.
#[derive(Default)]
struct Brought {
    /// The state of the request to sign in.
    state: Option<RequestState>,
    /// The issuer's code.
    code: Option<IssuerCode>,
    /// That the issuer says that it signed nobody in: what it says of it is read no further.
    error: Option<()>,
}

/// Signs in the person whose browser comes back here from the issuer, and sends it to the program's first page; or, where they are not signed in, to the app's page of signing in, with the organisation that the return's state names, where it names one.
///
/// # Errors
///
/// `bug` where an answer cannot be written.
pub(crate) async fn came_back<I, B, M>(
    parts: Arc<Parts<I, M>>,
    request: Request,
) -> Result<Response, Stop>
where
    I: Issuer,
    B: Browsers,
    M: Fn(&OrganisationId) -> B + Send + Sync,
{
    let mut brought = Brought::default();
    let read = read(request.uri().query(), &mut brought);
    let Brought { state, code, error } = brought;
    let organisation = state.as_ref().map(|state| state.organisation().clone());
    let signed_in = match (read, error, state, code) {
        (Err(why), ..) => Err(why),
        (Ok(()), Some(()), ..) => Err(NotBack::Issuer),
        (Ok(()), None, Some(state), Some(code)) => {
            let secret = secret(request.headers());
            signs_in(&parts, Return { state, secret }, &code).await
        }
        (Ok(()), None, _, _) => Err(NotBack::Unread),
    };
    let held = match signed_in {
        Ok(held) => held,
        Err(why) => return turned_away(why.case(), organisation.as_ref()),
    };
    let mut answer = sent_to(FIRST_PAGE)?;
    let headers = answer.headers_mut();
    let sign_in = parts.signs_in.public.sign_in();
    headers.append(SET_COOKIE, sign_in.given(&held, SignIn::LASTS)?);
    headers.append(SET_COOKIE, Cookie::REQUEST.taken_back()?);
    Ok(answer)
}

/// Reads `query`, that of a return, into `brought`, and passes over what else the issuer wrote there.
///
/// # Errors
///
/// [`NotBack::Unread`] where the state, the code or the error is there twice, or the state or the code does not read.
fn read(query: Option<&str>, brought: &mut Brought) -> Result<(), NotBack> {
    let state = |value: &str| RequestState::read(&decoded(value)?).ok();
    let code = |value: &str| IssuerCode::read(&decoded(value)?).ok();
    let names = [
        Named::new("state", "state", state, &mut brought.state),
        Named::new("code", "code", code, &mut brought.code),
        Named::new("error", "error", |_| Some(()), &mut brought.error),
    ];
    query_among(query, names, |_| NotBack::Unread)
}

/// Returns the secret of the request to sign in that the browser of `headers` keeps; none where it shows none, or a text that is none.
fn secret(headers: &HeaderMap) -> Option<Secret> {
    Secret::read(Cookie::REQUEST.shown(headers)?).ok()
}

/// Signs in the person who comes back by `back`, which brings `code`, and returns what their browser is to hold of the sign-in, which is kept.
///
/// # Errors
///
/// The case of [`NotBack`] that holds.
async fn signs_in<I, B, M>(
    parts: &Parts<I, M>,
    back: Return,
    code: &IssuerCode,
) -> Result<String, NotBack>
where
    I: Issuer,
    B: Browsers,
    M: Fn(&OrganisationId) -> B + Send + Sync,
{
    let random = (parts.draw)().ok_or(NotBack::NotDrawn)?;
    let organisation = back.state.organisation();
    let browsers = (parts.browsers)(organisation);
    let signs_in = &parts.signs_in;
    let (issuer, expected) = (&signs_in.issuer, &signs_in.expected);
    let judged = returning(&browsers, issuer, expected, &back, code, &random).await;
    let kept = judged.map_err(NotBack::Store)?;
    let kept = kept.map_err(NotBack::NotSignedIn)?;
    Ok(kept.secret().beside(organisation))
}
