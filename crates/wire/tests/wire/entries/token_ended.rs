// SPDX-License-Identifier: Apache-2.0
//! The line of a token's end, `token.ended`, against `contracts/events.json`: what it says of each type (of a token), and that it has no field for the token's text or its hash.

use std::collections::BTreeSet;

use firstorder_wire::Sample;
use firstorder_wire::access::TokenEnded;
use serde_json::{Value, json};

use crate::contracts::{EVENTS, admits, definition, schema};

/// The kind of the line.
const KIND: &str = "token.ended";

/// The line of a token's end says the token by its id, its type and whose it was, an actor or a pool, and nothing else; and a reader keeps it where its type is one that no program knows yet.
///
/// Scenario: each sample of `token.ended` is written as JSON, held to the committed definition of its kind and read again, and so is the first with the type `gateway`; and the fields that the definition states, and those that it requires, are read.
///
/// Expected behavior:
/// - a laptop's and an automation's say their actor and no pool, and a pool's its pool and no actor, with no null;
/// - the definition states those four fields and no other, and requires the token and the type;
/// - the definition admits each, which reads back as its sample, and the one of the unknown type, which is written back as it came.
#[test]
fn a_tokens_end_says_its_id_its_type_and_whose_it_was_and_nothing_else() {
    let root = schema(EVENTS);
    let samples = TokenEnded::samples();
    let written: Vec<Value> = samples
        .iter()
        .map(|ended| serde_json::to_value(ended).unwrap())
        .collect();
    let id = |n: u8| format!("00000000-0000-0000-0000-{n:012}");
    let mut newer = written[0].clone();
    newer["type"] = json!("gateway");
    let fields = |list: &Value| -> BTreeSet<String> {
        match list {
            Value::Object(stated) => stated.keys().cloned().collect(),
            Value::Array(named) => named
                .iter()
                .map(|name| name.as_str().unwrap().to_owned())
                .collect(),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => BTreeSet::new(),
        }
    };

    assert_eq!(
        written,
        [
            json!({"token": id(7), "type": "laptop", "actor": id(4)}),
            json!({"token": id(8), "type": "pool", "pool": "main"}),
            json!({"token": id(9), "type": "automation", "actor": id(5)}),
        ]
    );
    assert_eq!(
        fields(&root["$defs"][KIND]["properties"]),
        ["actor", "pool", "token", "type"].map(str::to_owned).into()
    );
    assert_eq!(
        fields(&root["$defs"][KIND]["required"]),
        ["token", "type"].map(str::to_owned).into()
    );
    for line in written.iter().chain([&newer]) {
        assert!(admits(&definition(&root, KIND), line), "{line}");
        let read: TokenEnded = serde_json::from_value(line.clone()).unwrap();
        assert_eq!(&serde_json::to_value(&read).unwrap(), line);
    }
    assert_eq!(
        serde_json::from_value::<Vec<TokenEnded>>(json!(written)).unwrap(),
        samples
    );
}
