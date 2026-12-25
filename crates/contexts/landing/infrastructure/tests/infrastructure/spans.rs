// SPDX-License-Identifier: Apache-2.0
//! Each question to GitHub, the forge's one call outward, is one span, named and with its fields named as OpenTelemetry's semantic conventions name those of a client of HTTP; a pull that is not asked opens none.

use std::collections::BTreeMap;
use std::fmt::Debug;
use std::sync::{Arc, Mutex};

use firstorder_landing_infrastructure::GitHub;
use landing_ports::Forge;
use serde_json::json;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::subscriber::DefaultGuard;
use tracing::{Subscriber, subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::layer::{Context, SubscriberExt as _};
use tracing_subscriber::registry::LookupSpan;
use wire::landing::PullRef;

use crate::stand_in::{answer, answering, path_of, pull, recorded};

/// The crate's own target: its spans, and no dependency's.
const OURS: &str = "firstorder_landing_infrastructure";

/// One span as it was opened and then given its fields: its name, and each field that holds a value, by its name, as text.
type Kept = (String, BTreeMap<String, String>);

/// A layer that keeps each span of the crate's own target, in the order opened.
#[derive(Clone, Default)]
struct Spans(Arc<Mutex<Vec<Kept>>>);

/// The place of a span among those kept, in its extensions.
struct Place(usize);

/// Writes each field that is given a value into the fields kept, as text.
struct Fields<'a>(&'a mut BTreeMap<String, String>);

impl Visit for Fields<'_> {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.0.insert(field.name().to_owned(), value.to_owned());
    }

    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        self.0.insert(field.name().to_owned(), format!("{value:?}"));
    }
}

impl<S: Subscriber + for<'a> LookupSpan<'a>> Layer<S> for Spans {
    fn on_new_span(&self, attributes: &Attributes<'_>, id: &Id, context: Context<'_, S>) {
        if !attributes.metadata().target().starts_with(OURS) {
            return;
        }
        let mut fields = BTreeMap::new();
        attributes.record(&mut Fields(&mut fields));
        let mut kept = self.0.lock().unwrap();
        kept.push((attributes.metadata().name().to_owned(), fields));
        context
            .span(id)
            .unwrap()
            .extensions_mut()
            .insert(Place(kept.len() - 1));
    }

    fn on_record(&self, id: &Id, values: &Record<'_>, context: Context<'_, S>) {
        let span = context.span(id).unwrap();
        if let Some(Place(place)) = span.extensions().get::<Place>() {
            values.record(&mut Fields(&mut self.0.lock().unwrap()[*place].1));
        }
    }
}

/// Returns the spans kept, and the guard while which this thread's spans are kept.
fn kept() -> (Spans, DefaultGuard) {
    let spans = Spans::default();
    let guard = subscriber::set_default(tracing_subscriber::registry().with(spans.clone()));
    (spans, guard)
}

/// Returns the span that one call to the forge at port `port` of the local machine is expected to open: its fields, those that the call knew before it asked, with `more`.
fn called(port: u16, more: &[(&str, &str)]) -> Kept {
    let mut fields: BTreeMap<String, String> = [
        ("http.request.method", "GET"),
        ("server.address", "127.0.0.1"),
        ("url.template", "/repos/{owner}/{repo}/pulls/{pull_number}"),
    ]
    .into_iter()
    .chain(more.iter().copied())
    .map(|(name, value)| (name.to_owned(), value.to_owned()))
    .collect();
    fields.insert("server.port".to_owned(), port.to_string());
    ("GET".to_owned(), fields)
}

/// Each pull asked is one span, which records the status that GitHub answered, and the failure's type where the status is no success.
///
/// Scenario: the stand-in answers the recorded open pull 18 and a 404 for the pull 2; the forge is asked both in one call, while the test keeps the crate's spans.
///
/// Expected behavior:
/// - two spans, each named `GET`, with the method, the stand-in's name and port, and the template of the pull's path;
/// - the first records the status 200 and no failure; the second the status 404, and `404` as the failure's type.
#[tokio::test]
async fn each_pull_asked_is_one_span_named_by_the_conventions() {
    let server = answering(vec![
        (path_of(18), recorded("pull-18.json")),
        (path_of(2), answer(404, &json!({"message": "Not Found"}))),
    ])
    .await;
    let port = server.address().port();
    let forge = GitHub::new(&server.uri(), None).unwrap();
    let (spans, _guard) = kept();

    let answers = forge.read(&[pull(18), pull(2)]).await;

    assert!(answers[0].is_ok(), "{answers:?}");
    assert_eq!(
        *spans.0.lock().unwrap(),
        vec![
            called(port, &[("http.response.status_code", "200")]),
            called(
                port,
                &[("http.response.status_code", "404"), ("error.type", "404")]
            ),
        ]
    );
}

/// A pull that GitHub cannot hold, and a pull after GitHub failed, are not asked, and open no span; a forge where nothing listens records the call as unreachable.
///
/// Scenario: the stand-in refuses the pull 1 with 401; the forge is asked a pull whose repository's name holds a `?`, then the pull 1, then the pull 2, in one call, while the test keeps the crate's spans; then a forge at a port where nothing listens is asked the pull 3.
///
/// Expected behavior:
/// - the first call opens one span, the pull 1's, with the status 401 and `401` as the failure's type;
/// - the second opens one span, with no status and `unreachable` as the failure's type.
#[tokio::test]
async fn a_pull_not_asked_opens_no_span_and_one_unanswered_is_unreachable() {
    let server = answering(vec![(
        path_of(1),
        answer(401, &json!({"message": "Bad credentials"})),
    )])
    .await;
    let port = server.address().port();
    let odd: PullRef =
        serde_json::from_value(json!({"repository": "multistable/first?order", "number": 1}))
            .unwrap();
    let forge = GitHub::new(&server.uri(), None).unwrap();
    let nowhere = GitHub::new("http://127.0.0.1:1", None).unwrap();
    let (spans, _guard) = kept();

    forge.read(&[odd, pull(1), pull(2)]).await;
    let asked = spans.0.lock().unwrap().split_off(0);
    nowhere.read(&[pull(3)]).await;

    assert_eq!(
        asked,
        vec![called(
            port,
            &[("http.response.status_code", "401"), ("error.type", "401")]
        )]
    );
    assert_eq!(
        *spans.0.lock().unwrap(),
        vec![called(1, &[("error.type", "unreachable")])]
    );
}
