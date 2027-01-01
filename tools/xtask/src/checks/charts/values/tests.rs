// SPDX-License-Identifier: Apache-2.0
//! The objects of a schema that take keys they do not name; each chart's schema, held to the program's published contracts where it restates one of their patterns; the pool's rule of admission, held to the program's limit of a turn; in `admission`, what the pool's chart says twice of its rules; and, in `shared`, what both charts have, held to be one text.

use serde_json::{Value, json};

use super::{Opening, opened};

mod admission;
mod shared;

/// Returns the pointer of each open object, in order.
fn pointers(open: Vec<(String, Opening)>) -> Vec<String> {
    let mut open: Vec<String> = open.into_iter().map(|(at, _)| at).collect();
    open.sort();
    open
}

/// An object is open where it gives nothing that closes it, wherever it stands in the schema, and closed where it gives `false` or a schema of its other values.
///
/// Scenario: a schema closes its first level, and below it holds an object that closes, one that takes its other values by a schema, one that gives `true`, one known by its `type` alone, one inside a list of `anyOf`, one inside `items`, one under `$defs` whose name holds a `/`, a value that is no object, and an object closed by `unevaluatedProperties` whose `allOf`, `if` and `then` name its keys, one of which is an object that nothing closes.
///
/// Expected behavior:
/// - the open ones are those that give `true`, that give nothing, inside `anyOf`, inside `items` and under `$defs`, and the object named inside the `allOf`, each by its pointer;
/// - the first level, the one that closes, the one that takes a schema of its values, and the parts of the `allOf`, the `if` and the `then`, which `unevaluatedProperties` closes, are not;
/// - each is open as nothing closes it, which a `false` or a schema of its other values mends.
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

    let why: Vec<Opening> = open.iter().map(|(_, why)| *why).collect();
    let open = pointers(open);
    assert_eq!(why, [Opening::Unclosed; 6]);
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
/// Scenario: an object that `unevaluatedProperties` closes holds in its `anyOf` a part that gives an `additionalProperties` of `true`, one that gives `false` and one that gives a schema of its other values; another object gives an `additionalProperties` of `true` beside an `unevaluatedProperties` of `false`; and a last one gives both beside a `$ref` to a definition that names its keys, and no `type`.
///
/// Expected behavior:
/// - the open ones are the part that gives `true`, the object that gives both, and the one that gives both beside its `$ref`, each by its pointer; the parts that give `false` or a schema are not, and nor is the definition, which an object that `unevaluatedProperties` closes takes;
/// - each is open as it takes every key, which taking its `true` away mends.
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
            },
            "referred": {
                "$ref": "#/$defs/g",
                "unevaluatedProperties": false,
                "additionalProperties": true
            }
        },
        "$defs": {
            "g": { "type": "object", "properties": { "text": { "type": "string" } } }
        }
    });
    let mut open = Vec::new();

    opened(&schema, "", &mut open);

    let why: Vec<Opening> = open.iter().map(|(_, why)| *why).collect();
    let open = pointers(open);
    assert_eq!(
        open,
        [
            "/properties/both",
            "/properties/evaluated/anyOf/0",
            "/properties/referred"
        ]
    );
    assert_eq!(why, [Opening::EveryKey; 3]);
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

    let open = pointers(open);
    assert_eq!(open, ["/$defs/shared", "/$defs/unnamed"]);
}

/// A definition that only another definition reaches is judged on its own once that one is, though the first pass over the schema judged that one closed.
///
/// Scenario: a list's `items`, which nothing closes, takes a definition by `$ref`, which takes a second by `$ref` in its `allOf`; nothing else names either.
///
/// Expected behavior:
/// - both definitions are open, each by its pointer: the first as the list's `items` names it, and the second as the first then stands where nothing closes it.
#[test]
fn a_definition_that_an_open_definition_reaches_is_open() {
    let schema = json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "list": { "type": "array", "items": { "$ref": "#/$defs/outer" } }
        },
        "$defs": {
            "outer": { "type": "object", "allOf": [{ "$ref": "#/$defs/inner" }] },
            "inner": { "properties": { "text": { "type": "string" } } }
        }
    });
    let mut open = Vec::new();

    opened(&schema, "", &mut open);

    let open = pointers(open);
    assert_eq!(open, ["/$defs/inner", "/$defs/outer"]);
}

