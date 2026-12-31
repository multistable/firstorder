// SPDX-License-Identifier: Apache-2.0
//! What is held of a body once it is parsed, held here since a caller is given what a delivery says, and is never shown what was kept of the body to read that from.

use serde_json::{Value, json};

use super::Fields;

/// Nothing of a push's list of commits is held once the push is parsed, though whoever pushes makes it as long as they like.
///
/// Scenario: a push's body is parsed that holds the fields that the program reads and, beside them, a list of a thousand commits that each list a hundred files, the latest commit by itself, who pushed as git writes them, and, within its repository, properties that people named.
///
/// Expected behavior:
/// - what is held is the fields that the program reads, each as it was sent, and no other, in the push or within a field of it.
#[test]
fn a_push_with_a_long_list_of_commits_keeps_none_of_it() {
    let read = json!({
        "ref": "refs/heads/invented",
        "before": "1111111111111111111111111111111111111111",
        "after": "2222222222222222222222222222222222222222",
        "installation": {"id": 43},
        "repository": {"full_name": "invented-owner/invented-repository"},
        "sender": {"login": "invented-person", "type": "User"},
    });
    let commit = json!({"message": "Invented words.", "added": vec!["ab"; 100]});
    let mut sent = read.clone();
    sent["commits"] = json!(vec![commit.clone(); 1_000]);
    sent["head_commit"] = commit;
    sent["pusher"] = json!({"name": "invented-pusher"});
    sent["repository"]["custom_properties"] = json!({"invented": ["ab", "cd"]});

    assert_held(&sent, &read);
}

/// Nothing of a deployment's payload is held once the deployment is parsed, though whoever makes the deployment gives it any form and makes it as long as they like.
///
/// Scenario: a deployment's body is parsed that holds the fields that the program reads and, within its deployment, before its environment and after, a payload of a list of a hundred thousand names, and an object that has the names of fields that are read elsewhere.
///
/// Expected behavior:
/// - what is held is the fields that the program reads, each as it was sent, and no other, in the deployment or beside it.
#[test]
fn a_deployment_with_a_long_payload_keeps_none_of_it() {
    let read = json!({
        "action": "created",
        "deployment": {"environment": "invented", "sha": "1111111111111111111111111111111111111111"},
        "deployment_status": {"state": "success"},
        "installation": {"id": 43},
        "repository": {"full_name": "invented-owner/invented-repository"},
    });
    let mut sent = read.clone();
    let mut deployment = json!({"payload": vec!["ab"; 100_000]});
    let fields = deployment.as_object_mut().unwrap();
    fields.extend(read["deployment"].as_object().unwrap().clone());
    deployment["deployment"] = json!({"sha": "invented", "action": "invented"});
    sent["deployment"] = deployment;

    assert_held(&sent, &read);
}

/// Asserts that what is held of the body `sent`, once it is parsed, is `read`. The names of its fields are compared first, so that a failure is short.
fn assert_held(sent: &Value, read: &Value) {
    let Fields(held) = Fields::parse(sent.to_string().as_bytes()).unwrap();

    for name in ["", "/deployment", "/repository"] {
        assert_eq!(names(&held, name), names(read, name), "{name}");
    }
    assert_eq!(&held, read);
}

/// Returns the names of the fields of the object at `pointer` in `body`; none where there is none.
fn names<'a>(body: &'a Value, pointer: &str) -> Vec<&'a String> {
    let object = body.pointer(pointer).and_then(Value::as_object);
    object
        .into_iter()
        .flat_map(|fields| fields.keys())
        .collect()
}
