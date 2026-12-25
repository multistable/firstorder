// SPDX-License-Identifier: Apache-2.0
//! A chart's values, held to its schema: the schema closes every object (CHART-001), each file of its values passes it (CHART-001), and each file under `ci/refused/` is refused with the words that it gives (CHART-002).
//!
//! A file of values that helm refuses with the schema held, and renders with it passed, breaks the schema. One that helm refuses either way is a finding of CHART-004, at that file, which `rendered` names.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::Value;

use super::{Chart, Helm, Schema, misnamed, yaml};
use crate::finding::{Failure, Finding, sentence};
use crate::registry;

/// The keywords of a schema whose value is a schema, or a list of them.
const ONE: [&str; 11] = [
    "additionalItems",
    "additionalProperties",
    "contains",
    "else",
    "if",
    "items",
    "not",
    "propertyNames",
    "then",
    "unevaluatedItems",
    "unevaluatedProperties",
];

/// The keywords of a schema whose value names a schema for each of its keys.
const NAMED: [&str; 5] = [
    "$defs",
    "definitions",
    "dependentSchemas",
    "patternProperties",
    "properties",
];

/// The keywords of a schema whose value is a list of schemas.
const LISTED: [&str; 4] = ["allOf", "anyOf", "oneOf", "prefixItems"];

/// The keywords of a schema whose schemas apply in the place of the object that holds them, so that the keys that they name are its evaluated keys, which its `unevaluatedProperties` closes beside its own.
const IN_PLACE: [&str; 7] = [
    "allOf",
    "anyOf",
    "dependentSchemas",
    "else",
    "if",
    "oneOf",
    "then",
];

/// The keywords of a schema whose value names a definition for each of its keys, which applies where a `$ref` names it, in the place of the object that holds the `$ref`.
const DEFINITIONS: [&str; 2] = ["$defs", "definitions"];

/// What opens the line of a file of refused values that gives the words that helm refuses it with.
const SAYS: &str = "# Helm says: ";

/// Returns a finding for each fault of a chart's schema, and of its values beside it.
pub(super) fn check(root: &Path, helm: &Helm, charts: &[Chart]) -> Result<Vec<Finding>, Failure> {
    let [taken, refused] = ["CHART-001", "CHART-002"];
    let finding = |path: String, line: u32, message: String, rule: &str| {
        Ok::<_, Failure>(Finding {
            path,
            line,
            rule: rule.to_owned(),
            message: sentence(&message),
            fix: registry::fix(rule)?,
        })
    };
    let mut found = Vec::new();
    for chart in charts {
        let schema = format!("{}/values.schema.json", chart.folder);
        for (line, what) in closed(root, &schema) {
            found.push(finding(schema.clone(), line, what, taken)?);
        }
        for values in chart.values(root)? {
            let over: Vec<&str> = values.over.iter().map(String::as_str).collect();
            let strict = helm.render(root, (chart, &over), Schema::Held)?;
            let loose = helm.render(root, (chart, &over), Schema::Passed)?;
            if let (Err(said), Ok(_)) = (strict, loose) {
                let what = format!("its schema does not take it: {said}");
                found.push(finding(values.file(chart), 1, what, taken)?);
            }
        }
        let folder = format!("{}/ci/refused", chart.folder);
        for (path, what) in misnamed(root, &folder)? {
            found.push(finding(path, 1, what, refused)?);
        }
        let files = yaml(root, &folder)?;
        if files.is_empty() {
            let what = format!("`{folder}` holds no file of values that the chart must refuse");
            found.push(finding(folder.clone(), 1, what, refused)?);
        }
        for name in files {
            let file = format!("{folder}/{name}");
            if let Some((line, what)) = unrefused(root, helm, chart, &file)? {
                found.push(finding(file, line, what, refused)?);
            }
        }
    }
    Ok(found)
}