/// Under a draft before 2019-09, a `$ref` replaces the keywords beside it, so a definition that it names is judged on its own, though an `unevaluatedProperties` stands beside it.
///
/// Scenario: an object gives a `$ref` to a definition under `definitions` and an `unevaluatedProperties` of `false`, in a schema that names the draft 7, in one that names the draft 4, and in one that names the draft 2019-09.
///
/// Expected behavior:
/// - under the drafts 7 and 4, the definition is open, by its pointer;
/// - under the draft 2019-09, nothing is.
#[test]
fn under_an_older_draft_a_definition_that_a_ref_names_is_judged_on_its_own() {
    let drafts = [
        "http://json-schema.org/draft-07/schema#",
        "http://json-schema.org/draft-04/schema#",
        "https://json-schema.org/draft/2019-09/schema",
    ];

    let found: Vec<Vec<String>> = drafts
        .into_iter()
        .map(|draft| {
            let schema = json!({
                "$schema": draft,
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "greeting": { "$ref": "#/definitions/g", "unevaluatedProperties": false }
                },
                "definitions": {
                    "g": { "type": "object", "properties": { "text": { "type": "string" } } }
                }
            });
            let mut open = Vec::new();
            opened(&schema, "", &mut open);
            pointers(open)
        })
        .collect();

    let open = vec!["/definitions/g".to_owned()];
    assert_eq!(found, [open.clone(), open, Vec::new()]);
}

/// A definition is judged on its own where a reference that the walk does not follow may name it, or where a `$ref` names a part of it, from a place that nothing closes, beside a `$ref` that names it by its pointer from an object that `unevaluatedProperties` closes.
///
/// Scenario: an object that `unevaluatedProperties` closes takes a definition by its pointer, whose `allOf` names its keys; and another object, which nothing closes, takes the same definition by its anchor, by its pointer after the root's `$id`, by its pointer percent-encoded, by `$dynamicRef` to its dynamic anchor, or names the root by `$recursiveRef`; or takes the part of the definition's `allOf` by its pointer. Each form stands in a schema of its own. Then a definition stands inside a definition that gives its own `$id`, which names it by a pointer that resolves against that resource: an object that `unevaluatedProperties` closes takes it by its pointer from the root, and an object that nothing closes takes the resource; and the same schema with no `$id` below the root, once with none at the root either and once with the root's own.
///
/// Expected behavior:
/// - in each schema of the first forms, the definition and the part of its `allOf` are open, each by its pointer;
/// - where the resource gives its own `$id`, the definition inside it is open, by its pointer from the root;
/// - where it gives none, the pointer inside it names no definition of the root, so only the closed object takes the definition, and nothing is open, whether or not the root gives its own `$id`, by which the walk still follows its pointers.
#[test]
fn a_definition_is_judged_on_its_own_where_a_reference_that_is_not_followed_may_name_it() {
    let forms = [
        json!({ "$ref": "#g" }),
        json!({ "$ref": "urn:example:values#/$defs/g" }),
        json!({ "$ref": "#/%24defs/g" }),
        json!({ "$dynamicRef": "#g" }),
        json!({ "$recursiveRef": "#" }),
        json!({ "$ref": "#/$defs/g/allOf/0" }),
    ];
    let count = forms.len();

    let found: Vec<Vec<String>> = forms
        .into_iter()
        .map(|other| {
            let schema = json!({
                "$id": "urn:example:values",
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "greeting": { "$ref": "#/$defs/g", "unevaluatedProperties": false },
                    "other": other
                },
                "$defs": {
                    "g": {
                        "$anchor": "g",
                        "$dynamicAnchor": "g",
                        "type": "object",
                        "allOf": [{ "properties": { "text": { "type": "string" } } }]
                    }
                }
            });
            let mut open = Vec::new();
            opened(&schema, "", &mut open);
            pointers(open)
        })
        .collect();

    let open = vec!["/$defs/g".to_owned(), "/$defs/g/allOf/0".to_owned()];
    assert_eq!(found, vec![open; count]);

    // Which part gives a `$id`: the resource, none, or the root alone.
    let embedded: Vec<Vec<String>> = [
        (Some("urn:example:inner"), None),
        (None, None),
        (None, Some("urn:example:values")),
    ]
    .into_iter()
    .map(|(id, root)| {
        let mut resource = json!({
            "type": "object",
            "additionalProperties": false,
            "properties": { "inner": { "$ref": "#/$defs/g" } },
            "$defs": {
                "g": { "type": "object", "properties": { "text": { "type": "string" } } }
            }
        });
        if let Some(id) = id {
            resource["$id"] = json!(id);
        }
        let mut schema = json!({
            "type": "object",
            "additionalProperties": false,
            "properties": {
                "greeting": { "$ref": "#/$defs/e/$defs/g", "unevaluatedProperties": false },
                "other": { "$ref": "#/$defs/e" }
            },
            "$defs": { "e": resource }
        });
        if let Some(root) = root {
            schema["$id"] = json!(root);
        }
        let mut open = Vec::new();
        opened(&schema, "", &mut open);
        pointers(open)
    })
    .collect();

    assert_eq!(
        embedded,
        [vec!["/$defs/e/$defs/g".to_owned()], Vec::new(), Vec::new()]
    );
}

