// SPDX-License-Identifier: Apache-2.0
//! A card's holder, at each place in the log's entries that holds one, against `contracts/events.json`.

use firstorder_wire::board::Entry;
use serde_json::{Value, json};

use crate::contracts::{EVENTS, admits, definition, schema};
use crate::entries::written;

/// Each place in a payload that holds a card's holder, as its kind and its field.
const HOLDERS: [(&str, &str); 2] = [("card.created", "holder"), ("card.taken", "from")];

/// Returns each place in a payload of `root` that holds a holder, as its kind and its field.
fn holders(root: &Value) -> Vec<(&str, &str)> {
    root["$defs"]
        .as_object()
        .unwrap()
        .iter()
        .flat_map(|(kind, defined)| {
            defined["properties"]
                .as_object()
                .into_iter()
                .flatten()
                .filter(|(_, field)| field["$ref"] == "#/$defs/Holder")
                .map(move |(field, _)| (kind.as_str(), field.as_str()))
        })
        .collect()
}

/// A holder is the program, a person or no one; at each place that holds one, a reader keeps a holder of another sort, and refuses a malformed one.
///
/// Scenario: the places that hold a holder are read from the schema; each sample line of their kinds is written, then given there a holder of a sort that no program knows, one whose `who` is no text, and one with no `who`, and each is read.
///
/// Expected behavior:
/// - the places are `card.created`'s `holder` and `card.taken`'s `from`, and no other;
/// - the sample holders are written with their `who`, and the definition named for each admits it;
/// - the holder of a newer sort is admitted by the kind's definition, read, and written back as it came;
/// - that definition and the type each refuse the other two;
/// - 5 sample lines are planted so.
#[test]
fn a_holder_of_another_sort_is_kept_and_a_malformed_one_is_refused() {
    let root = schema(EVENTS);
    let mut planted = 0;

    assert_eq!(holders(&root), HOLDERS);
    for (kind, field) in HOLDERS {
        for line in written().into_iter().filter(|line| line["kind"] == kind) {
            let held = |holder: Value| {
                let mut planted = line.clone();
                planted["payload"][field] = holder;
                planted
            };
            let holder = &line["payload"][field];
            let who = holder["who"].as_str().unwrap();
            let newer = held(json!({"who": "team", "team": "night"}));
            let read: Entry = serde_json::from_value(newer.clone()).unwrap();

            assert!(admits(&definition(&root, &format!("Holder.{who}")), holder));
            assert!(
                admits(&definition(&root, kind), &newer["payload"]),
                "{newer}"
            );
            assert_eq!(serde_json::to_value(&read).unwrap(), newer);
            for malformed in [held(json!({"who": 5})), held(json!({"actor": "x"}))] {
                assert!(!admits(&definition(&root, kind), &malformed["payload"]));
                assert!(serde_json::from_value::<Entry>(malformed).is_err());
            }
            planted += 1;
        }
    }
    assert_eq!(planted, 5);
}

/// A holder of a sort that the program knows is refused without the fields of its sort.
///
/// Scenario: a sample card taken from a person is given a person with no `actor`, and is read; the definition of a person is given the same.
///
/// Expected behavior:
/// - the type refuses the line, and does not keep the person as a holder of another sort;
/// - the definition `Holder.person` refuses it.
#[test]
fn a_known_holder_without_its_fields_is_refused() {
    let root = schema(EVENTS);
    let mut line = written()
        .into_iter()
        .find(|line| line["kind"] == "card.taken" && line["payload"]["from"]["who"] == "person")
        .unwrap();
    line["payload"]["from"] = json!({"who": "person"});

    assert!(serde_json::from_value::<Entry>(line.clone()).is_err());
    assert!(!admits(
        &definition(&root, "Holder.person"),
        &line["payload"]["from"]
    ));
}
