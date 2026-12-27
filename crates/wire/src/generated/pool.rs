// SPDX-License-Identifier: Apache-2.0
//! The contracts of a pool: the work order that a claim hands its runner (of a pool), and the four calls that the runner makes.

use serde_json::{Map, Value};

use super::{KEPT, bounded, said, schema};
use crate::flow::{
    Acknowledged, ClaimAnswer, ClaimCall, RegisterCall, RetireCall, ReturnAnswer, ReturnCall,
    WorkOrder,
};

/// Returns the schema of a work order: every whole number bounded, and each set that may grow kept as the log's are.
pub(super) fn work_order() -> Map<String, Value> {
    let mut root = schema::<WorkOrder>();
    root.values_mut().for_each(bounded);
    said(root, KEPT)
}

/// Returns the definitions of a pool's four calls, what each takes and what it answers, each named for its type, beside every definition that they refer to. No union of them is published, since a call's name is its endpoint.
pub(super) fn runner() -> Map<String, Value> {
    let mut root = Map::new();
    let mut definitions = Map::new();
    for mut shape in [
        schema::<RegisterCall>(),
        schema::<ClaimCall>(),
        schema::<ClaimAnswer>(),
        schema::<ReturnCall>(),
        schema::<ReturnAnswer>(),
        schema::<RetireCall>(),
        schema::<Acknowledged>(),
    ] {
        if let Some(Value::Object(below)) = shape.shift_remove("$defs") {
            definitions.extend(below);
        }
        if let Some(draft) = shape.shift_remove("$schema") {
            root.insert("$schema".to_owned(), draft);
        }
        if let Some(Value::String(name)) = shape.shift_remove("title") {
            definitions.insert(name, Value::Object(shape));
        }
    }
    root.insert(
        "description".to_owned(),
        "What a pool's calls take and answer, each a definition named for its type.".into(),
    );
    root.insert("title".to_owned(), "PoolRunner".into());
    root.insert("$defs".to_owned(), Value::Object(definitions));
    root.values_mut().for_each(bounded);
    root
}
