// SPDX-License-Identifier: Apache-2.0
//! A cluster with no connection to it, for tests: each request that `kube` would send is handed to a function of the test's, in values of the runner's own, and what the function answers is read as an answer that came over a connection is.

use std::future::pending;
use std::io;
use std::time::Duration;

use http::{HeaderMap, Request, Response};
use http_body_util::BodyExt as _;
use kube::Client;
use kube::client::Body;
use serde_json::Value;

use super::{Cluster, ClusterPool};

/// A request that a cluster in memory was asked.
#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    /// Its method, as `POST`.
    pub method: String,
    /// The path of its address, as `/apis/batch/v1/namespaces/sessions/jobs`.
    pub path: String,
    /// What follows the path's `?`, as it is written, and empty where nothing does.
    pub query: String,
    /// Its body, and null where it has none.
    pub body: Value,
}

/// An answer of a cluster in memory.
#[derive(Clone, Debug)]
pub(crate) struct Answer {
    /// Its status.
    pub(crate) status: u16,
    /// The text of its body, as much of it as comes.
    pub(crate) text: String,
    /// What comes after that text.
    pub(crate) close: Close,
    /// How long it takes to come.
    pub(crate) after: Duration,
}

/// How the body of an answer closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Close {
    /// The connection says that the answer is whole.
    Whole,
    /// The connection breaks.
    Broken,
    /// Nothing comes any more, and the connection stays open.
    Never,
}

impl Close {
    /// Returns what a connection gives after an answer's text.
    async fn after_the_text(self) -> Option<Result<HeaderMap, kube::Error>> {
        match self {
            Self::Whole => None,
            Self::Broken => {
                let broken = io::Error::other("the connection broke");
                Some(Err(kube::Error::ReadEvents(broken)))
            }
            Self::Never => pending().await,
        }
    }
}

impl Cluster {
    /// Returns the cluster whose every answer is what `answers` returns for the request, none where no answer ever comes, and a failure where no connection was made to send it on.
    pub(crate) fn answered_by(
        pool: ClusterPool,
        answers: impl Fn(&Asked) -> Option<io::Result<Answer>> + Clone + Send + 'static,
    ) -> Self {
        let service = tower::service_fn(move |request: Request<Body>| {
            let answers = answers.clone();
            async move {
                let (head, body) = request.into_parts();
                let body = body.collect_bytes().await?;
                let asked = Asked {
                    method: head.method.to_string(),
                    path: head.uri.path().to_owned(),
                    query: head.uri.query().unwrap_or_default().to_owned(),
                    body: serde_json::from_slice(&body).unwrap_or(Value::Null),
                };
                let Some(answer) = answers(&asked) else {
                    return pending().await;
                };
                let answer = answer.map_err(|failed| kube::Error::Service(Box::new(failed)))?;
                if !answer.after.is_zero() {
                    tokio::time::sleep(answer.after).await;
                }
                let body = Body::from(answer.text.into_bytes())
                    .with_trailers(answer.close.after_the_text());
                Response::builder()
                    .status(answer.status)
                    .body(body)
                    .map_err(kube::Error::HttpError)
            }
        });
        Self {
            client: Client::new(service, pool.namespace.clone()),
            pool,
        }
    }
}
