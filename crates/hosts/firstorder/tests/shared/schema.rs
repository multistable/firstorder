// SPDX-License-Identifier: Apache-2.0
//! The one check of an answer or a saying against its committed schema, which every test of the host makes: the built program's, and the program's own.

use serde_json::Value;

/// The contract of a refusal, which each contract that holds a refusal refers to, as the repository holds it.
const REFUSAL: &str = include_str!("../../../../../contracts/refusal.json");

/// The contract of a card view, which that of a turn host refers to for the card that a turn is told, as the repository holds it.
const CARD_VIEW: &str = include_str!("../../../../../contracts/card-view.json");

/// Returns whether the committed schema `schema` admits `answer`, reading [`REFUSAL`] and [`CARD_VIEW`] where `schema` refers to them.
pub(crate) fn admitted(schema: &str, answer: &Value) -> bool {
    let schema: Value = serde_json::from_str(schema).unwrap();
    let shared = |text| jsonschema::Resource::from_contents(serde_json::from_str(text).unwrap());
    let registry = jsonschema::Registry::new()
        .add("json-schema:///refusal.json", shared(REFUSAL))
        .unwrap()
        .add("json-schema:///card-view.json", shared(CARD_VIEW))
        .unwrap()
        .prepare()
        .unwrap();
    jsonschema::options()
        .with_registry(&registry)
        .build(&schema)
        .unwrap()
        .is_valid(answer)
}
