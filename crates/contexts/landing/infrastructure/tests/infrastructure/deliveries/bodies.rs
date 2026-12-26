// SPDX-License-Identifier: Apache-2.0
//! A body for each event that the program reads, in the shape that GitHub's documentation gives it, written by hand with invented names.
//!
//! Each holds the fields that the program reads, and, where a field beside one of them could be taken for it, that field too, with another value.

use landing_domain::EventName;
use serde_json::{Value, json};
use wire::landing::{Account, Commit, PullRef};

/// The repository of every body that is of one.
pub(super) const REPOSITORY: &str = "invented-owner/invented-repository";

/// The commit that a body is of; of a push, the one that it came to.
pub(super) const COMMIT: &str = "1111111111111111111111111111111111111111";

/// The commit that a push was from, and in every other body one beside [`COMMIT`].
pub(super) const OTHER: &str = "2222222222222222222222222222222222222222";

/// Each event that the program reads.
pub(super) const EVENTS: [&str; 11] = [
    "pull_request",
    "pull_request_review",
    "issue_comment",
    "pull_request_review_comment",
    "pull_request_review_thread",
    "check_run",
    "status",
    "push",
    "deployment_status",
    "installation",
    "installation_repositories",
];

/// Returns the body of the event `event`, one of [`EVENTS`].
pub(super) fn body(event: &str) -> Value {
    let repository = json!({"id": 41, "name": "invented-repository", "full_name": REPOSITORY});
    let sender = json!({"login": "invented-person", "id": 42, "type": "User"});
    let on_pull = json!({
        "number": 7,
        "user": {"login": "invented-author", "type": "User"},
        "head": {"ref": "invented-branch", "sha": COMMIT},
        "base": {"ref": "main", "sha": OTHER},
    });
    match event {
        "pull_request" => {
            let mut pull = on_pull;
            pull["merged"] = json!(true);
            pull["merge_commit_sha"] = json!(OTHER);
            json!({"action": "closed", "number": 7, "pull_request": pull, "repository": repository, "sender": sender})
        }
        "pull_request_review" => json!({
            "action": "submitted",
            "review": {"user": {"login": "invented-reviewer", "type": "User"}, "body": "Invented words.", "state": "approved"},
            "pull_request": on_pull, "repository": repository, "sender": sender,
        }),
        "issue_comment" => json!({
            "action": "created",
            "issue": {"number": 7, "pull_request": {"url": "https://example.com/7"}},
            "comment": {"user": {"login": "invented-commenter", "type": "User"}, "body": "Invented words."},
            "repository": repository, "sender": sender,
        }),
        "pull_request_review_comment" => json!({
            "action": "created",
            "comment": {"user": {"login": "invented-commenter", "type": "User"}, "body": "Invented words."},
            "pull_request": on_pull, "repository": repository, "sender": sender,
        }),
        "pull_request_review_thread" => json!({
            "action": "resolved", "thread": {"comments": []},
            "pull_request": on_pull, "repository": repository, "sender": sender,
        }),
        "check_run" => json!({
            "action": "completed",
            "check_run": {"name": "invented / check", "head_sha": COMMIT, "status": "completed", "conclusion": "success", "check_suite": {"head_sha": OTHER}},
            "repository": repository, "sender": sender,
        }),
        "status" => json!({
            "sha": COMMIT, "name": REPOSITORY, "context": "invented / status", "state": "success",
            "repository": repository, "sender": sender,
        }),
        "push" => json!({
            "ref": "refs/heads/invented/branch", "before": OTHER, "after": COMMIT, "head_commit": {"id": COMMIT},
            "pusher": {"name": "invented-pusher", "email": "pusher@example.com"},
            "repository": repository, "sender": sender,
        }),
        "deployment_status" => json!({
            "action": "created",
            "deployment": {"sha": COMMIT, "ref": "main", "environment": "invented environment"},
            "deployment_status": {"state": "success"},
            "repository": repository, "sender": sender,
        }),
        "installation" => {
            json!({"action": "created", "installation": {"id": 43, "app_id": 44}, "sender": sender})
        }
        "installation_repositories" => json!({
            "action": "added",
            "installation": {"id": 43, "app_id": 44},
            "repositories_added": [repository, {"full_name": "invented-owner/another"}],
            "repositories_removed": [{"full_name": "invented-owner/gone"}],
            "sender": sender,
        }),
        other => panic!("no body is written for `{other}`"),
    }
}

/// Returns the body of the event `event` with each field of `changed`, a path and a value, holding that value.
pub(super) fn with(event: &str, changed: &[(&str, Value)]) -> Value {
    let mut body = body(event);
    for (path, value) in changed {
        *body.pointer_mut(&pointer(path)).expect(path) = value.clone();
    }
    body
}

/// Returns the body of the event `event` without the field at `path`.
pub(super) fn without(event: &str, path: &str) -> Value {
    let mut body = body(event);
    let (parent, name) = path.rsplit_once('.').unwrap_or(("", path));
    let holder = body.pointer_mut(&pointer(parent)).expect(path);
    holder.as_object_mut().unwrap().remove(name).expect(path);
    body
}

/// Returns the body of the event `event` with the fields at `paths` alone.
pub(super) fn only(event: &str, paths: &[&str]) -> Value {
    let whole = body(event);
    let mut kept = json!({});
    for path in paths {
        let field = path
            .split('.')
            .fold(&mut kept, |holder, name| &mut holder[name]);
        *field = whole.pointer(&pointer(path)).expect(path).clone();
    }
    kept
}

/// Returns the JSON pointer of the field at `path`, whose names are parted by full stops; the empty path is the whole body's.
fn pointer(path: &str) -> String {
    if path.is_empty() {
        return String::new();
    }
    format!("/{}", path.replace('.', "/"))
}

/// Returns the name `text` of an event.
pub(super) fn event(text: &str) -> EventName {
    EventName::read(text).unwrap()
}

/// Returns the pull that each body of a pull is of.
pub(super) fn pull() -> PullRef {
    format!("{REPOSITORY}#7").parse().unwrap()
}

/// Returns the commit `text`.
pub(super) fn commit(text: &str) -> Commit {
    text.parse().unwrap()
}

/// Returns the account that each body has as its sender.
pub(super) fn sender() -> Account {
    Account::Person("invented-person".parse().unwrap())
}
