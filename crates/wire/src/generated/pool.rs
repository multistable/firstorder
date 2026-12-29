// SPDX-License-Identifier: Apache-2.0
//! The contracts of a pool: the work order that a claim hands its runner (of a pool), the four calls that the runner makes, and the bodies of the arrivals that the inbox holds of its attempts.

use serde_json::{Map, Value};

use super::{KEPT, bounded, said, schema};
use crate::flow::{
    Acknowledged, ClaimAnswer, ClaimCall, ClaimedArrival, GoneArrival, RegisterCall, RetireCall,
    ReturnAnswer, ReturnArrival, ReturnCall, WorkOrder,
};

/// Returns the schema of a work order: every whole number bounded, and each set that may grow kept as the log's are.
pub(super) fn work_order() -> Map<String, Value> {
    let mut root = schema::<WorkOrder>();
    root.values_mut().for_each(bounded);
    said(root, KEPT)
}

/// Returns the definitions of a pool's four calls, what each takes and what it answers. No union of them is published, since a call's name is its endpoint.
pub(super) fn runner() -> Map<String, Value> {
    defined(
        "PoolRunner",
        "What a pool's calls take and answer, each a definition named for its type.",
        [
            schema::<RegisterCall>(),
            schema::<ClaimCall>(),
            schema::<ClaimAnswer>(),
            schema::<ReturnCall>(),
            schema::<ReturnAnswer>(),
            schema::<RetireCall>(),
            schema::<Acknowledged>(),
        ],
    )
}

/// Returns the definitions of the bodies of an attempt's arrivals, each set that may grow kept as the log's are. No union of them is published, since an arrival's kind says which its body is.
pub(super) fn arrivals() -> Map<String, Value> {
    let root = defined(
        "AttemptArrivals",
        "The bodies of an attempt's arrivals in the inbox, each a definition named for its type. The arrival's kind says which it is: `claimed`, `ClaimedArrival`; `gone`, `GoneArrival`; `return`, `ReturnArrival`.",
        [
            schema::<ClaimedArrival>(),
            schema::<GoneArrival>(),
            schema::<ReturnArrival>(),
        ],
    );
    said(root, KEPT)
}

/// Returns a contract titled `title` that `says` what it holds: the definition of each of `shapes`, named for its type, beside every definition that they refer to, every whole number bounded.
fn defined<const N: usize>(
    title: &str,
    says: &str,
    shapes: [Map<String, Value>; N],
) -> Map<String, Value> {
    let mut root = Map::new();
    let mut definitions = Map::new();
    for mut shape in shapes {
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
    root.insert("description".to_owned(), says.into());
    root.insert("title".to_owned(), title.into());
    root.insert("$defs".to_owned(), Value::Object(definitions));
    root.values_mut().for_each(bounded);
    root
}
