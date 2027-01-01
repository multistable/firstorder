// SPDX-License-Identifier: Apache-2.0
//! What landing gives the span of each of its questions to GitHub: the template of the question's path, and none of the names that the path holds. What the span of every call outward records, and that the question is asked inside it, is held by the tests of the crate `outward`.

use std::fmt::Debug;
use std::sync::{Arc, Mutex};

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

use crate::stand_in::{answers, in_memory, pull};

/// The crate's own target: its spans, and no dependency's.
const OURS: &str = "firstorder_landing_infrastructure";

/// One span: its name, and each value that it recorded, by its field's name and as text.
type Kept = (&'static str, Vec<(String, String)>);

/// A layer that keeps each span of the crate's own target, in the order opened. A test opens one at a time.
#[derive(Clone, Default)]
struct Spans(Arc<Mutex<Vec<Kept>>>);

/// Writes each field that is given a value to what a span recorded.
struct Fields<'a>(&'a mut Vec<(String, String)>);

impl Visit for Fields<'_> {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.0.push((field.name().to_owned(), value.to_owned()));
    }

    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        self.0.push((field.name().to_owned(), format!("{value:?}")));
    }
}

impl<S: Subscriber + for<'a> LookupSpan<'a>> Layer<S> for Spans {
    fn on_new_span(&self, attributes: &Attributes<'_>, _: &Id, _: Context<'_, S>) {
        let metadata = attributes.metadata();
        if metadata.target().starts_with(OURS) {
            let mut recorded = Vec::new();
            attributes.record(&mut Fields(&mut recorded));
            self.0.lock().unwrap().push((metadata.name(), recorded));
        }
    }

    fn on_record(&self, id: &Id, values: &Record<'_>, context: Context<'_, S>) {
        let span = context.span(id).unwrap();
        if span.metadata().target().starts_with(OURS) {
            let mut kept = self.0.lock().unwrap();
            values.record(&mut Fields(&mut kept.last_mut().unwrap().1));
        }
    }
}

/// Returns the spans kept, and the guard while which this thread's spans are kept.
fn kept() -> (Spans, DefaultGuard) {
    let spans = Spans::default();
    let guard = subscriber::set_default(tracing_subscriber::registry().with(spans.clone()));
    (spans, guard)
}

/// Each question to GitHub is one span, named by its method and the template of its path, and no span holds a name that the question asks of.
///
/// Scenario: a forge asks a stand-in for the pull 18 of `multistable/firstorder`, for the pulls of that repository's branch `reminder`, for what stands on the pull 18, and whether `ada` may write there, each answered 404, while the test keeps the crate's spans.
///
/// Expected behavior:
/// - four spans, in the order asked, each named by its question's method and its path's template, which it records;
/// - none of them records anything that holds the repository's owner or its name, the pull's number, the branch or the person.
#[tokio::test]
async fn each_question_is_one_span_named_by_its_template_and_by_no_name() {
    let (_server, forge) = in_memory(vec![answers("404 Not Found", "", "{}"); 4]);
    let (spans, _guard) = kept();
    let repository = pull(18).repository;

    forge.read(&[pull(18)]).await;
    let _ = forge
        .of_branch(&repository, &"reminder".parse().unwrap())
        .await;
    let _ = forge.on(&pull(18)).await;
    let _ = forge.may_write(&repository, &"ada".parse().unwrap()).await;

    let kept = spans.0.lock().unwrap();
    let names: Vec<&str> = kept.iter().map(|(name, _)| *name).collect();
    assert_eq!(
        names,
        [
            "GET /repos/{owner}/{repo}/pulls/{pull_number}",
            "GET /repos/{owner}/{repo}/pulls",
            "POST /graphql",
            "GET /repos/{owner}/{repo}/collaborators/{username}/permission",
        ]
    );
    for (name, recorded) in kept.iter() {
        let (_, template) = name.split_once(' ').unwrap();
        let recorded_template = ("url.template".to_owned(), template.to_owned());
        assert!(recorded.contains(&recorded_template), "{recorded:?}");
        for asked_of in ["multistable", "firstorder", "18", "reminder", "ada"] {
            assert!(
                !recorded.iter().any(|(_, value)| value.contains(asked_of)),
                "{asked_of} in {recorded:?}"
            );
        }
    }
}

/// A pull that GitHub cannot hold, and a pull after GitHub failed, are not asked, and open no span.
///
/// Scenario: a stand-in refuses a question with 401, and would answer two more; the forge is asked a pull whose repository's name holds a `?`, then the pull 1, then the pull 2, in one call, while the test keeps the crate's spans.
///
/// Expected behavior:
/// - one span is opened, the pull 1's, and the stand-in heard one question, for that pull.
#[tokio::test]
async fn a_pull_that_is_not_asked_opens_no_span() {
    let (mut server, forge) = in_memory(vec![answers("401 Unauthorized", "", "{}"); 3]);
    let (spans, _guard) = kept();
    let odd: PullRef =
        serde_json::from_value(json!({"repository": "multistable/first?order", "number": 1}))
            .unwrap();

    forge.read(&[odd, pull(1), pull(2)]).await;

    let kept = spans.0.lock().unwrap();
    let names: Vec<&str> = kept.iter().map(|(name, _)| *name).collect();
    assert_eq!(names, ["GET /repos/{owner}/{repo}/pulls/{pull_number}"]);
    let heard = server.heard();
    assert_eq!(heard.len(), 1);
    assert!(
        heard[0].starts_with("GET /repos/multistable/firstorder/pulls/1 "),
        "{heard:?}"
    );
}
