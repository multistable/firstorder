// SPDX-License-Identifier: Apache-2.0
//! A work order against `contracts/work-order.json`: each one goes through its schema and back as it was, and one of a shape that the program does not know is refused, not read. And a signed one, which says which key signed it and keeps the text that was signed.

use firstorder_wire::Sample;
use firstorder_wire::access::{KeyId, Signature};
use firstorder_wire::flow::{SignedOrder, WorkOrder};
use serde_json::{Value, json};

use crate::contracts::{WORK_ORDER, admits, schema};

/// Returns the work order `order` as JSON writes it.
fn written(order: &WorkOrder) -> Value {
    serde_json::to_value(order).unwrap()
}

/// Each work order goes through its schema and back as it was.
///
/// Scenario: each sample work order is written, held to the committed schema, and read back: the first attempt of a build that clones one repository, and a later attempt of an investigation that goes on from an earlier one, for a reason that a newer program writes.
///
/// Expected behavior:
/// - the schema admits each;
/// - each reads back as the order that was written;
/// - the first leaves out the session's `from`, and the second writes it: the second turn's first attempt.
#[test]
fn a_work_order_goes_through_its_schema_and_back_as_it_was() {
    let root = schema(WORK_ORDER);
    let orders = WorkOrder::samples();

    for order in &orders {
        let value = written(order);

        assert!(admits(&root, &value), "{value}");
        assert_eq!(serde_json::from_value::<WorkOrder>(value).unwrap(), *order);
    }
    assert_eq!(
        orders
            .iter()
            .map(|order| written(order)["session"].get("from").cloned())
            .collect::<Vec<_>>(),
        [None, Some(json!({"turn": 2, "attempt": 1}))]
    );
}

/// A signed order says which key signed it and by which signature, or neither where one of the two is written as none is, and its text comes back byte for byte.
///
/// Scenario: a text that JSON would write in another form is signed by a key whose id is 43 times `k`, with a signature of 64 bytes, each 255, and the order is written and read back; then three of its copies are asked who signed them: one whose key's id is a character short, one whose signature is, and one whose signature is written in the alphabet that is not URL-safe.
///
/// Expected behavior:
/// - the signature is written as 85 times `_` and then `w`, 86 characters;
/// - the order reads back as it was, its text byte for byte, and names the key and the signature;
/// - each of the three names neither.
#[test]
fn a_signed_order_says_who_signed_it_and_keeps_its_text() {
    let text = "{ \"v\": 1,\t\"share\": 1.50 }";
    let key = KeyId::read(&"k".repeat(43)).unwrap();
    let signature = Signature::new([255; 64]);

    let order = SignedOrder::new(text.to_owned(), &key, &signature);
    let back: SignedOrder = serde_json::from_str(&json!(order).to_string()).unwrap();

    assert_eq!(order.signature, format!("{}w", "_".repeat(85)));
    assert_eq!((back.text.as_str(), &back), (text, &order));
    assert_eq!(back.signed_by(), Some((key, signature)));
    let odd = [
        SignedOrder {
            key: "k".repeat(42),
            ..order.clone()
        },
        SignedOrder {
            signature: "_".repeat(85),
            ..order.clone()
        },
        SignedOrder {
            signature: order.signature.replace('_', "/"),
            ..order
        },
    ];
    assert_eq!(odd.map(|order| order.signed_by()), [None, None, None]);
}

/// A work order of a shape that the program does not know is refused by its schema and by its type, never read as the shape that it knows.
///
/// Scenario: the first sample work order is written at the shapes 0, 2 and 65536, and without its shape.
///
/// Expected behavior:
/// - the schema admits none of them;
/// - the type refuses each; the shapes 0 and 2 with the message that names the shape and the one that it reads, 1.
#[test]
fn a_work_order_of_an_unknown_shape_is_refused_and_never_guessed() {
    let root = schema(WORK_ORDER);
    let order = written(&WorkOrder::samples()[0]);
    let at = |v: Value| {
        let mut order = order.clone();
        order["v"] = v;
        order
    };
    let mut unshaped = order.clone();
    unshaped.as_object_mut().unwrap().remove("v");

    for (said, value) in [
        ("0", at(json!(0))),
        ("2", at(json!(2))),
        ("65536", at(json!(65_536))),
        ("none", unshaped),
    ] {
        assert!(!admits(&root, &value), "{said}");
        let refused = serde_json::from_value::<WorkOrder>(value).unwrap_err();
        if ["0", "2"].contains(&said) {
            assert!(
                refused.to_string().starts_with(&format!(
                    "A work order of the shape {said} is not one that this program knows: it reads the shape 1."
                )),
                "{refused}"
            );
        }
    }
}