/// Returns what is wrong with the file of refused values `file`, at its line: that it gives no words, that the chart takes it, or that it is refused with other words.
fn unrefused(
    root: &Path,
    helm: &Helm,
    chart: &Chart,
    file: &str,
) -> Result<Option<(u32, String)>, Failure> {
    let text = std::fs::read_to_string(root.join(file)).unwrap_or_default();
    let says = text
        .lines()
        .zip(1..)
        .find_map(|(line, number)| Some((number, line.strip_prefix(SAYS)?.trim())));
    let Some((line, words)) = says.filter(|(_, words)| !words.is_empty()) else {
        let what = format!("it gives no line `{SAYS}<words>`, the words that helm refuses it with");
        return Ok(Some((1, what)));
    };
    Ok(match helm.render(root, (chart, &[file]), Schema::Held)? {
        Ok(_) => Some((line, "the chart takes it".to_owned())),
        Err(said) if said.contains(words) => None,
        Err(said) => Some((
            line,
            format!("it is refused, and not with `{words}`: {said}"),
        )),
    })
}

/// Returns each fault of the schema `file`, at its line: that it is not there or is no JSON, or each object of it, by its pointer, that takes keys it does not name.
fn closed(root: &Path, file: &str) -> Vec<(u32, String)> {
    let text = match std::fs::read_to_string(root.join(file)) {
        Ok(text) => text,
        Err(error) => return vec![(1, format!("the chart has no schema of its values: {error}"))],
    };
    let schema: Value = match serde_json::from_str(&text) {
        Ok(schema) => schema,
        Err(error) => {
            let line = u32::try_from(error.line()).unwrap_or(1).max(1);
            return vec![(line, format!("the schema is no JSON: {error}"))];
        }
    };
    let mut open = Vec::new();
    opened(&schema, "", &mut open);
    open.into_iter()
        .map(|at| {
            let what = format!("the object at `{at}` of the schema takes keys that it does not name, as it gives no `additionalProperties` of `false` or a schema");
            (1, what)
        })
        .collect()
}

/// Whether a part of a schema stands in the place of an object that `unevaluatedProperties` closes, which then closes the keys that the part names as well.
#[derive(Clone, Copy)]
enum Evaluated {
    /// It does: an object that the part names is closed by the object that it stands in the place of.
    Closed,
    /// It does not.
    Open,
}

impl Evaluated {
    /// Whether the part stands in the place of an object that `unevaluatedProperties` closes.
    fn is_closed(self) -> bool {
        match self {
            Self::Closed => true,
            Self::Open => false,
        }
    }
}

/// A walk over a schema, with the definitions that it judges to stand in the place of a closed object.
struct Walk<'a> {
    /// The pointer of each definition that is judged to stand in the place of an object that `unevaluatedProperties` closes.
    closed: &'a BTreeSet<String>,
    /// Each pointer that a `$ref` names in the schema's own document, with whether each such `$ref` stands in the place of an object that `unevaluatedProperties` closes.
    named: BTreeMap<String, Vec<Evaluated>>,
    /// The pointer of each object that takes keys it does not name.
    open: Vec<String>,
}

/// Puts in `open` the pointer of each object of `schema`, which stands at `at` of the document that its `$ref`s name, that gives no `additionalProperties` or `unevaluatedProperties` that closes it, `false` or a schema of each value that it takes, and does not stand in the place of an object that `unevaluatedProperties` closes (`evaluated`). One that gives an `additionalProperties` of `true` is open where it stands in that place, or gives `unevaluatedProperties` itself: it counts every key as evaluated, so it opens the object that `unevaluatedProperties` closes.
///
/// A definition, under `$defs` or `definitions`, applies where a `$ref` names it, in the place of the object that holds the `$ref`. So it is judged closed where every `$ref` that names it stands in the place of an object that `unevaluatedProperties` closes, and on its own where one does not, or none names it.
fn opened(schema: &Value, at: &str, open: &mut Vec<String>) {
    let walked = |closed: &BTreeSet<String>| {
        let mut walk = Walk {
            closed,
            named: BTreeMap::new(),
            open: Vec::new(),
        };
        judged(schema, (at, Evaluated::Open), &mut walk);
        (walk.named, walk.open)
    };
    // Each definition that a `$ref` names is judged closed at first, and on its own once a `$ref` that names it stands where nothing closes it, until none changes; a definition so judged can only make more `$ref`s stand where nothing closes them.
    let mut closed: BTreeSet<String> = walked(&BTreeSet::new()).0.into_keys().collect();
    loop {
        let (named, found) = walked(&closed);
        let still: BTreeSet<String> = closed
            .iter()
            .filter(|at| {
                named
                    .get(*at)
                    .is_some_and(|all| all.iter().all(|one| one.is_closed()))
            })
            .cloned()
            .collect();
        if still == closed {
            open.extend(found);
            return;
        }
        closed = still;
    }
}

