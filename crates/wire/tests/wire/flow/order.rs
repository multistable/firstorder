// SPDX-License-Identifier: Apache-2.0
//! A work order against `contracts/work-order.json`: each one goes through its schema and back as it was, and one of a shape that the program does not know is refused, not read.

use firstorder_wire::Sample;
use firstorder_wire::flow::WorkOrder;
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
