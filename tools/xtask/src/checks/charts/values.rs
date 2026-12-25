// SPDX-License-Identifier: Apache-2.0
//! A chart's values, held to its schema: the schema closes every object (CHART-001), each file of its values passes it (CHART-001), and each file under `ci/refused/` is refused with the words that it gives (CHART-002).
//!
//! A file of values that helm refuses with the schema held, and renders with it passed, breaks the schema. One that helm refuses either way is a finding of CHART-004, at that file, which `rendered` names.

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

/// Puts in `open` the pointer of each object of `schema`, which stands at `at`, that gives no `additionalProperties` or `unevaluatedProperties` that closes it: `false`, or a schema of each value that it takes.
fn opened(schema: &Value, at: &str, open: &mut Vec<String>) {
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
    if is_object && !closes("additionalProperties") && !closes("unevaluatedProperties") {
        open.push(if at.is_empty() { "/" } else { at }.to_owned());
    }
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
            opened(one, &at, open);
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
            opened(one, &format!("{at}/{key}/{name}"), open);
        }
    }
    for key in LISTED {
        let listed = keys
            .get(key)
            .and_then(Value::as_array)
            .into_iter()
            .flatten();
        for (place, one) in listed.enumerate() {
            opened(one, &format!("{at}/{key}/{place}"), open);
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
    /// Scenario: a schema closes its first level, and below it holds an object that closes, one that takes its other values by a schema, one that gives `true`, one known by its `type` alone, one inside a list of `anyOf`, one inside `items`, one under `$defs` whose name holds a `/`, and a value that is no object.
    ///
    /// Expected behavior:
    /// - the open ones are those that give `true`, that give nothing, inside `anyOf`, inside `items` and under `$defs`, each by its pointer;
    /// - the first level, the one that closes and the one that takes a schema of its values are not.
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
                "count": { "type": "integer" }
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
                "/properties/list/items",
                "/properties/true"
            ]
        );
    }
}
