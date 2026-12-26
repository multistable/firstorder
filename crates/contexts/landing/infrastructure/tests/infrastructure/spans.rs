// SPDX-License-Identifier: Apache-2.0
//! Each question to GitHub, the forge's one call outward, is one span, named and with its fields named as OpenTelemetry's semantic conventions name those of a client of HTTP, and the question is asked inside it; a pull that is not asked opens none.

use std::collections::BTreeMap;
use std::fmt::Debug;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use firstorder_landing_infrastructure::GitHub;
use landing_ports::Forge;
use serde_json::json;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::subscriber::DefaultGuard;
use tracing::{Level, Subscriber, subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::layer::{Context, SubscriberExt as _};
use tracing_subscriber::registry::LookupSpan;
use wire::landing::PullRef;
use wiremock::{Request, Respond, ResponseTemplate};

use crate::stand_in::{answer, answering, path_of, pull, recorded};

/// The crate's own target: its spans, and no dependency's.
const OURS: &str = "firstorder_landing_infrastructure";

/// How many questions the stand-in had answered when a span was opened, first entered, last left and closed: a question asked inside its span is answered after the span was first entered, and before it was last left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Asked {
    /// When the span was opened.
    opened: usize,
    /// When it was first entered, if it was.
    entered: Option<usize>,
    /// When it was last left, if it was.
    left: Option<usize>,
    /// When it was closed, if it was.
    closed: Option<usize>,
}

impl Asked {
    /// The counts of a span inside which the stand-in answered one question, after `before` others.
    fn one(before: usize) -> Self {
        Self {
            opened: before,
            entered: Some(before),
            left: Some(before + 1),
            closed: Some(before + 1),
        }
    }

    /// The counts of a span inside which the stand-in answered nothing, after `before` questions.
    fn none(before: usize) -> Self {
        Self {
            opened: before,
            entered: Some(before),
            left: Some(before),
            closed: Some(before),
        }
    }
}

/// One span as it was opened, given its fields and closed: its name; each field that holds a value, by its name, as text; the questions answered at each of its steps; and its level, at which the program's logger writes it.
type Kept = (String, BTreeMap<String, String>, Asked, Level);

/// A layer that keeps each span of the crate's own target, in the order opened, with the count of the questions that the stand-in answered at each of its steps.
#[derive(Clone, Default)]
struct Spans {
    /// The spans kept.
    kept: Arc<Mutex<Vec<Kept>>>,
    /// The questions that the stand-in answered so far.
    asked: Arc<AtomicUsize>,
}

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

impl Spans {
    /// Gives the counts kept of the span `id`, where it is one of those kept, to `step`, with the count of the questions answered now.
    fn step<S: Subscriber + for<'a> LookupSpan<'a>>(
        &self,
        id: &Id,
        context: &Context<'_, S>,
        step: impl FnOnce(&mut Asked, usize),
    ) {
        let span = context.span(id).unwrap();
        if let Some(Place(place)) = span.extensions().get::<Place>() {
            let now = self.asked.load(Ordering::SeqCst);
            step(&mut self.kept.lock().unwrap()[*place].2, now);
        }
    }
}

impl<S: Subscriber + for<'a> LookupSpan<'a>> Layer<S> for Spans {
    fn on_new_span(&self, attributes: &Attributes<'_>, id: &Id, context: Context<'_, S>) {
        if !attributes.metadata().target().starts_with(OURS) {
            return;
        }
        let mut fields = BTreeMap::new();
        attributes.record(&mut Fields(&mut fields));
        let opened = Asked {
            opened: self.asked.load(Ordering::SeqCst),
            entered: None,
            left: None,
            closed: None,
        };
        let mut kept = self.kept.lock().unwrap();
        let metadata = attributes.metadata();
        kept.push((
            metadata.name().to_owned(),
            fields,
            opened,
            *metadata.level(),
        ));
        context
            .span(id)
            .unwrap()
            .extensions_mut()
            .insert(Place(kept.len() - 1));
    }

    fn on_record(&self, id: &Id, values: &Record<'_>, context: Context<'_, S>) {
        let span = context.span(id).unwrap();
        if let Some(Place(place)) = span.extensions().get::<Place>() {
            values.record(&mut Fields(&mut self.kept.lock().unwrap()[*place].1));
        }
    }

    fn on_enter(&self, id: &Id, context: Context<'_, S>) {
        self.step(id, &context, |kept, now| {
            kept.entered.get_or_insert(now);
        });
    }

    fn on_exit(&self, id: &Id, context: Context<'_, S>) {
        self.step(id, &context, |kept, now| kept.left = Some(now));
    }

    fn on_close(&self, id: Id, context: Context<'_, S>) {
        self.step(&id, &context, |kept, now| kept.closed = Some(now));
    }
}

/// An answer of the stand-in that counts each question that it answers.
struct Counted {
    /// What it answers.
    answer: ResponseTemplate,
    /// The questions answered so far, shared with the spans kept.
    asked: Arc<AtomicUsize>,
}

