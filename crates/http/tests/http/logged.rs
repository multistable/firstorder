// SPDX-License-Identifier: Apache-2.0
//! The one log line of a request that the program failed, as its operator reads it.

use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use axum::http::Uri;
use firstorder_http::{Asked, Stop, bug, refused};
use serde_json::{Value, json};
use tracing::Level;
use tracing::subscriber::with_default;
use tracing_subscriber::fmt;
use wire::endpoints::{Address, Method};
use wire::{Code, Refusal};

/// Where an endpoint of the tests is mounted.
const THINGS: Address = Address {
    method: Method::Post,
    path: "/v1/orgs/{org}/things/{thing}",
};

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

/// Returns each log line, at any level, without its time, that is written as each of `stops` refuses a request to `path`, which the command `make` answers.
fn lines_of(path: &'static str, stops: Vec<Stop>) -> Vec<Value> {
    let kept = Kept::default();
    let writer = kept.clone();
    let logger = fmt()
        .json()
        .flatten_event(true)
        .with_max_level(Level::TRACE)
        .with_writer(move || writer.clone())
        .finish();
    let asked = Asked::new("make", THINGS, &Uri::from_static(path));

    with_default(logger, || {
        for stop in stops {
            let _ = refused(&asked, stop);
        }
    });

    let written = String::from_utf8(kept.0.lock().unwrap().clone()).unwrap();
    let line = |line: &str| {
        let mut line = serde_json::from_str::<Value>(line).unwrap();
        line.as_object_mut().unwrap().remove("timestamp").unwrap();
        line
    };
    written.lines().map(line).collect()
}

/// Returns the log line of a request to [`THINGS`] that failed as `code`, for the organisation `org` where the path names one.
fn line(org: Option<&str>, code: &str) -> Value {
    let mut line = json!({
        "level": "ERROR",
        "event": "http.request",
        "outcome": "failed",
        "endpoint": "POST /v1/orgs/{org}/things/{thing}",
        "code": code,
        "target": "firstorder_http::answer",
    });
    if let Some(org) = org {
        line["org"] = json!(org);
    }
    line
}

/// A request that the program failed is one log line, at `error`, with the organisation, the endpoint and the failure's code, and nothing else of the request or of the refusal.
///
/// Scenario: a request to `/v1/orgs/acme/things/Tapirwords?key=Okapiwords` is refused by a `bug` of the code `store_corrupt`; by a `bug` that names the reason `cancelled`, as one of work that is gone does; and by a `bug` of a sentence of marked words, which names no reason.
///
/// Expected behavior:
/// - each is one line, of the organisation `acme` and of the address at which the endpoint is mounted, with the codes `store_corrupt`, `cancelled` and `bug`;
/// - no line holds more, so none holds a marked word.
#[test]
fn a_request_that_the_program_failed_is_one_line() {
    let gone = Refusal::new(Code::Bug, "The work is gone.").with_reason("cancelled");
    let worded = Refusal::new(Code::Bug, "Zebuwords were on the card.");
    let stops = vec![
        bug("store_corrupt"),
        Stop::of(gone, "Report it."),
        Stop::of(worded, "Report it."),
    ];

    let lines = lines_of("/v1/orgs/acme/things/Tapirwords?key=Okapiwords", stops);

    let expected = ["store_corrupt", "cancelled", "bug"].map(|code| line(Some("acme"), code));
    assert_eq!(lines, expected);
}

/// A refusal that is the program's right answer to its caller is no log line, whatever its code.
///
/// Scenario: a request is refused by each code but `bug`.
///
/// Expected behavior:
/// - no line is written, at any level.
#[test]
fn a_refusal_that_is_no_bug_is_no_line() {
    let codes = Code::ALL.iter().filter(|code| **code != Code::Bug);
    let stops = codes.map(|code| Stop::new(*code, "It was not done.", "Do it otherwise."));

    let lines = lines_of("/v1/orgs/acme/things/1", stops.collect());

    assert_eq!(lines, [] as [Value; 0]);
}

/// The text of a path that is no organisation's id is in no log line, a token's put there by mistake among them.
///
/// Scenario: a request whose `{org}` is a token's text, and one whose `{org}` holds a capital letter, are each refused by a `bug`.
///
/// Expected behavior:
/// - each is one line, which names no organisation and holds nothing of the text.
#[test]
fn a_text_that_is_no_organisations_id_is_in_no_line() {
    let paths = [
        "/v1/orgs/fo_laptop_acme_d3bug/things/1",
        "/v1/orgs/Acme/things/1",
    ];

    let lines = paths.map(|path| lines_of(path, vec![bug("store_corrupt")]));

    assert_eq!(lines, [(); 2].map(|()| [line(None, "store_corrupt")]));
}

/// The organisation of the line is the one that the endpoint serves, however the path writes its id.
///
/// Scenario: a request whose `{org}` is `%61cme`, which is `acme` once its percent-encoding is read, as a router reads it for the endpoint, is refused by a `bug`.
///
/// Expected behavior:
/// - it is one line, of the organisation `acme`.
#[test]
fn an_organisation_is_named_as_it_is_served_however_the_path_writes_it() {
    let lines = lines_of("/v1/orgs/%61cme/things/1", vec![bug("store_corrupt")]);

    assert_eq!(lines, [line(Some("acme"), "store_corrupt")]);
}
