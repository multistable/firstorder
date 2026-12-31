// SPDX-License-Identifier: Apache-2.0
//! What is held of a body once it is parsed, held here since a caller is given what a delivery says, and is never shown what was kept of the body to read that from.

use serde_json::{Value, json};

use super::Fields;

/// Nothing of a push's list of commits is held once the push is parsed, though whoever pushes makes it as long as they like, and what the program reads of a push is held whole.
///
/// Scenario: a push's body is parsed that holds the fields that the program reads and, around them, a list of a thousand commits that each list a hundred files, the latest commit by itself, and who pushed as git writes them.
///
/// Expected behavior:
/// - what is held is the fields that the program reads, each as it was sent, and no other.
#[test]
fn a_push_with_a_long_list_of_commits_keeps_none_of_it() {
    let read = json!({
        "ref": "refs/heads/invented",
        "before": "1111111111111111111111111111111111111111",
        "after": "2222222222222222222222222222222222222222",
        "installation": {"id": 43, "node_id": "invented"},
        "repository": {"id": 41, "full_name": "invented-owner/invented-repository"},
        "sender": {"login": "invented-person", "type": "User"},
    });
    let commit = json!({"message": "Invented words.", "added": vec!["ab"; 100]});
    let mut sent = json!({"commits": vec![commit.clone(); 1_000]});
    let fields = sent.as_object_mut().unwrap();
    fields.extend(read.as_object().unwrap().clone());
    sent["head_commit"] = commit;
    sent["pusher"] = json!({"name": "invented-pusher"});

    let Fields(held) = Fields::parse(sent.to_string().as_bytes()).unwrap();

    assert_eq!(names(&held), names(&read));
    assert_eq!(held, read);
}

/// Returns the names of the fields of `body`.
fn names(body: &Value) -> Vec<&String> {
    body.as_object().unwrap().keys().collect()
}