impl Respond for Counted {
    fn respond(&self, _: &Request) -> ResponseTemplate {
        self.asked.fetch_add(1, Ordering::SeqCst);
        self.answer.clone()
    }
}

/// Returns the spans kept, and the guard while which this thread's spans are kept.
fn kept() -> (Spans, DefaultGuard) {
    let spans = Spans::default();
    let guard = subscriber::set_default(tracing_subscriber::registry().with(spans.clone()));
    (spans, guard)
}

/// Returns `answers`, each counted among the questions that `spans` keeps.
fn counted(spans: &Spans, answers: Vec<(String, ResponseTemplate)>) -> Vec<(String, Counted)> {
    answers
        .into_iter()
        .map(|(at, answer)| {
            let asked = Arc::clone(&spans.asked);
            (at, Counted { answer, asked })
        })
        .collect()
}

/// Returns the span that one call to the forge at port `port` of the local machine is expected to open: its fields, those that the call knew before it asked, with `more`; the questions answered at each of its steps; and its level, `debug`, since a call outward is detail that an operator asks for, and a log line at `info` or above names what happened by an `event`, which a closed span's line does not carry.
fn called(port: u16, more: &[(&str, &str)], asked: Asked) -> Kept {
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
    (
        "GET /repos/{owner}/{repo}/pulls/{pull_number}".to_owned(),
        fields,
        asked,
        Level::DEBUG,
    )
}

/// Each pull asked is one span, inside which GitHub is asked and answers, which records the status that GitHub answered, and the failure's type where the status is no success.
///
/// Scenario: the stand-in answers the recorded open pull 18 and a 404 for the pull 2, counting each question; the forge is asked both in one call, while the test keeps the crate's spans.
///
/// Expected behavior:
/// - two spans, each at `debug`, named by its method and the template of the pull's path, `GET /repos/{owner}/{repo}/pulls/{pull_number}`, with the method, the stand-in's name and port, and that template;
/// - each is opened and first entered before its question is answered, and last left and closed after it;
/// - the first records the status 200 and no failure; the second the status 404, and `404` as the failure's type.
#[tokio::test]
async fn each_pull_asked_is_one_span_named_by_the_conventions() {
    let (spans, _guard) = kept();
    let server = answering(counted(
        &spans,
        vec![
            (path_of(18), recorded("pull-18.json")),
            (path_of(2), answer(404, &json!({"message": "Not Found"}))),
        ],
    ))
    .await;
    let port = server.address().port();
    let forge = GitHub::new(&server.uri(), None).unwrap();

    let answers = forge.read(&[pull(18), pull(2)]).await;

    assert!(answers[0].is_ok(), "{answers:?}");
    assert_eq!(
        *spans.kept.lock().unwrap(),
        vec![
            called(port, &[("http.response.status_code", "200")], Asked::one(0)),
            called(
                port,
                &[("http.response.status_code", "404"), ("error.type", "404")],
                Asked::one(1)
            ),
        ]
    );
}

/// A pull that GitHub cannot hold, and a pull after GitHub failed, are not asked, and open no span; a forge where nothing listens records the call as unreachable.
///
/// Scenario: the stand-in refuses the pull 1 with 401, counting each question; the forge is asked a pull whose repository's name holds a `?`, then the pull 1, then the pull 2, in one call, while the test keeps the crate's spans; then a forge at a port where nothing listens is asked the pull 3.
///
/// Expected behavior:
/// - the first call opens one span, the pull 1's, inside which the stand-in answers its one question, with the status 401 and `401` as the failure's type;
/// - the second opens one span, inside which the stand-in answers nothing, with no status and `unreachable` as the failure's type.
#[tokio::test]
async fn a_pull_not_asked_opens_no_span_and_one_unanswered_is_unreachable() {
    let (spans, _guard) = kept();
    let server = answering(counted(
        &spans,
        vec![(
            path_of(1),
            answer(401, &json!({"message": "Bad credentials"})),
        )],
    ))
    .await;
    let port = server.address().port();
    let odd: PullRef =
        serde_json::from_value(json!({"repository": "multistable/first?order", "number": 1}))
            .unwrap();
    let forge = GitHub::new(&server.uri(), None).unwrap();
    let nowhere = GitHub::new("http://127.0.0.1:1", None).unwrap();

    forge.read(&[odd, pull(1), pull(2)]).await;
    let asked = spans.kept.lock().unwrap().split_off(0);
    nowhere.read(&[pull(3)]).await;

    assert_eq!(
        asked,
        vec![called(
            port,
            &[("http.response.status_code", "401"), ("error.type", "401")],
            Asked::one(0)
        )]
    );
    assert_eq!(
        *spans.kept.lock().unwrap(),
        vec![called(1, &[("error.type", "unreachable")], Asked::none(1))]
    );
}
