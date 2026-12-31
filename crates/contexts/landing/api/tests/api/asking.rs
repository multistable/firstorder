// SPDX-License-Identifier: Apache-2.0
//! A request of the endpoint, made with no network, and the stand-in for what takes a delivery in, which keeps what it was handed and does with it what its test chose.

use std::convert::Infallible;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};

use axum::Router;
use axum::body::{Body, Bytes, to_bytes};
use axum::http::{HeaderMap, Request};
use firstorder_landing_api::endpoint;
use http_body::Frame;
use landing_application::{App, Failure, Received, Receiving};
use serde_json::Value;
use tokio::sync::Semaphore;
use tower::ServiceExt;

/// The path at which the app at GitHub sends its deliveries.
pub(crate) const GITHUB: &str = "/v1/deliveries/github";

/// The marked words of a panic.
pub(crate) const WORDS: &str = "Tapirwords";

/// A delivery as it was handed on: its headers and its body.
pub(crate) type Handed = (HeaderMap, Vec<u8>);

/// What the stand-in does with a delivery that it is handed.
#[derive(Clone)]
pub(crate) enum Does {
    /// It says at once that this became of it.
    Says(Received),
    /// It says that the organisation `local` keeps it, once it is let go: each permit lets one go.
    Waits(Arc<Semaphore>),
    /// It panics, with the marked words.
    Panics,
}

/// A stand-in for what takes in the deliveries of the app at GitHub. A clone keeps the same deliveries.
#[derive(Clone)]
pub(crate) struct Standing {
    /// What it does with each delivery.
    does: Does,
    /// Each delivery that it was handed, in order.
    handed: Arc<Mutex<Vec<Handed>>>,
    /// How many of them it was given up on before it said what became of them.
    given_up: Arc<Mutex<usize>>,
}

/// Counts, as it is dropped, a delivery that the stand-in was given up on.
struct GivenUp(Option<Arc<Mutex<usize>>>);

impl Drop for GivenUp {
    fn drop(&mut self) {
        if let Some(given_up) = &self.0 {
            *given_up.lock().unwrap() += 1;
        }
    }
}

impl Standing {
    /// Returns the stand-in that does `does`, which was handed nothing.
    pub(crate) fn new(does: Does) -> Self {
        Self {
            does,
            handed: Arc::default(),
            given_up: Arc::default(),
        }
    }

    /// Returns the endpoint that hands its deliveries to this.
    pub(crate) fn endpoint(&self) -> Router {
        endpoint(Some(self.clone()))
    }

    /// Returns each delivery that it was handed, in order.
    pub(crate) fn handed(&self) -> Vec<Handed> {
        self.handed.lock().unwrap().clone()
    }

    /// Returns how many deliveries it was given up on.
    pub(crate) fn given_up(&self) -> usize {
        *self.given_up.lock().unwrap()
    }
}

impl Receiving for Standing {
    fn app(&self) -> App {
        App::GitHub
    }

    async fn receive(&self, headers: &HeaderMap, body: &[u8]) -> Result<Received, Failure> {
        let delivery = (headers.clone(), body.to_vec());
        self.handed.lock().unwrap().push(delivery);
        match &self.does {
            Does::Says(received) => Ok(received.clone()),
            Does::Waits(let_go) => {
                let mut held = GivenUp(Some(Arc::clone(&self.given_up)));
                let_go.acquire().await.unwrap().forget();
                held.0 = None;
                Ok(Received::Kept("local".parse().unwrap()))
            }
            Does::Panics => panic!("{WORDS}"),
        }
    }
}

/// A body of which nothing comes, and which never ends.
pub(crate) struct Unending;

impl http_body::Body for Unending {
    type Data = Bytes;
    type Error = Infallible;

    fn poll_frame(
        self: Pin<&mut Self>,
        _: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Infallible>>> {
        Poll::Pending
    }
}

/// A body of `{}` that keeps whether it was asked for anything.
pub(crate) struct Asked(pub(crate) Arc<AtomicBool>);

impl http_body::Body for Asked {
    type Data = Bytes;
    type Error = Infallible;

    fn poll_frame(
        self: Pin<&mut Self>,
        _: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Infallible>>> {
        let first = !self.0.swap(true, Ordering::Relaxed);
        Poll::Ready(first.then(|| Ok(Frame::data(Bytes::from_static(b"{}")))))
    }
}

/// Sends a delivery to `path` of `endpoint`, with the header lines `headers` and the body `body`, and returns the status and the JSON that it is answered.
pub(crate) async fn sent(
    endpoint: &Router,
    path: &str,
    headers: &[(&str, &str)],
    body: impl Into<Body>,
) -> (u16, Value) {
    let request = headers
        .iter()
        .fold(Request::post(path), |request, (name, value)| {
            request.header(*name, *value)
        });
    let request = request.body(body.into()).unwrap();
    let answer = endpoint.clone().oneshot(request).await.unwrap();
    let status = answer.status().as_u16();
    let body = to_bytes(answer.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&body).unwrap())
}
