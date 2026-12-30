// SPDX-License-Identifier: Apache-2.0
//! What is refused of a read event's body, against law 19 of `docs/spec/landing.md`.

use firstorder_landing_infrastructure::deliveries::said;
use landing_ports::Unreadable;
use serde_json::{Value, json};

use super::bodies::{body, event, only, read_events, with, without};

/// Returns each field that the event `name` needs, by its path.
fn needed(name: &str) -> &'static [&'static str] {
    match name {
        "pull_request" => &[
            "action",
            "repository.full_name",
            "pull_request.number",
            "pull_request.head.sha",
            "pull_request.merged",
        ],
        "pull_request_review" | "pull_request_review_comment" | "pull_request_review_thread" => &[
            "action",
            "repository.full_name",
            "pull_request.number",
            "sender.login",
            "sender.type",
        ],
        "issue_comment" => &[
            "action",
            "repository.full_name",
            "issue.number",
            "sender.login",
            "sender.type",
        ],
        "check_run" => &[
            "action",
            "repository.full_name",
            "check_run.head_sha",
            "check_run.name",
            "check_run.status",
            "check_run.conclusion",
        ],
        "status" => &["repository.full_name", "sha", "context", "state"],
        "push" => &[
            "repository.full_name",
            "ref",
            "before",
            "after",
            "sender.login",
            "sender.type",
        ],
        "deployment_status" => &[
            "action",
            "repository.full_name",
            "deployment.sha",
            "deployment.environment",
            "deployment_status.state",
        ],
        "installation" => &["action", "installation.id"],
        "installation_repositories" => &[
            "action",
            "installation.id",
            "repositories_added",
            "repositories_removed",
        ],
        other => panic!("no field is listed for `{other}`"),
    }
}

/// Asserts that the delivery of the event `name` whose body is `body` is refused as `refused`.
fn assert_refused(name: &str, body: &Value, refused: Unreadable) {
    assert_eq!(
        said(&event(name), body.to_string().as_bytes()),
        Err(refused),
        "{name}: {body}"
    );
}

/// A read event whose body lacks a field that it needs, or holds it as another type, is refused by the field's path.
///
/// Scenario: of the body of each event that the program reads, each field that the event needs is taken away in turn, then made null, then made an object of an invented field. Then the whole sender is taken away from each event that is said with the account that did it.
///
/// Expected behavior:
/// - the first two are refused `Missing` and the third `Misshapen`, each with the field's path, and nothing panics;
/// - each event with no sender is refused `Missing`, with the path of the sender's login, a push and a thread as the others.
#[test]
fn a_read_event_is_refused_by_the_path_of_the_field_that_it_lacks() {
    for name in read_events() {
        for path in needed(name) {
            assert_refused(name, &without(name, path), Unreadable::Missing(path));
            assert_refused(
                name,
                &with(name, &[(path, Value::Null)]),
                Unreadable::Missing(path),
            );
            assert_refused(
                name,
                &with(name, &[(path, json!({"invented": 1}))]),
                Unreadable::Misshapen(path),
            );
        }
    }
    for name in [
        "pull_request_review",
        "issue_comment",
        "pull_request_review_comment",
        "pull_request_review_thread",
        "push",
    ] {
        assert_refused(
            name,
            &without(name, "sender"),
            Unreadable::Missing("sender.login"),
        );
    }
}

/// A read event needs no field but those whose lack refuses it.
///
/// Scenario: the body of each event that the program reads is cut down to the fields that the event needs; a comment's keeps also the field that tells a pull from an issue, whose lack makes the delivery unread and refuses nothing.
///
/// Expected behavior:
/// - each says what the whole body says.
#[test]
fn a_read_event_needs_no_field_but_those_whose_lack_refuses_it() {
    for name in read_events() {
        let mut paths = needed(name).to_vec();
        if name == "issue_comment" {
            paths.push("issue.pull_request");
        }
        let least = only(name, &paths);

        assert_eq!(
            said(&event(name), least.to_string().as_bytes()),
            said(&event(name), body(name).to_string().as_bytes()),
            "{name}: {least}"
        );
    }
}

/// A field that is of its type and not of its form is refused by its path.
///
/// Scenario: a pull numbered 0; a commit one digit short, and one in capitals; a repository with no owner; a sender that is neither a person nor a bot; a named status and an environment with an empty name; a push to a branch with an empty name, one to a name that is not whole, and one with no commit at either end; and a list of repositories that holds one with no name.
///
/// Expected behavior:
/// - each is refused `Misshapen`, with the field's path, and the push with no commit by its `after`.
#[test]
fn a_field_of_another_form_is_refused_by_its_path() {
    let none = "0".repeat(40);

    for (name, path, value) in [
        ("pull_request", "pull_request.number", json!(0)),
        ("status", "sha", json!("1".repeat(39))),
        ("push", "after", json!("A".repeat(40))),
        ("status", "repository.full_name", json!("invented")),
        ("push", "sender.type", json!("Organization")),
        ("status", "context", json!("")),
        ("deployment_status", "deployment.environment", json!("")),
        ("push", "ref", json!("refs/heads/")),
        ("push", "ref", json!("invented")),
        (
            "installation_repositories",
            "repositories_added",
            json!([{"name": "invented"}]),
        ),
    ] {
        assert_refused(
            name,
            &with(name, &[(path, value)]),
            Unreadable::Misshapen(path),
        );
    }
    let nowhere = with("push", &[("before", json!(none)), ("after", json!(none))]);
    assert_refused("push", &nowhere, Unreadable::Misshapen("after"));
}

/// A refusal quotes nothing of the body, and a body that is no JSON object is refused whatever the event.
///
/// Scenario: a status whose commit is an invented text is read; then each event that the program reads, and an invented one, with a list as its body, and with a form's text that holds a whole body.
///
/// Expected behavior:
/// - the first is refused in the one sentence that names the field alone;
/// - every other is refused `NoObject`.
#[test]
fn a_refusal_quotes_nothing_and_a_body_that_is_no_object_is_refused() {
    let unfit = with("status", &[("sha", json!("invented words"))]);
    let refused = said(&event("status"), unfit.to_string().as_bytes()).unwrap_err();

    assert_eq!(
        refused.to_string(),
        "The delivery's `sha` is not of the form that the program reads."
    );
    for name in read_events().into_iter().chain(["invented_event"]) {
        let form = format!("payload={}", body("status"));
        for text in ["[]", form.as_str()] {
            assert_eq!(
                said(&event(name), text.as_bytes()),
                Err(Unreadable::NoObject),
                "{name}: {text}"
            );
        }
    }
}
