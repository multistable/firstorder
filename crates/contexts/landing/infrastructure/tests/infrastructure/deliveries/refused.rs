// SPDX-License-Identifier: Apache-2.0
//! What is refused of a read event's body, and what it may leave out, against law 19 of `docs/spec/landing.md`.

use firstorder_landing_infrastructure::deliveries::said;
use landing_domain::{PullAct, PushAct, PushedTo, ReviewAct, Said, ThreadAct};
use landing_ports::Unreadable;
use serde_json::{Value, json};

use super::bodies::{
    COMMIT, OTHER, REPOSITORY, body, commit, event, only, pull, read_events, with, without,
};

/// Returns each field that the event `name` needs, by its path: what it says is refused without it.
fn needed(name: &str) -> &'static [&'static str] {
    match name {
        "pull_request" => &[
            "action",
            "repository.full_name",
            "pull_request.number",
            "pull_request.merged",
        ],
        "pull_request_review" | "pull_request_review_comment" | "pull_request_review_thread" => {
            &["action", "repository.full_name", "pull_request.number"]
        }
        "issue_comment" => &["action", "repository.full_name", "issue.number"],
        "check_run" => &[
            "action",
            "repository.full_name",
            "check_run.head_sha",
            "check_run.name",
            "check_run.status",
            "check_run.conclusion",
        ],
        "status" => &["repository.full_name", "sha", "context", "state"],
        "push" => &["repository.full_name", "ref", "before", "after"],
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

/// Returns each field that the event `name` says where its body holds it, by its path, and that the body may leave out, since the program acts on none of them.
fn beside(name: &str) -> &'static [&'static str] {
    match name {
        "pull_request" => &["pull_request.head.sha"],
        "pull_request_review"
        | "issue_comment"
        | "pull_request_review_comment"
        | "pull_request_review_thread"
        | "push" => &["sender.login", "sender.type"],
        _ => &[],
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
/// Scenario: of the body of each event that the program reads, each field that the event needs is taken away in turn, then made null, then made an object of an invented field. Then each field that the event may leave out is made such an object.
///
/// Expected behavior:
/// - the first two are refused `Missing` and the third `Misshapen`, each with the field's path, and nothing panics;
/// - so is the last, `Misshapen`, since a body may leave the field out and not write it in another form.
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
        }
        for path in needed(name).iter().chain(beside(name)) {
            assert_refused(
                name,
                &with(name, &[(path, json!({"invented": 1}))]),
                Unreadable::Misshapen(path),
            );
        }
    }
}

/// A read event whose body names no account that did it, or one of a sort that nobody knows, or no latest commit of its pull, is said all the same, with none, since the program acts on neither and what the delivery told would be lost with it.
///
/// Scenario: of the body of each event that is said with an account or with a latest commit, the account's login, its type, the whole sender or the commit is taken away, then made null; and then the account is made one of the type `Organization`, neither a person's nor a bot's.
///
/// Expected behavior:
/// - each says what this test writes out: the pull or the push, what was done, and no account and no latest commit.
#[test]
fn an_account_and_a_latest_commit_that_a_body_leaves_out_are_said_as_none() {
    let (pull, by) = (pull(), None);
    let expected = [
        (
            "pull_request",
            Said::Pull {
                pull: pull.clone(),
                latest: None,
                act: PullAct::Merged,
            },
        ),
        (
            "pull_request_review",
            Said::Review {
                pull: pull.clone(),
                by: by.clone(),
                act: ReviewAct::Given,
            },
        ),
        (
            "issue_comment",
            Said::Comment {
                pull: pull.clone(),
                by: by.clone(),
            },
        ),
        (
            "pull_request_review_comment",
            Said::Thread {
                pull: pull.clone(),
                by: by.clone(),
                act: ThreadAct::Commented,
            },
        ),
        (
            "pull_request_review_thread",
            Said::Thread {
                pull,
                by: by.clone(),
                act: ThreadAct::Resolved,
            },
        ),
        (
            "push",
            Said::Push {
                repository: REPOSITORY.parse().unwrap(),
                to: PushedTo::Branch("invented/branch".parse().unwrap()),
                act: PushAct::Moved {
                    from: commit(OTHER),
                    to: commit(COMMIT),
                },
                by,
            },
        ),
    ];

    for (name, expected) in expected {
        let sent = name != "pull_request";
        let paths = beside(name).iter().copied();
        let left_out = paths
            .chain(sent.then_some("sender"))
            .flat_map(|path| [without(name, path), with(name, &[(path, Value::Null)])]);
        let another = sent.then(|| with(name, &[("sender.type", json!("Organization"))]));
        for body in left_out.chain(another) {
            assert_eq!(
                said(&event(name), body.to_string().as_bytes()),
                Ok(expected.clone()),
                "{name}: {body}"
            );
        }
    }
}

/// A read event is read from no field but those whose lack refuses it and those that it may leave out.
///
/// Scenario: the body of each event that the program reads is cut down to those fields; a comment's keeps also the field that tells a pull from an issue, whose lack makes the delivery unread and refuses nothing.
///
/// Expected behavior:
/// - each says what the whole body says.
#[test]
fn a_read_event_needs_no_field_but_those_whose_lack_refuses_it() {
    for name in read_events() {
        let mut paths = [needed(name), beside(name)].concat();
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
/// Scenario: a pull numbered 0; a commit one digit short, and one in capitals; a repository with no owner; a named status and an environment with an empty name; a push to a branch with an empty name, one to a name that is not whole, and one with no commit at either end; and a list of repositories that holds one with no name.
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

/// A field that is looked for in what is no object is refused by its own path.
///
/// Scenario: a deployment's body has in the place of its deployment, and a pull's in the place of the pull's head, in turn true, 7, -7, a fraction, a text and a list that holds the object that belongs there; and then null.
///
/// Expected behavior:
/// - each but null is refused `Misshapen`, with the path of the first field that is read there;
/// - null leaves out what is read there: the deployment is refused `Missing`, by the same path, and the pull is said with no latest commit, which it may leave out.
#[test]
fn a_field_that_is_looked_for_in_what_is_no_object_is_refused_by_its_path() {
    for (name, at, path) in [
        ("deployment_status", "deployment", "deployment.environment"),
        ("pull_request", "pull_request.head", "pull_request.head.sha"),
    ] {
        let object = json!([{"environment": "invented", "sha": COMMIT}]);
        for value in [
            json!(true),
            json!(7),
            json!(-7),
            json!(1.5),
            json!("invented"),
            object,
        ] {
            assert_refused(
                name,
                &with(name, &[(at, value)]),
                Unreadable::Misshapen(path),
            );
        }
    }
    let nowhere = with("deployment_status", &[("deployment", Value::Null)]);
    let missing = Unreadable::Missing("deployment.environment");
    assert_refused("deployment_status", &nowhere, missing);
    let headless = with("pull_request", &[("pull_request.head", Value::Null)]);
    assert_eq!(
        said(&event("pull_request"), headless.to_string().as_bytes()),
        Ok(Said::Pull {
            pull: pull(),
            latest: None,
            act: PullAct::Merged,
        })
    );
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
