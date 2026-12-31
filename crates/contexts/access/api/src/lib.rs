// SPDX-License-Identifier: Apache-2.0
//! Where a person signs in from a browser, over HTTP: [`LOGIN`], where their browser begins, [`BACK`], where the issuer sends it back, and [`LOGOUT`], where it signs out. [`addresses`] mounts them for a program that is told of an issuer, and [`no_issuer`] for one that is told of none.
//!
//! They are no endpoints of `wire::endpoints`: no client calls them, only a browser, which is known here by its cookies and by no token. A browser goes to two of them itself, and those send it on to another address: the issuer's, the program's first page, or [`PAGE`], the app's page of signing in, whose query says by a code, and a reason, why its person was not signed in, for that page to word. A page of the app calls the other two, and those answer the envelope that every command does.
//!
//! Nobody is told whether there is an organisation of the id that they gave, nor which judgement refused them: what a person is told is one of a few things, and the program's log says which case it was. No answer, no address and no log line holds the code of an invitation, a secret, a person's address or their subject, but for the cookies and what the issuer is sent; and the address at the issuer is answered to the browser that asked, and to nothing else.
//!
//! No answer here is kept by what stands between, and the browser names none of these addresses to where it goes next, since the one that it comes back to holds the issuer's code.

mod back;
mod login;
mod logout;
mod told;
mod why;

use std::future::{Future, ready};
use std::sync::Arc;

use access_application::{Browsers, Expected, Issuer};
use axum::Router;
use axum::extract::Request;
use axum::http::{HeaderValue, header};
use axum::response::Response;
use axum::routing::on;
use firstorder_http::{Asked, PublicAddress, Stop, filter, refused, unended};
use wire::Code;
use wire::access::OrganisationId;
use wire::endpoints::{Address, Method};

/// The path where a person's browser begins to sign in: by `GET`, with the organisation's id as `org`, and by `POST`, with the code of an invitation too, which so stands in no address.
pub const LOGIN: &str = "/v1/login";

/// The path that the issuer sends a person's browser back to, whether it signed them in or not.
pub const BACK: &str = "/v1/login/callback";

/// The path where a person's browser signs out, by `POST`.
pub const LOGOUT: &str = "/v1/logout";

/// The path of the app's page of signing in, which a browser is sent to whose person was not signed in.
pub const PAGE: &str = "/sign-in";

/// The path of the program's first page, which a browser is sent to once its person is signed in.
const FIRST_PAGE: &str = "/";

/// Where a browser goes to begin.
const BEGIN_AT: Address = Address {
    method: Method::Get,
    path: LOGIN,
};

/// Where a page of the app begins for a person who shows the code of an invitation.
const BEGIN_BY_CODE_AT: Address = Address {
    method: Method::Post,
    path: LOGIN,
};

/// Where a browser comes back.
const BACK_AT: Address = Address {
    method: Method::Get,
    path: BACK,
};

/// Where a page of the app signs its browser out.
const LOGOUT_AT: Address = Address {
    method: Method::Post,
    path: LOGOUT,
};

/// Whom a program signs people in by, the same for every organisation that it serves.
pub struct SignsIn<I> {
    /// The issuer, as it is asked.
    pub issuer: I,
    /// What is expected of that issuer's tokens.
    pub expected: Expected,
    /// The address at which people's browsers reach the program.
    pub public: PublicAddress,
}

/// What draws 32 bytes at random; it answers none where the system gives none.
pub type Draw = fn() -> Option<[u8; 32]>;

/// What each of the addresses answers on.
struct Parts<I, M> {
    /// Whom the program signs people in by.
    signs_in: SignsIn<I>,
    /// Gives the browsers of one organisation.
    browsers: M,
    /// Draws each value of a request to sign in, and the secret of a sign-in.
    draw: Draw,
}

/// Returns the addresses of signing in for a program that signs people in by `signs_in`, and no answer to any other path or method, which is for whoever mounts them to give. `browsers` gives the browsers of one organisation: each request asks it once at most, for the organisation that it names, which there may be none of, and drops what it was given as it ends, so giving them must ask the database nothing.
pub fn addresses<I, B, M>(signs_in: SignsIn<I>, browsers: M, draw: Draw) -> Router
where
    I: Issuer + 'static,
    B: Browsers + 'static,
    M: Fn(&OrganisationId) -> B + Send + Sync + 'static,
{
    let parts = Arc::new(Parts {
        signs_in,
        browsers,
        draw,
    });
    Router::new()
        .merge(mounted(BEGIN_AT, &parts, login::begun))
        .merge(mounted(BEGIN_BY_CODE_AT, &parts, login::begun_by_code))
        .merge(mounted(BACK_AT, &parts, back::came_back))
        .merge(mounted(LOGOUT_AT, &parts, logout::signed_out))
}

/// Returns the same addresses for a program that is told of no issuer: each answers `bad_request`, with `fix`, which says how the program is told of one, and reads nothing of the request, its cookies as little as the rest.
pub fn no_issuer(fix: &str) -> Router {
    let all = [BEGIN_AT, BEGIN_BY_CODE_AT, BACK_AT, LOGOUT_AT];
    all.into_iter().fold(Router::new(), |router, at| {
        let stop = Stop::new(
            Code::BadRequest,
            "This program is told of no issuer, so nobody signs in to it from a browser.",
            fix,
        );
        let handler = move |request: Request| {
            let asked = Asked::new(&at.to_string(), at, request.uri());
            ready(unshared(refused(&asked, stop.clone())))
        };
        router.route(at.path, on(filter(at.method), handler))
    })
}

/// Returns the address `at` alone, which answers a request as `work` does on `parts`. Its envelope names what was asked by the method and the path, since no command of the program's asks it.
fn mounted<I, M, F>(
    at: Address,
    parts: &Arc<Parts<I, M>>,
    work: fn(Arc<Parts<I, M>>, Request) -> F,
) -> Router
where
    I: Send + Sync + 'static,
    M: Send + Sync + 'static,
    F: Future<Output = Result<Response, Stop>> + Send + 'static,
{
    let parts = Arc::clone(parts);
    let handler = move |request: Request| {
        let asked = Asked::new(&at.to_string(), at, request.uri());
        let work = work(Arc::clone(&parts), request);
        async move { unshared(whole(asked, work).await) }
    };
    Router::new().route(at.path, on(filter(at.method), handler))
}

/// Runs `work`, which does what was `asked`, to its end, though its browser goes, and returns its answer, or, for work that did not end, the `bug` that [`unended`] says: a page that signs out and is closed at once is signed out. The work is a task of its own, which a second task waits for: that one writes the answer, so that the log line of a request that failed, by a panic too, is written whether or not the browser is still there.
async fn whole(
    asked: Asked,
    work: impl Future<Output = Result<Response, Stop>> + Send + 'static,
) -> Response {
    let answering = asked.clone();
    let answer = async move {
        let ended = tokio::spawn(work).await;
        let done = ended.unwrap_or_else(|error| Err(unended(Some(&error))));
        done.unwrap_or_else(|stop| refused(&answering, stop))
    };
    let written = tokio::spawn(answer).await;
    written.unwrap_or_else(|error| refused(&asked, unended(Some(&error))))
}

/// Returns `answer` as one that nothing between keeps, and whose own address the browser names to no page that it goes to next.
fn unshared(mut answer: Response) -> Response {
    let headers = answer.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    answer
}

#[cfg(test)]
mod tests;