/// Puts in the walk's `open` what [`opened`] does, of `schema`, which stands at `at`, `evaluated` as an object that it stands in the place of closes it; and in its `named` each `$ref` of it.
fn judged(schema: &Value, (at, evaluated): (&str, Evaluated), walk: &mut Walk<'_>) {
    let Some(keys) = schema.as_object() else {
        return;
    };
    let object = |of: &Value| {
        of == "object"
            || of
                .as_array()
                .is_some_and(|all| all.iter().any(|one| one == "object"))
    };
    let is_object = keys.get("type").is_some_and(object) || keys.contains_key("properties");
    let closes = |key: &str| keys.get(key).is_some_and(|more| more != &Value::Bool(true));
    let in_place = match (evaluated, closes("unevaluatedProperties")) {
        (Evaluated::Closed, _) | (Evaluated::Open, true) => Evaluated::Closed,
        (Evaluated::Open, false) => Evaluated::Open,
    };
    // It counts every key as evaluated, so `unevaluatedProperties` closes none: neither its own nor that of an object that it stands in the place of.
    let takes_every_key = keys.get("additionalProperties") == Some(&Value::Bool(true));
    let opens = match evaluated {
        Evaluated::Closed => takes_every_key,
        Evaluated::Open => {
            is_object
                && (takes_every_key
                    || !closes("additionalProperties") && !closes("unevaluatedProperties"))
        }
    };
    if opens {
        walk.open
            .push(if at.is_empty() { "/" } else { at }.to_owned());
    }
    let named = keys.get("$ref").and_then(Value::as_str);
    if let Some(named) = named.and_then(|named| named.strip_prefix('#')) {
        walk.named
            .entry(named.to_owned())
            .or_default()
            .push(in_place);
    }
    let part = |one: &Value, at: &str, key: &str, walk: &mut Walk<'_>| {
        let below = if IN_PLACE.contains(&key) {
            in_place
        } else if DEFINITIONS.contains(&key) && walk.closed.contains(at) {
            Evaluated::Closed
        } else {
            Evaluated::Open
        };
        judged(one, (at, below), walk);
    };
    for key in ONE {
        let Some(below) = keys.get(key) else { continue };
        let list = below
            .as_array()
            .map_or_else(|| vec![below], |all| all.iter().collect());
        for (place, one) in list.into_iter().enumerate() {
            let at = if below.is_array() {
                format!("{at}/{key}/{place}")
            } else {
                format!("{at}/{key}")
            };
            part(one, &at, key, walk);
        }
    }
    for key in NAMED {
        let named = keys
            .get(key)
            .and_then(Value::as_object)
            .into_iter()
            .flatten();
        for (name, one) in named {
            let name = name.replace('~', "~0").replace('/', "~1");
            part(one, &format!("{at}/{key}/{name}"), key, walk);
        }
    }
    for key in LISTED {
        let listed = keys
            .get(key)
            .and_then(Value::as_array)
            .into_iter()
            .flatten();
        for (place, one) in listed.enumerate() {
            part(one, &format!("{at}/{key}/{place}"), key, walk);
        }
    }
}

#[cfg(test)]
mod tests {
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
}
