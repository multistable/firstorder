// SPDX-License-Identifier: Apache-2.0
//! The etag of an object, against digests worked out by another program from the text that the item's doc states.

use std::collections::BTreeSet;

use firstorder_board_domain::etag;
use serde_json::{Value, json};
use wire::object::{Generation, Id, ManagedBy};

/// Returns the etag of the object `id` of `collection`, at the generation `n`, managed as `manager` writes it, whose spec is `spec`, as JSON writes it; null where it has none.
fn asked(collection: &str, id: &str, n: u64, manager: &Value, spec: &Value) -> Value {
    let id: Id = id.parse().unwrap();
    let manager: Option<ManagedBy> = serde_json::from_value(manager.clone()).unwrap();
    let generation = Generation::try_from(n).unwrap();
    json!(etag(collection, &id, generation, manager.as_ref(), spec))
}

/// An object's etag is the digest of its canonical text, whatever order its spec is written in.
///
/// Scenario: the etags of two objects are asked: settings with an empty spec, at generation 1, managed by hand; and settings that give two fields, not in the order of their names, at generation 3, managed by a Terraform workspace. The expected digests are `shasum`'s, of `{"collection":"settings","generation":1,"id":"settings","manager":null,"spec":{}}` and of the second's text in the same form.
///
/// Expected behavior:
/// - each is the digest of its text.
#[test]
fn an_etag_is_the_digest_of_the_objects_canonical_text() {
    let by_hand = asked("settings", "settings", 1, &Value::Null, &json!({}));
    let managed = asked(
        "settings",
        "settings",
        3,
        &json!({"manager": "terraform", "id": "infra-main"}),
        &json!({"working_days": ["monday", "tuesday"], "unseen_ask_after_hours": 4}),
    );

    assert_eq!(
        by_hand,
        "7668845dc19c0b4412a6401fb935e8a47f6a566c54727a7cd1dbad265e609ba7"
    );
    assert_eq!(
        managed,
        "6223b3aa9998215e240499f084f99f5b4c7801be29a4d299ac2604a27e053a45"
    );
}

/// Objects that differ in their collection, their id, their generation, their manager or their spec have etags that differ.
///
/// Scenario: the etag of one object is asked, and then of that object with each of the five changed alone, its manager as one of the same kind with another id.
///
/// Expected behavior:
/// - the six etags are six.
#[test]
fn an_etag_tells_objects_that_differ_in_any_of_the_five() {
    let manager = json!({"manager": "terraform", "id": "infra-main"});
    let other = json!({"manager": "terraform", "id": "infra-other"});
    let (spec, changed) = (json!({"zone": "UTC"}), json!({"zone": "Europe/London"}));

    let etags: BTreeSet<String> = [
        asked("tags", "paused", 2, &manager, &spec),
        asked("boards", "paused", 2, &manager, &spec),
        asked("tags", "held", 2, &manager, &spec),
        asked("tags", "paused", 3, &manager, &spec),
        asked("tags", "paused", 2, &other, &spec),
        asked("tags", "paused", 2, &manager, &changed),
    ]
    .iter()
    .map(Value::to_string)
    .collect();

    assert_eq!(etags.len(), 6, "{etags:?}");
}

/// A spec that has no canonical text has no etag, so that none is worked out from a number that a reader would round.
///
/// Scenario: etags are asked of specs that hold a fraction, and a whole number at 2^53 − 1 and past it.
///
/// Expected behavior:
/// - the fraction and the number past the bound have none, and the number at it has one.
#[test]
fn a_spec_with_no_canonical_text_has_no_etag() {
    let of = |number: Value| {
        let spec = json!({ "number": number });
        asked("settings", "settings", 1, &Value::Null, &spec)
    };

    assert_eq!(of(json!(0.5)), Value::Null);
    assert_eq!(of(json!(9_007_199_254_740_992_u64)), Value::Null);
    assert!(of(json!(9_007_199_254_740_991_u64)).is_string());
}
