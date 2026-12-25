// SPDX-License-Identifier: Apache-2.0
//! The objects of a schema that take keys they do not name.

use serde_json::json;

use super::opened;

/// An object is open where it gives nothing that closes it, wherever it stands in the schema, and closed where it gives `false` or a schema of its other values.
///
/// Scenario: a schema closes its first level, and below it holds an object that closes, one that takes its other values by a schema, one that gives `true`, one known by its `type` alone, one inside a list of `anyOf`, one inside `items`, one under `$defs` whose name holds a `/`, a value that is no object, and an object closed by `unevaluatedProperties` whose `allOf`, `if` and `then` name its keys, one of which is an object that nothing closes.
///
/// Expected behavior:
/// - the open ones are those that give `true`, that give nothing, inside `anyOf`, inside `items` and under `$defs`, and the object named inside the `allOf`, each by its pointer;
/// - the first level, the one that closes, the one that takes a schema of its values, and the parts of the `allOf`, the `if` and the `then`, which `unevaluatedProperties` closes, are not.
#[test]
fn an_object_is_open_where_nothing_closes_it() {
    let schema = json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "closed": { "type": "object", "properties": {}, "additionalProperties": false },
            "labels": { "type": "object", "additionalProperties": { "type": "string" } },
            "true": { "properties": {}, "additionalProperties": true },
            "bare": { "type": ["object", "null"] },
            "either": { "anyOf": [{ "type": "string" }, { "type": "object" }] },
            "list": { "type": "array", "items": { "type": "object" } },
            "count": { "type": "integer" },
            "evaluated": {
                "type": "object",
                "unevaluatedProperties": false,
                "allOf": [
                    { "properties": { "a": { "type": "string" } } },
                    { "properties": { "inner": { "type": "object" } } }
                ],
                "if": { "properties": { "a": { "const": "x" } } },
                "then": { "properties": { "b": { "type": "string" } } }
            }
        },
        "$defs": { "a/b": { "type": "object" } }
    });
    let mut open = Vec::new();

    opened(&schema, "", &mut open);

    open.sort();
    assert_eq!(
        open,
        [
            "/$defs/a~1b",
            "/properties/bare",
            "/properties/either/anyOf/1",
            "/properties/evaluated/allOf/1/properties/inner",
            "/properties/list/items",
            "/properties/true"
        ]
    );
}

/// A part that gives an `additionalProperties` of `true` is open where `unevaluatedProperties` closes the object that it stands in the place of, and so is an object that gives both.
///
/// Scenario: an object that `unevaluatedProperties` closes holds in its `anyOf` a part that gives an `additionalProperties` of `true`, one that gives `false` and one that gives a schema of its other values; and another object gives an `additionalProperties` of `true` beside an `unevaluatedProperties` of `false`.
///
/// Expected behavior:
/// - the open ones are the part that gives `true` and the object that gives both, each by its pointer; the parts that give `false` or a schema are not.
#[test]
fn a_part_that_takes_every_key_is_open_where_unevaluated_properties_closes_its_object() {
    let schema = json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "evaluated": {
                "type": "object",
                "unevaluatedProperties": false,
                "anyOf": [
                    { "properties": { "a": { "type": "string" } }, "additionalProperties": true },
                    { "properties": { "b": { "type": "string" } }, "additionalProperties": false },
                    { "properties": { "c": { "type": "string" } }, "additionalProperties": { "type": "string" } }
                ]
            },
            "both": {
                "type": "object",
                "additionalProperties": true,
                "unevaluatedProperties": false
            }
        }
    });
    let mut open = Vec::new();

    opened(&schema, "", &mut open);

    open.sort();
    assert_eq!(open, ["/properties/both", "/properties/evaluated/anyOf/0"]);
}

/// A definition is closed where each `$ref` that names it stands in the place of an object that `unevaluatedProperties` closes, and open where one does not, or none names it.
///
/// Scenario: an object that `unevaluatedProperties` closes takes a definition by `$ref`, which takes another by `$ref` in its `allOf`; another definition is named by that object and by a list's `items`, which nothing closes; and a last one is named by nobody.
///
/// Expected behavior:
/// - the open ones are the definition that the list's `items` also names, and the one that nobody names, each by its pointer;
/// - the two definitions that only the closed object reaches are not.
#[test]
fn a_definition_is_closed_where_each_ref_to_it_stands_in_a_closed_object() {
    let schema = json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "evaluated": {
                "type": "object",
                "unevaluatedProperties": false,
                "$ref": "#/$defs/base",
                "anyOf": [{ "$ref": "#/$defs/shared" }]
            },
            "list": { "type": "array", "items": { "$ref": "#/$defs/shared" } }
        },
        "$defs": {
            "base": { "type": "object", "allOf": [{ "$ref": "#/$defs/more" }] },
            "more": { "properties": { "b": { "type": "string" } } },
            "shared": { "properties": { "c": { "type": "string" } } },
            "unnamed": { "type": "object" }
        }
    });
    let mut open = Vec::new();

    opened(&schema, "", &mut open);

    open.sort();
    assert_eq!(open, ["/$defs/shared", "/$defs/unnamed"]);
}
