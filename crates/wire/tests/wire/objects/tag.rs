// SPDX-License-Identifier: Apache-2.0
//! A tag as an object, against `contracts/tags.json`: its spec, which is written as the policy's file writes it, and each value in force that it leaves out.

use firstorder_wire::Sample;
use firstorder_wire::object::Object;
use firstorder_wire::policy::Tag;
use serde_json::{Value, json};

use crate::contracts::{TAGS, admits, definition, schema};

/// Returns each sample tag as an object, as JSON writes it.
fn written() -> Vec<Value> {
    let samples = Object::<Tag>::samples();
    samples
        .iter()
        .map(|object| serde_json::to_value(object).unwrap())
        .collect()
}

/// The contract of the tags admits each sample, and each reads back as it was written: a tag is one shape in the policy's file and in the object.
///
/// Scenario: the samples, which are the tags of the policy's tests as objects, are each written, checked against the definition `Tag` of the contract and read again; the spec of `channel-night`, which gives every field, is read whole, and then that of `good-first`, which gives its meaning alone.
///
/// Expected behavior:
/// - they are the six tags, in the order of their ids; each is admitted by the contract, and reads as the one that was written;
/// - the first spec is what this test writes out, field by field, as the file of the policy's tests gives it;
/// - the second is its meaning and nothing else.
#[test]
fn a_tags_spec_is_written_as_the_policy_writes_it() {
    let contract = definition(&schema(TAGS), "Tag");
    let (samples, written) = (Object::<Tag>::samples(), written());

    for (value, object) in written.iter().zip(&samples) {
        assert!(admits(&contract, value), "{value}");
        assert_eq!(
            &serde_json::from_value::<Object<Tag>>(value.clone()).unwrap(),
            object
        );
    }
    let ids: Vec<&Value> = written.iter().map(|object| &object["id"]).collect();
    assert_eq!(
        ids,
        [
            "channel-manual",
            "channel-night",
            "good-first",
            "paused",
            "product",
            "quarantined"
        ]
    );
    assert_eq!(
        written[1]["spec"],
        json!({
            "means": "Created by last night's run, which went red.",
            "group": "channel",
            "set_by": ["kind:investigate", "actor:night"],
            "route": {"lead": "ada@example.com", "cap_per_day": 5},
            "type": {"is": "bug", "gated": false},
            "accept": {"by": "creator", "actors": ["night"]},
            "hold": {"what": "writes"},
            "runner": {
                "model": "a-model",
                "fallback": "another-model",
                "effort": "high",
                "steps": 200,
                "fake": true,
                "runs_as": "tracker-writer",
            },
            "scope": {"repos": ["website"], "paths": ["docs/**"]},
            "require": [
                {"check": "mockups", "before": "brief"},
                {"status": "design-review", "repository": "multistable/site", "before": "merge"},
            ],
        })
    );
    assert_eq!(
        written[2]["spec"],
        json!({"means": "A small change for a newcomer."})
    );
}

/// A tag's defaults say what puts a value in force where the tag is silent, and nothing of a field whose absence means that the tag has no such effect.
///
/// Scenario: the defaults of `channel-night`, which gives every field, and of `good-first`, which gives its meaning alone, are read.
///
/// Expected behavior:
/// - the first has none;
/// - the second's are its `require` and its `set_by`, each an empty list from `binary`, and no other field.
#[test]
fn a_tags_defaults_say_what_is_in_force_where_it_is_silent() {
    let written = written();

    let none = json!({"value": [], "from": "binary"});
    assert_eq!(written[1]["defaults"], json!({}));
    assert_eq!(
        written[2]["defaults"],
        json!({"require": none, "set_by": none})
    );
}

/// The contract says how whoever may set a tag is written, and admits what the type reads.
///
/// Scenario: texts are given to the contract's definition `Setter`, and read in a tag: a kind of session, an actor, a word with no part before it, a part that is neither of the two, and a part with nothing after it.
///
/// Expected behavior:
/// - the first two are admitted and read;
/// - each of the others is refused by both.
#[test]
fn the_contract_admits_the_setters_that_a_tag_reads() {
    let contract = definition(&schema(TAGS), "Setter");

    for (text, reads) in [
        ("kind:investigate", true),
        ("actor:night", true),
        ("night", false),
        ("role:night", false),
        ("actor:", false),
    ] {
        let tag = json!({"means": "A tag.", "set_by": [text]});
        assert_eq!(serde_json::from_value::<Tag>(tag).is_ok(), reads, "{text}");
        assert_eq!(admits(&contract, &json!(text)), reads, "{text}");
    }
}
