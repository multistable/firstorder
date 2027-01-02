// SPDX-License-Identifier: Apache-2.0
//! The program's pages: the app's built files, which [`pages::FILES`] holds, the index at each of the app's addresses, where the app then draws the page, and every other file at its own path. Each is answered alike to every caller, whatever token it shows or none, since a file holds no fact of any organisation: the app asks the board's endpoints for those. A wrong address is no page, and is answered as every other path that the program does not hold.

use std::future::ready;

use axum::Router;
use axum::http::{HeaderName, header};
use axum::response::IntoResponse;
use axum::routing::get;
use pages::{FILES, File};

/// The app's addresses, each as the router reads a pattern: those of the table in `ui/app/src/shell/addresses.ts`, which a test holds these to.
const ADDRESSES: [&str; 7] = [
    "/",
    "/projects",
    "/projects/{project}",
    "/plans/{plan}",
    "/pieces/{piece}",
    "/settings",
    "/sign-in",
];

/// The file that starts the app, which is answered at each of [`ADDRESSES`] and at no path of its own.
const INDEX: &str = "index.html";

/// The folder of the bundle whose files are each named by a digest of what they hold.
const NAMED_BY_DIGEST: &str = "assets/";

/// A file named by its digest is kept for a year and never asked for again: other bytes have another name.
const KEPT: &str = "public, max-age=31536000, immutable";

/// Any other file is asked for again each time, since its name stays while a new build changes it: an index kept past an upgrade would name files that the program no longer holds.
const ASKED_AGAIN: &str = "no-cache";

/// What a page may load and do, so that text which an agent wrote and a page draws can neither run nor reach another host: scripts, styles, fonts and pictures of the program's own alone, and calls to the program alone. No other site may draw a page inside its own, where a reader would press what they do not see; and a page may neither move the base of its links nor send a form anywhere.
const POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'";

/// A browser takes each file as the type that it is sent with, and never guesses another from its bytes, so that no file runs as a script that is not sent as one.
const AS_SENT: &str = "nosniff";

/// The header by which a page says which pages may share a window's handle with it.
const OPENER: HeaderName = HeaderName::from_static("cross-origin-opener-policy");

/// A page of another origin that opens one of the program's, or that one of the program's opens, holds no handle on it: so it can neither watch where that window goes nor send it elsewhere. Signing in needs none, since it goes by redirects of the whole page.
const OWN_ALONE: &str = "same-origin";

/// Returns the router of the pages: the index at each of [`ADDRESSES`], and every other file at its own path, each by `GET`. It has no fallback of its own, so that a router which takes it in keeps its own answer to a wrong address.
pub(super) fn pages<S: Clone + Send + Sync + 'static>() -> Router<S> {
    FILES.iter().fold(Router::new(), |router, file| {
        let answers = get(move || ready(answer(file)));
        if file.path == INDEX {
            ADDRESSES.iter().fold(router, |router, address| {
                router.route(address, answers.clone())
            })
        } else {
            router.route(&format!("/{}", file.path), answers)
        }
    })
}

/// Returns the answer that gives `file`, with the headers that say how long it is kept and what a browser may do with it.
fn answer(file: &'static File) -> impl IntoResponse {
    let kept = if file.path.starts_with(NAMED_BY_DIGEST) {
        KEPT
    } else {
        ASKED_AGAIN
    };
    let headers: [(HeaderName, &str); 5] = [
        (header::CONTENT_TYPE, file.media_type),
        (header::CACHE_CONTROL, kept),
        (header::CONTENT_SECURITY_POLICY, POLICY),
        (header::X_CONTENT_TYPE_OPTIONS, AS_SENT),
        (OPENER, OWN_ALONE),
    ];
    (headers, file.bytes)
}
