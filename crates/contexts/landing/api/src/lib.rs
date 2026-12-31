// SPDX-License-Identifier: Apache-2.0
//! Landing's one endpoint over HTTP: the one that the forge sends its deliveries to, by [`endpoint`], mounted where `wire::endpoints` gives its address.
//!
//! Nobody signs in to it. Whose a delivery is, its signature says, which is of its body, so the body is read here before its caller is known, as it is at no other endpoint of the table, and the order in which `firstorder_http` reads a request is another here: the app that the path names; the body, by its length; and then what [`Receiving`] judges, the signature first. So whoever calls has the program read a body and hold it, and that is bounded three times: a body is [`DELIVERY_LIMIT`] bytes at most, and [`body`] holds no more of it than those; [`DELIVERIES_AT_ONCE`] are held at once, and one that comes past them waits for its place, with nothing asked of its body; and each is held for [`DELIVERY_SECONDS`] at most, its wait and the reading of its body among them.
//!
//! A program that was given no secret takes no app's deliveries: its endpoint is mounted all the same, and answers each as it answers that of an app that it does not know, with its body unread.
//!
//! A delivery's work ends with its caller. One that is cut as it is kept is kept whole or not at all, and its caller is not told which: where somebody has the forge send it again, it comes under the same id, and nothing is kept of it twice.
//!
//! Each delivery that is answered is one log line, as the file `answer` says, but for one whose `{app}` is no text, which has none; nor has one whose caller left before its answer. No line holds a word of a delivery's body, its id, its signature or its sender, at any level.

mod answer;

use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request};
use axum::http::Uri;
use axum::response::Response;
use axum::routing::on;
use axum::{BoxError, Router};
use firstorder_http::{Asked, body, ended, filter};
use landing_application::Receiving;
use tower::limit::GlobalConcurrencyLimitLayer;
use tower::timeout::TimeoutLayer;
use wire::endpoints::{DELIVERY_AT, DELIVERY_LIMIT};

use crate::answer::{late, no_such_app, said, too_long, unread};

/// The most deliveries that the program holds at once, each with its body, from before anything is asked of its body until it is answered. So what callers who have no signature of the forge's can have it hold, all together, is this many bodies of [`DELIVERY_LIMIT`] bytes, beside the read buffer of each one's connection. A body that the forge did sign is held more than once while it is read and kept: the fields of it that the program reads, and the copies that the inbox is given.
pub const DELIVERIES_AT_ONCE: usize = 32;

/// The longest that a delivery is held, in seconds, from its arrival until it is answered: the wait for one of the [`DELIVERIES_AT_ONCE`] places, the reading of its body and the keeping of it together. The forge itself waits no longer for an answer.
pub const DELIVERY_SECONDS: u64 = 10;

/// The name by which the endpoint's answer says what was asked of it.
const NAME: &str = "receive";

/// Returns the endpoint alone, with no answer of its own to any other path. It hands each delivery of the app that `receiving` takes in to it, its headers and its body as they arrived; and where there is none, it takes no app's.
pub fn endpoint<R: Receiving + 'static>(receiving: Option<R>) -> Router {
    // Mounted by hand, and not by `firstorder_http::endpoint`, which takes no layer: the two bounds wrap the handler, the time outside the place.
    let method = filter(DELIVERY_AT.method);
    let handled = match receiving {
        Some(receiving) => {
            let receiving = Arc::new(receiving);
            let taken = move |app, request| taken(Arc::clone(&receiving), app, request);
            on(method, taken)
                .layer::<_, Infallible>(GlobalConcurrencyLimitLayer::new(DELIVERIES_AT_ONCE))
                // Last, so that the wait for a place is within it.
                .layer::<_, BoxError>(TimeoutLayer::new(Duration::from_secs(DELIVERY_SECONDS)))
                .handle_error(|uri: Uri, _: BoxError| async move { late(&asked(&uri)) })
        }
        None => on(method, untaken),
    };
    Router::new().route(DELIVERY_AT.path, handled)
}

/// Returns what a request to `uri` asks.
fn asked(uri: &Uri) -> Asked {
    Asked::new(NAME, DELIVERY_AT, uri)
}

/// Answers a delivery where the program takes no app's in, whichever its path names.
async fn untaken(app: Result<Path<String>, PathRejection>, request: Request) -> Response {
    match app {
        Ok(Path(_)) => no_such_app(&asked(request.uri())),
        Err(_) => unread(request.method(), request.uri()),
    }
}

/// Hands the delivery that `request` is to `receiving`, where its path names, by `app`, the app whose deliveries that takes in, and answers what became of it. Its work, once its body is read, is given up where this is dropped, as [`ended`] says: once the caller has gone, or the delivery was held for as long as one may be.
async fn taken<R: Receiving + 'static>(
    receiving: Arc<R>,
    app: Result<Path<String>, PathRejection>,
    request: Request,
) -> Response {
    let Ok(Path(app)) = app else {
        return unread(request.method(), request.uri());
    };
    let asked = asked(request.uri());
    if app != receiving.app().word() {
        return no_such_app(&asked);
    }
    let (head, sent) = request.into_parts();
    let body = match body(&head.headers, sent, DELIVERY_LIMIT).await {
        Ok(body) => body,
        Err(stop) => return too_long(&asked, stop),
    };
    ended(asked.clone(), async move {
        let received = receiving.receive(&head.headers, &body).await;
        Ok(said(&asked, received))
    })
    .await
}
