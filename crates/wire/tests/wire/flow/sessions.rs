// SPDX-License-Identifier: Apache-2.0
//! The values of a pool's sessions against `contracts/pool-sessions.json`: each file goes through its schema and back as it was, what it may leave out reads as what it means, and a field that the program does not know is refused by its name.

use firstorder_wire::Sample;
use firstorder_wire::flow::PoolSessions;
use serde_json::{Value, json};

use crate::contracts::{POOL_SESSIONS, admits, schema};

/// Returns the first sample file as JSON writes it: every value given, and a kind with an image of its own.
fn written() -> Value {
    serde_json::to_value(PoolSessions::sample()).unwrap()
}

/// Each file goes through its schema and back as it was, and leaves out what its chart was given none of.
///
/// Scenario: the file of a pool whose chart was given every value, and the one of a pool whose chart was given its kinds alone, are written, held to the committed schema, and read back.
///
/// Expected behavior:
/// - the schema admits each, and each reads back as it was written;
/// - the second has no runtime class;
/// - a kind that runs the program's own image names none, and one that may not write its root says nothing of it.
#[test]
fn a_file_of_values_goes_through_its_schema_and_back_as_it_was() {
    let root = schema(POOL_SESSIONS);
    let files = PoolSessions::samples();

    for file in &files {
        let value = serde_json::to_value(file).unwrap();

        assert!(admits(&root, &value), "{value}");
        let read: PoolSessions = serde_json::from_value(value).unwrap();
        assert_eq!(read, *file);
    }
    let bare = serde_json::to_value(&files[1]).unwrap();
    assert_eq!(bare.get("runtime_class"), None);
    assert_eq!(
        bare["kinds"],
        json!({
            "build": {
                "account": "the-build-account",
                "cpu": "2",
                "memory": "8Gi",
                "scratch": "20Gi",
                "secrets": ["model", "packages"],
            },
            "investigate": {
                "account": "the-investigate-account",
                "image": "registry.example/sessions/investigate",
                "cpu": "2",
                "memory": "8Gi",
                "scratch": "20Gi",
                "secrets": [],
                "writable_root": true,
            },
        })
    );
}

/// A field that the program does not know is refused by its name, wherever it stands, so that a file of a newer chart is never half read.
///
/// Scenario: a field of a name that is misspelt is added to the file, to its kinds, to one kind, and to a toleration, one at a time.
///
/// Expected behavior:
/// - the schema admits none of the four;
/// - the type refuses each, and names the field.
#[test]
fn a_field_that_is_not_known_is_refused_by_its_name() {
    let root = schema(POOL_SESSIONS);

    for place in ["", "/kinds", "/kinds/build", "/tolerations/0"] {
        let mut file = written();
        file.pointer_mut(place).unwrap()["writable_rot"] = json!(true);

        let read = serde_json::from_value::<PoolSessions>(file.clone());

        let refused = read.map_or_else(|error| error.to_string(), |_| "nothing".to_owned());
        assert!(
            refused.starts_with("unknown field `writable_rot`"),
            "{place}: {refused}"
        );
        assert!(!admits(&root, &file), "{place}");
    }
}

/// A value that every file says is refused where it is left out, and never taken for none, so that a chart that loses one is found as its file is read.
///
/// Scenario: each field that the file states always is taken out of it, one at a time: the program's image, the kinds, one kind, the node's labels, the tolerations and the annotations; and then a kind's account, its share of the node and its Secrets.
///
/// Expected behavior:
/// - the schema and the type each refuse every one.
#[test]
fn a_value_that_every_file_says_is_refused_where_it_is_left_out() {
    let root = schema(POOL_SESSIONS);

    for (place, field) in [
        ("", "image"),
        ("", "kinds"),
        ("/kinds", "investigate"),
        ("", "node_selector"),
        ("", "tolerations"),
        ("", "annotations"),
        ("/kinds/build", "account"),
        ("/kinds/build", "cpu"),
        ("/kinds/build", "memory"),
        ("/kinds/build", "scratch"),
        ("/kinds/build", "secrets"),
    ] {
        let mut file = written();
        let held = file.pointer_mut(place).unwrap().as_object_mut().unwrap();
        held.remove(field).unwrap();

        assert!(!admits(&root, &file), "{field}");
        let read = serde_json::from_value::<PoolSessions>(file);
        assert!(read.is_err(), "{field}");
    }
}