/// Each chart takes an organisation's id by the pattern that the program publishes for it: `migrate` makes each organisation that the chart `firstorder` lists, and the chart `firstorder-pool` names the one whose pool it is.
///
/// Scenario: the published contract of an organisation's id, and the schema of values of each of the two charts; each read as the repository keeps it.
///
/// Expected behavior:
/// - the contract states a pattern, and each chart's is the same, character for character.
#[test]
fn the_chart_takes_an_organisation_s_id_by_its_published_pattern() {
    let contract: Value = serde_json::from_str(include_str!(
        "../../../../../../contracts/organisation-id.json"
    ))
    .unwrap();
    let cell: Value = serde_json::from_str(include_str!(
        "../../../../../../charts/firstorder/values.schema.json"
    ))
    .unwrap();
    let pool: Value = serde_json::from_str(include_str!(
        "../../../../../../charts/firstorder-pool/values.schema.json"
    ))
    .unwrap();

    let published = contract.pointer("/pattern").and_then(Value::as_str);
    let listed = cell
        .pointer("/definitions/organisation/properties/id/pattern")
        .and_then(Value::as_str);
    let named = pool
        .pointer("/properties/organisation/pattern")
        .and_then(Value::as_str);

    assert!(published.is_some(), "the contract states no pattern");
    assert_eq!(listed, published, "firstorder");
    assert_eq!(named, published, "firstorder-pool");
}

/// The pool's chart takes the pool's id by the pattern that the program publishes for it in a work order, since each order that the pool's runner takes names that pool.
///
/// Scenario: the published contract of a work order, whose definition `Id` is the shape of its `pool`, and the schema of values of the chart `firstorder-pool`; each read as the repository keeps it.
///
/// Expected behavior:
/// - the definition states a pattern, and the chart's is the same, character for character.
#[test]
fn the_pool_s_chart_takes_a_pool_s_id_by_its_published_pattern() {
    let contract: Value =
        serde_json::from_str(include_str!("../../../../../../contracts/work-order.json")).unwrap();
    let schema: Value = serde_json::from_str(include_str!(
        "../../../../../../charts/firstorder-pool/values.schema.json"
    ))
    .unwrap();

    let published = contract
        .pointer("/$defs/Id/pattern")
        .and_then(Value::as_str);
    let taken = schema
        .pointer("/properties/pool/pattern")
        .and_then(Value::as_str);

    assert!(published.is_some(), "the contract states no pattern");
    assert_eq!(taken, published);
}

/// Returns each number that stands in `text` straight after `opening`, as it is written there.
fn numbers<'a>(text: &'a str, opening: &str) -> Vec<&'a str> {
    text.split(opening)
        .skip(1)
        .filter_map(|after| after.split(|c: char| !c.is_ascii_digit()).next())
        .collect()
}

