// SPDX-License-Identifier: Apache-2.0
//! The one check of an answer or a saying against its committed schema, which every test of the host makes: the built program's, and the program's own.

use serde_json::Value;

/// Returns whether the committed schema `schema` admits `answer`.
pub(crate) fn admitted(schema: &str, answer: &Value) -> bool {
    let schema: Value = serde_json::from_str(schema).unwrap();
    jsonschema::validator_for(&schema).unwrap().is_valid(answer)
}
