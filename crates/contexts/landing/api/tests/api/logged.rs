// SPDX-License-Identifier: Apache-2.0
//! The one log line of a delivery, as its operator reads and counts it.

use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Body;
use firstorder_landing_api::endpoint;
use landing_application::{Received, Unverified};
use landing_domain::InstallationId;
use serde_json::{Value, json};
use tracing::Level;
use tracing::subscriber::set_default;
use tracing_subscriber::fmt;

use crate::asking::{Does, GITHUB, Standing, Unending, sent};

/// What a logger wrote.
#[derive(Clone, Default)]
struct Kept(Arc<Mutex<Vec<u8>>>);

impl Write for Kept {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Returns each log line, at any level, that is written as a delivery of the body `body` is sent to `endpoint`, with marked words in its path's query, in its id, in its event, in its signature and in a header line that the program does not know.
async fn lines_of(endpoint: &Router, body: Body) -> Vec<Value> {
    let kept = Kept::default();
    let writer = kept.clone();
    let logger = fmt()
        .json()
        .flatten_event(true)
        .without_time()
        .with_target(false)
        .with_max_level(Level::TRACE)
        .with_writer(move || writer.clone())
        .finish();
    let logging = set_default(logger);
    let headers = [
        ("x-github-delivery", "Zebuwords"),
        ("x-github-event", "Okapiwords"),
        ("x-hub-signature-256", "sha256=Tapirwords"),
        ("x-other", "Ibiswords"),
    ];

    sent(endpoint, &format!("{GITHUB}?a=Lamawords"), &headers, body).await;

    drop(logging);
    let written = String::from_utf8(kept.0.lock().unwrap().clone()).unwrap();
    written
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

/// A delivery is one log line, with what became of it and the organisation that it is for, where that is known, and nothing of what it holds: a delivery that the program took at `debug`, but for one that does not read, at `warn`, with the path of the field at fault where there is one; and one that it refused at `info`, with the refusal's code, or with the installation's number where that is nobody's.
///
/// Scenario: a delivery with marked words in its path's query, its body, its id, its event, its signature and another header line is sent over a stand-in that says each thing that may become of one; and one to a program that takes no app's deliveries.
///
/// Expected behavior:
/// - each is one line, which holds what this test writes out and nothing more, so none holds a marked word.
#[tokio::test]
async fn a_delivery_is_one_line_that_says_what_became_of_it() {
    let local = || "local".parse().unwrap();
    let told = |level: &str, outcome: &str, org: Option<&str>| {
        let mut line = json!({ "level": level, "event": "landing.delivery", "outcome": outcome });
        if let Some(org) = org {
            line["org"] = json!(org);
        }
        line
    };
    let mut misshapen = told("WARN", "unreadable", Some("local"));
    misshapen["field"] = json!("pull_request.number");
    let refused = |code: &str| json!({ "level": "INFO", "event": "landing.delivery", "outcome": "refused", "code": code });
    let no_route = json!({ "level": "INFO", "event": "landing.delivery", "outcome": "no_route", "installation": 7 });
    let expected = [
        (
            Received::Kept(local()),
            told("DEBUG", "kept", Some("local")),
        ),
        (
            Received::NoPull(Some(local())),
            told("DEBUG", "no_pull", Some("local")),
        ),
        (Received::NoPull(None), told("DEBUG", "no_pull", None)),
        (
            Received::Unreadable {
                organisation: Some(local()),
                field: Some("pull_request.number"),
            },
            misshapen,
        ),
        (
            Received::Unreadable {
                organisation: None,
                field: None,
            },
            told("WARN", "unreadable", None),
        ),
        (Received::NoRoute(InstallationId::numbered(7)), no_route),
        (
            Received::Unverified(Unverified::NoSignature),
            refused("not_signed_in"),
        ),
        (
            Received::Unverified(Unverified::Mismatched),
            refused("not_signed_in"),
        ),
        (
            Received::Unverified(Unverified::NoId),
            refused("bad_request"),
        ),
        (
            Received::Unverified(Unverified::NoEvent),
            refused("bad_request"),
        ),
        (Received::LongId, refused("bad_request")),
    ];

    for (received, expected) in expected {
        let endpoint = Standing::new(Does::Says(received.clone())).endpoint();

        let lines = lines_of(&endpoint, Body::from("Yakwords")).await;

        assert_eq!(lines, [expected], "{received:?}");
    }
    let deaf = lines_of(&endpoint(None::<Standing>), Body::from("Yakwords")).await;
    assert_eq!(deaf, [refused("no_object")]);
}

/// A delivery that nothing took in is one line too, with the refusal's code; and one that the program failed is the line of every request that it fails, and no other.
///
/// Scenario: a delivery of one byte past the most that the endpoint reads is sent; one of whose body nothing comes; and one over a stand-in that panics.
///
/// Expected behavior:
/// - the first is one line at `info`, with the code `bad_request`, and the second with `busy`;
/// - the third is one line at `error`, with the endpoint and the code `panicked`.
#[tokio::test(start_paused = true)]
async fn a_delivery_that_nothing_took_in_is_one_line() {
    let refused = |code: &str| json!({ "level": "INFO", "event": "landing.delivery", "outcome": "refused", "code": code });
    let endpoint = Standing::new(Does::Says(Received::NoPull(None))).endpoint();

    let longer = lines_of(&endpoint, Body::from(vec![b' '; 2_097_153])).await;
    let late = lines_of(&endpoint, Body::new(Unending)).await;
    let panicking = Standing::new(Does::Panics).endpoint();
    let failed = lines_of(&panicking, Body::from("Yakwords")).await;

    assert_eq!(longer, [refused("bad_request")]);
    assert_eq!(late, [refused("busy")]);
    let failure = json!({
        "level": "ERROR",
        "event": "http.request",
        "outcome": "failed",
        "endpoint": "POST /v1/deliveries/{app}",
        "code": "panicked",
    });
    assert_eq!(failed, [failure]);
}