/// The pool's rule of admission lets a session's Job run for as long as the program lets a turn, and no longer: the seconds that the rule asks for are the minutes of `TURN_MINUTES`, and so are those that the chart's page names and those that the runner gives a Job at the most.
///
/// Scenario: the constant `TURN_MINUTES` of the flow context's `turn.rs`, the template of the chart `firstorder-pool` that holds the rule for a Job, that chart's page, and the source of the runner that makes the Job; each read as the repository keeps it.
///
/// Expected behavior:
/// - `turn.rs` declares the constant, and the test says that it does not where it is not found;
/// - the rule compares two deadlines, the Job's and its pod's, each with the seconds of those minutes;
/// - its message names the same seconds, once, and so does the page, with the minutes;
/// - the runner gives no Job more.
#[test]
fn the_pool_s_rule_lets_a_job_run_for_as_long_as_a_turn_may() {
    let turn = include_str!("../../../../../../crates/contexts/flow/domain/src/turn.rs");
    let rule =
        include_str!("../../../../../../charts/firstorder-pool/templates/admission-jobs.yaml");
    let page = include_str!("../../../../../../charts/firstorder-pool/README.md");
    let runner = include_str!("../../../../../../crates/cli/runner/src/cluster/session.rs");

    let minutes = numbers(turn, "pub const TURN_MINUTES: u32 = ");
    let compared = numbers(rule, "activeDeadlineSeconds <= ");
    let named = numbers(rule, "`activeDeadlineSeconds` to ");
    let told = numbers(
        page,
        "| `activeDeadlineSeconds` of the Job, and of its pod | ",
    );
    let (_, given) = runner
        .split_once("const LONGEST_SECONDS: i64 = ")
        .expect("`session.rs` declares no `const LONGEST_SECONDS: i64 = <seconds>;`");
    let (given, _) = given.split_once(';').unwrap();

    let minutes: Option<u32> = minutes.first().and_then(|minutes| minutes.parse().ok());
    let minutes =
        minutes.expect("`turn.rs` declares no `pub const TURN_MINUTES: u32 = <minutes>;`");
    let seconds = (minutes * 60).to_string();
    assert_eq!(compared, [&seconds, &seconds], "the Job's and its pod's");
    assert_eq!(named, [&seconds], "the message's");
    assert_eq!(told, [&seconds], "the page's");
    let in_minutes = format!("the longest turn, [{minutes} minutes]");
    assert!(page.contains(&in_minutes), "{in_minutes}");
    assert_eq!(given.replace('_', ""), seconds, "the runner's");
}

/// The pool's rule of admission lets a session's pod take as long to end as the runner gives it, and no longer: that grace is no value of the chart, so the rule, its page and the runner each state it, and each states the same.
///
/// Scenario: the source of the runner that makes the Job, the template of the chart `firstorder-pool` that holds the rule for a Job, and that chart's page; each read as the repository keeps it.
///
/// Expected behavior:
/// - the runner declares one grace, in seconds;
/// - the rule compares a pod's grace with the same seconds, and its message names them;
/// - so does the page.
#[test]
fn the_pool_s_rule_lets_a_pod_take_as_long_to_end_as_its_runner_gives_it() {
    let runner = include_str!("../../../../../../crates/cli/runner/src/cluster/session.rs");
    let rule =
        include_str!("../../../../../../charts/firstorder-pool/templates/admission-jobs.yaml");
    let page = include_str!("../../../../../../charts/firstorder-pool/README.md");

    let given = numbers(runner, "const GRACE_SECONDS: i64 = ");
    let compared = numbers(rule, "terminationGracePeriodSeconds.orValue(30) <= ");
    let named = numbers(rule, "`terminationGracePeriodSeconds`\n        to ");
    let told = numbers(page, "| `terminationGracePeriodSeconds` of its pod | ");

    assert_eq!(given.len(), 1, "the runner declares one grace: {given:?}");
    assert_eq!(compared, given, "the rule's");
    assert_eq!(named, given, "the message's");
    assert_eq!(told, given, "the page's");
}
