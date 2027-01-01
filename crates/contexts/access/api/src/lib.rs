// SPDX-License-Identifier: Apache-2.0
//! Where a person signs in from a browser, over HTTP: [`LOGIN`], where their browser begins, [`BACK`], where the issuer sends it back, and [`LOGOUT`], where it signs out. [`addresses`] mounts them for a program that is told of an issuer, [`no_issuer`] for one that is told of none, and [`by_opening`] for `up`, which signs in the person who runs it, by the code that it said. And where whoever calls asks who they are, [`CALLER_AT`](wire::endpoints::CALLER_AT), which [`caller()`] mounts for each of the three, and where they list the organisation's tokens and end one, which [`tokens()`] does.
//!
//! Those are endpoints of `wire::endpoints`, which a client calls as a page of the app does, by the one credential that it shows. The four addresses of signing in are none: no client calls them, only a browser, which is known here by its cookies and by no token. A browser goes to two of them itself, and those send it on to another address: the issuer's, the program's first page, or [`PAGE`], the app's page of signing in, whose query says by a code why its person was not signed in, for that page to word. A page of the app calls the other two, and those answer the envelope that every command does.
//!
//! At those four nobody is told whether there is an organisation of the id that they gave, nor which judgement refused them: what a person is told is one of a few things, and the program's log says which case it was. At `up`, which has one person, whoever shows its code is told whether it was used, since somebody else may have used it. No answer of theirs, no address and no log line holds the code of an invitation or of an opening, a secret, a person's address or their subject, but for the cookies and what the issuer is sent; and the address at the issuer is answered to the browser that asked, and to nothing else. The endpoint that tells who calls tells a person their own address, and nobody else's, and no log line holds it.
//!
//! No answer of those four is kept by what stands between, and the browser names none of them to where it goes next, since the one that it comes back to holds the issuer's code.

mod back;
mod caller;
mod login;
mod logout;
mod opened;
mod tokens;
mod told;
mod why;

use std::future::{Future, ready};
use std::sync::Arc;

use access_application::{Browsers, Expected, Issuer};
use axum::Router;
use axum::extract::Request;
use axum::http::{self, HeaderValue, Uri, header};
use axum::response::Response;
use firstorder_http::{Asked, PublicAddress, Stop, address_as, refused, unstored, whole};
use wire::Code;
use wire::access::OrganisationId;
use wire::endpoints::{Address, Method};

pub use caller::{CallersOwn, caller};
pub use opened::Opens;
pub use tokens::tokens;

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

/// One of the addresses, with the words by which its answer names what was asked: its method and its path, since no command of the program's asks it.
#[derive(Clone, Copy)]
struct At {
    /// The address.
    address: Address,
    /// The words.
    words: &'static str,
}

/// Where a browser goes to begin.
const BEGIN_AT: At = At {
    address: Address {
        method: Method::Get,
        path: LOGIN,
    },
    words: "GET /v1/login",
};

/// Where a page of the app begins for a person who shows the code of an invitation, or, at `up`, is signed in by that of its opening.
const BEGIN_BY_CODE_AT: At = At {
    address: Address {
        method: Method::Post,
        path: LOGIN,
    },
    words: "POST /v1/login",
};

/// Where a browser comes back.
const BACK_AT: At = At {
    address: Address {
        method: Method::Get,
        path: BACK,
    },
    words: "GET /v1/login/callback",
};

/// Where a page of the app signs its browser out.
const LOGOUT_AT: At = At {
    address: Address {
        method: Method::Post,
        path: LOGOUT,
    },
    words: "POST /v1/logout",
};

/// Every one of them.
const ALL: [At; 4] = [BEGIN_AT, BEGIN_BY_CODE_AT, BACK_AT, LOGOUT_AT];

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
        .merge(mounted(BEGIN_AT, &parts, |parts, _, request| {
            login::begun(parts, request)
        }))
        .merge(mounted(BEGIN_BY_CODE_AT, &parts, login::begun_by_code))
        .merge(mounted(BACK_AT, &parts, |parts, _, request| {
            back::came_back(parts, request)
        }))
        .merge(mounted(
            LOGOUT_AT,
            &parts,
            |parts, asked, request| async move {
                let public = &parts.signs_in.public;
                logout::signed_out(public, &parts.browsers, asked, request).await
            },
        ))
}

/// Returns the same addresses for a program that is told of no issuer: each answers `bad_request`, with `fix`, which says how the program is told of one, and reads nothing of the request, its cookies as little as the rest.
pub fn no_issuer(fix: &str) -> Router {
    let message = "This program is told of no issuer, so nobody signs in to it from a browser.";
    ALL.into_iter().fold(Router::new(), |router, at| {
        router.merge(refusing(at, message, fix))
    })
}

/// Returns the same addresses for `up`, which is told of no issuer and signs in the person who runs it, as `opens` says: a page of the app shows there, once, the code that `up` said, and signs its browser out as at any other program. The two that a browser goes to itself answer `bad_request`, with what a person does to be signed in, and read nothing of the request. `browsers` and `draw` are as [`addresses`] takes them.
pub fn by_opening<B, M>(opens: Opens, browsers: M, draw: Draw) -> Router
where
    B: Browsers + 'static,
    M: Fn(&OrganisationId) -> B + Send + Sync + 'static,
{
    let parts = Arc::new(opened::Parts {
        opens,
        browsers,
        draw,
    });
    let message = "`up` signs in the person who runs it by the address that it prints, and nobody at this one.";
    let fix =
        "Stop `up`, run `firstorder up` in your own terminal, and open the address that it prints.";
    Router::new()
        .merge(refusing(BEGIN_AT, message, fix))
        .merge(mounted(BEGIN_BY_CODE_AT, &parts, opened::opened))
        .merge(refusing(BACK_AT, message, fix))
        .merge(mounted(
            LOGOUT_AT,
            &parts,
            |parts, asked, request| async move {
                let public = &parts.opens.public;
                logout::signed_out(public, &parts.browsers, asked, request).await
            },
        ))
}

/// Returns the address `at` alone, which answers each request `bad_request`, by `message` and with `fix`, and reads nothing of it.
fn refusing(at: At, message: &str, fix: &str) -> Router {
    let stop = Stop::new(Code::BadRequest, message, fix);
    let work = |asked: Asked, (): (), _: Request| ready(unshared(refused(&asked, stop)));
    address_as(at.address, at.words, unread, work)
}

/// Returns the address `at` alone, which answers a request as `work` does on `parts`, and to its end though the browser goes: a page that signs out and is closed at once is signed out, and the log line of a request that failed is written whether or not the browser is still there.
fn mounted<P, F>(at: At, parts: &Arc<P>, work: fn(Arc<P>, Asked, Request) -> F) -> Router
where
    P: Send + Sync + 'static,
    F: Future<Output = Result<Response, Stop>> + Send + 'static,
{
    let parts = Arc::clone(parts);
    let work = move |asked: Asked, (): (), request: Request| {
        let work = work(parts, asked.clone(), request);
        async move { unshared(whole(asked, work).await) }
    };
    address_as(at.address, at.words, unread, work)
}

/// Answers a request a part of whose path is no text. None of these paths has a part that a request writes, so no request is answered so.
fn unread(method: &http::Method, uri: &Uri) -> Response {
    firstorder_http::unread(method, uri, "a part", "Ask for the path as it is written.")
}

/// Returns `answer` as one that is never stored, and whose own address the browser names to no page that it goes to next.
fn unshared(answer: Response) -> Response {
    let mut answer = unstored(answer);
    answer.headers_mut().insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    answer
}

#[cfg(test)]
mod tests;
