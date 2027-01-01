// SPDX-License-Identifier: Apache-2.0
//! The span of a call: its name, its place and its level, and each thing that it records.

use std::fmt::Debug;
use std::sync::{Arc, Mutex};

use firstorder_outward::{Does, TestServer};
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Level, Metadata, Subscriber, subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::layer::{Context, SubscriberExt as _};
use tracing_subscriber::registry::LookupSpan;

use crate::given::{authority, proof, question, written};

/// Each thing that a span recorded, by its field's name and as text, in the order recorded: a second value of a field stands beside its first.
type Recorded = Vec<(String, String)>;

/// What a span is: its name, its target and its level.
type Opened = (&'static str, String, Level);

/// One call: what the server does, the address asked, and the status and the failure's type that its span records, where it does.
type Case = (
    Vec<Does>,
    &'static str,
    Option<&'static str>,
    Option<&'static str>,
);

/// A layer that keeps what the spans of this crate's calls record, and what each is.
#[derive(Clone, Default)]
struct Spans {
    /// What they recorded.
    recorded: Arc<Mutex<Recorded>>,
    /// What each is.
    opened: Arc<Mutex<Vec<Opened>>>,
    /// How many things were recorded when one was last left, where one was entered.
    left: Arc<Mutex<Option<usize>>>,
}

/// Writes each field that is given a value to what was recorded.
struct Fields<'a>(&'a mut Recorded);

impl Visit for Fields<'_> {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.0.push((field.name().to_owned(), value.to_owned()));
    }

    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        self.0.push((field.name().to_owned(), format!("{value:?}")));
    }
}

/// Returns whether `metadata` is of a span that this crate opened, or its callers did, and of no library's.
fn ours(metadata: &Metadata<'_>) -> bool {
    metadata.target().starts_with("outward") || metadata.target().starts_with("firstorder")
}

impl<S: Subscriber + for<'a> LookupSpan<'a>> Layer<S> for Spans {
    fn on_new_span(&self, attributes: &Attributes<'_>, _: &Id, _: Context<'_, S>) {
        let metadata = attributes.metadata();
        if ours(metadata) {
            attributes.record(&mut Fields(&mut self.recorded.lock().unwrap()));
            self.opened.lock().unwrap().push((
                metadata.name(),
                metadata.target().to_owned(),
                *metadata.level(),
            ));
        }
    }

    fn on_record(&self, id: &Id, values: &Record<'_>, context: Context<'_, S>) {
        if ours(context.span(id).unwrap().metadata()) {
            values.record(&mut Fields(&mut self.recorded.lock().unwrap()));
        }
    }

    fn on_exit(&self, id: &Id, context: Context<'_, S>) {
        if ours(context.span(id).unwrap().metadata()) {
            *self.left.lock().unwrap() = Some(self.recorded.lock().unwrap().len());
        }
    }
}

/// Returns the calls, one for each thing that may become of a call.
fn cases() -> Vec<Case> {
    let plain = "http://127.0.0.1:8080/things/secret";
    let answer = |status: &str, length: usize| {
        written(
            &format!("{status}\nset-cookie: secret\ncontent-length: {length}"),
            "secret",
        )
    };
    let answers = |status, length| vec![Does::Answers(answer(status, length))];
    let (ok, missing, down) = ("200 OK", "404 Not Found", "503 Service Unavailable");
    let head = written("200 OK\nset-cookie: secret\ncontent-length: 16", "");
    let slowly = vec![Does::Trickles(head, b"a secret answer.".to_vec())];
    let silent = vec![Does::Answers(Vec::new())];
    let (secret, clear) = (
        "https://forge.example:8080/things/secret",
        "http://forge.example:8080/things/secret",
    );
    vec![
        (answers(ok, 6), plain, Some("200"), None),
        (answers(missing, 6), plain, Some("404"), Some("404")),
        (answers(ok, 17), plain, Some("200"), Some("too_long")),
        (answers(down, 17), plain, Some("503"), Some("503")),
        (slowly, plain, Some("200"), Some("timeout")),
        (answers(ok, 16), plain, Some("200"), Some("unreachable")),
        (silent, plain, None, Some("unreachable")),
        (Vec::new(), plain, None, Some("unconnected")),
        (vec![Does::KeepsSilent], secret, None, Some("unbelieved")),
        (Vec::new(), clear, None, Some("address")),
    ]
}

/// The span of a call is its caller's, named by the method and the template of the path, and records what an operator asks of a call and nothing of what was asked or answered.
///
/// Scenario: a question whose address, header and body each hold the word `secret` is answered 200; 404; 200 with a body that is too long; 503 with one; 200 and then a byte a second, for longer than the longest wait; and 200 with a body that is cut short, each with a header and a body that hold the word. Then it is asked of a server that ends the connection with no word, where nobody is, of a server that is not believed, and at an address that may not be asked.
///
/// Expected behavior:
/// - each time one span is opened, at `debug`, named `GET /things/{thing}`, whose target is the caller's own module;
/// - each records the method, the template, the server's name and its port, then the status where an answer began, and then the failure's type: none for the 200 that came whole, and then `404`, `too_long`, `503`, `timeout`, `unreachable`, `unreachable`, `unconnected`, `unbelieved` and `address`;
/// - each records nothing else, and none of it a second time;
/// - the question is asked inside it: it is last left once the status is recorded, where an answer began, and before the failure's type is, and the one whose address may not be asked is never entered.
#[tokio::test(start_paused = true)]
async fn the_span_of_a_call_records_what_became_of_it_and_nothing_that_it_held() {
    let (believed, other) = (authority(), authority());
    let shown = proof("forge.example", &other, &believed);

    for (does, address, status, failed) in cases() {
        let case = format!("{address} {status:?} {failed:?}");
        let shown = address.starts_with("https").then_some(&shown);
        let (_server, outward) = TestServer::start(does, shown).unwrap();
        let spans = Spans::default();
        let guard = subscriber::set_default(tracing_subscriber::registry().with(spans.clone()));
        let mut asked = question(address);
        let server = asked.address.host().unwrap().to_owned();
        asked.headers.insert("cookie", "secret".parse().unwrap());
        asked.body = "secret".into();
        let _ = outward.ask(asked).await;
        drop(guard);

        let recorded: Recorded = [
            ("http.request.method", Some("GET")),
            ("url.template", Some("/things/{thing}")),
            ("server.address", Some(server.as_str())),
            ("server.port", Some("8080")),
            ("http.response.status_code", status),
            ("error.type", failed),
        ]
        .into_iter()
        .filter_map(|(name, value)| Some((name.to_owned(), value?.to_owned())))
        .collect();
        assert_eq!(*spans.recorded.lock().unwrap(), recorded, "{case}");
        let opened = (
            "GET /things/{thing}",
            "outward::given".to_owned(),
            Level::DEBUG,
        );
        assert_eq!(*spans.opened.lock().unwrap(), [opened], "{case}");
        let asked = failed != Some("address");
        let left = asked.then_some(4 + usize::from(status.is_some()));
        assert_eq!(*spans.left.lock().unwrap(), left, "{case}");
    }
}
