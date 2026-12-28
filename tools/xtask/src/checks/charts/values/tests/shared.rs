// SPDX-License-Identifier: Apache-2.0
//! What the two charts both have, each helper and each definition of their schemas by its name, held to be one text: the pool's chart holds a copy of what the chart of a cell's control plane has, since no chart here takes another as a dependency.

use std::collections::BTreeMap;

use serde_json::{Value, json};

/// The templates of the chart `firstorder` that define its helpers. A new file of helpers is listed here, or its helpers are not compared.
const CELL: [&str; 3] = [
    include_str!("../../../../../../../charts/firstorder/templates/_database.tpl"),
    include_str!("../../../../../../../charts/firstorder/templates/_helpers.tpl"),
    include_str!("../../../../../../../charts/firstorder/templates/_network.tpl"),
];

/// The templates of the chart `firstorder-pool` that define its helpers, listed as those of [`CELL`] are.
const POOL: [&str; 1] = [include_str!(
    "../../../../../../../charts/firstorder-pool/templates/_helpers.tpl"
)];

/// The line that the helper `pod` of the chart `firstorder` has alone: the pool's runner calls the cluster's API, so its pod mounts the token that no pod of a cell is given.
const NO_TOKEN: &str = "automountServiceAccountToken: false\n";

/// What both charts have today. It says only that none of these leaves one chart, or changes its name there: a name that both charts come to have is compared with no line added here.
const SHARED: [&str; 19] = [
    "definition `cidr`",
    "definition `cpu`",
    "definition `key`",
    "definition `labels`",
    "definition `memory`",
    "definition `name`",
    "definition `peer`",
    "definition `range`",
    "definition `resources`",
    "definition `secretKey`",
    "helper `container`",
    "helper `image`",
    "helper `labels`",
    "helper `name`",
    "helper `network.peer`",
    "helper `pod`",
    "helper `resources`",
    "helper `selector`",
    "value `image`",
];

/// Returns `schema` with no description, at any depth. A description is a text, so a property that is named `description`, whose value is a schema, stays.
fn undescribed(schema: &Value) -> Value {
    match schema {
        Value::Object(keys) => keys
            .iter()
            .filter(|(key, value)| key.as_str() != "description" || !value.is_string())
            .map(|(key, value)| (key.clone(), undescribed(value)))
            .collect(),
        Value::Array(all) => all.iter().map(undescribed).collect(),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => schema.clone(),
    }
}

/// Returns, by its name, each part of a chart that another may hold a copy of: each helper that `templates` define, from its name to its last `end`, with the chart's `prefix` taken off its name and off each name that it includes, so that the comment above it is no part of it; and, with no description, each definition of `schema` and the schema of the value `image`.
fn parts(prefix: &str, templates: &[&str], schema: &Value) -> BTreeMap<String, Value> {
    let prefixed = format!("\"{prefix}.");
    let mut found = BTreeMap::new();
    for template in templates {
        for helper in template.split("{{- define ").skip(1) {
            let helper = helper.replace(&prefixed, "\"");
            let whole = helper
                .rsplit_once("{{- end -}}")
                .map_or(helper.as_str(), |(whole, _)| whole);
            let (name, body) = whole
                .trim_start_matches('"')
                .split_once('"')
                .unwrap_or((whole, ""));
            found.insert(format!("helper `{name}`"), Value::from(body));
        }
    }
    let definitions = schema.get("definitions").and_then(Value::as_object);
    for (name, definition) in definitions.into_iter().flatten() {
        found.insert(format!("definition `{name}`"), undescribed(definition));
    }
    if let Some(image) = schema.pointer("/properties/image") {
        found.insert("value `image`".to_owned(), undescribed(image));
    }
    found
}

/// Whether the part `name` is one text in both charts; of the helper `pod`, whether the cell's is the pool's with [`NO_TOKEN`] beside it.
fn alike(name: &str, cell: &Value, pool: &Value) -> bool {
    if name != "helper `pod`" {
        return cell == pool;
    }
    cell.as_str()
        .and_then(|body| body.split_once(NO_TOKEN))
        .is_some_and(|(before, after)| *pool == format!("{before}{after}"))
}

/// Returns each of `shared` that one of the two charts does not have, and then each part that both have, whether or not `shared` names it, that is not one text in both.
fn unlike(
    cell: &BTreeMap<String, Value>,
    pool: &BTreeMap<String, Value>,
    shared: &[&str],
) -> Vec<String> {
    let left = shared
        .iter()
        .filter(|name| !cell.contains_key(**name) || !pool.contains_key(**name))
        .map(|name| format!("{name} is not in both"));
    let differing = cell
        .iter()
        .filter(|(name, part)| pool.get(*name).is_some_and(|copy| !alike(name, part, copy)))
        .map(|(name, _)| format!("{name} differs"));
    left.chain(differing).collect()
}

/// Each helper, each definition and the image's schema that both charts have is one text in both, but for the descriptions, the comment above a helper and one line of the helper `pod`: a difference is a mend that one chart alone was given.
///
/// Scenario: the helpers that the templates of the charts `firstorder` and `firstorder-pool` define, each with its chart's prefix taken off, and the schemas of their values, each read as the repository keeps it; what both have is found by its name.
///
/// Expected behavior:
/// - both charts have the eight helpers, the ten definitions and the value `image` that they share today;
/// - nothing that both have differs, whether or not it is one of those.
#[test]
fn what_both_charts_have_is_one_text() {
    let cell: Value = serde_json::from_str(include_str!(
        "../../../../../../../charts/firstorder/values.schema.json"
    ))
    .unwrap();
    let pool: Value = serde_json::from_str(include_str!(
        "../../../../../../../charts/firstorder-pool/values.schema.json"
    ))
    .unwrap();

    let found = unlike(
        &parts("firstorder", &CELL, &cell),
        &parts("firstorder-pool", &POOL, &pool),
        &SHARED,
    );

    assert_eq!(found, Vec::<String>::new());
}

/// The helpers of a small chart, whose prefix is `a`.
const FIRST: &str = r#"
{{- /* The name. */ -}}
{{- define "a.name" -}}
{{- if .part -}}
{{ .part }}
{{- end -}}
{{- end -}}

{{- /* The labels, in the first's words. */ -}}
{{- define "a.labels" -}}
part: {{ include "a.name" . }}
{{- end -}}

{{- define "a.pod" -}}
automountServiceAccountToken: false
enableServiceLinks: false
{{- end -}}

{{- define "a.own" -}}
own: true
{{- end -}}
"#;

/// The helpers of another, whose prefix is `b`, and which holds a copy of three of the first's.
const SECOND: &str = r#"
{{- define "b.pod" -}}
enableServiceLinks: false
{{- end -}}

{{- define "b.name" -}}
{{- if .part -}}
{{ .part }}
{{- end -}}
{{- end -}}

{{- /* The labels, in the second's. */ -}}
{{- define "b.labels" -}}
part: {{ include "b.name" . }}
{{- end -}}
"#;

/// Returns the text of a small chart's schema of values, each of whose descriptions is `words`.
fn schema(words: &str) -> String {
    json!({
        "properties": { "image": { "description": words, "pattern": "^sha256:" } },
        "definitions": {
            "range": {
                "description": words,
                "properties": { "description": { "pattern": "^[a-z]+$" } },
                "anyOf": [{ "description": words, "pattern": "^[0-9]+$" }]
            }
        }
    })
    .to_string()
}

/// A part that both charts have and that differs is found by its name, whether or not it is listed, and so is a listed one that one chart lost.
///
/// Scenario: two small charts share a helper that includes another, the helper `pod`, a definition and the image's schema, of which the helper `pod`, `name` and the definition are listed; a comment and a description differ, and the first alone has a helper of its own. Then one fault at a time is planted in the text of one of them: a body that changes, an include of another helper, a line more in either `pod`, the first's `pod` without its one line, and with that line changed, a pattern of the definition, a property of it that is named `description`, the image's pattern, and a listed helper and a listed definition by another name.
///
/// Expected behavior:
/// - with no fault, nothing is found;
/// - each fault is found alone, by the name of the part, as one that differs or as one that is not in both.
#[test]
fn a_part_that_differs_or_that_one_chart_lost_is_found_by_its_name() {
    let (first_schema, second_schema) = (schema("The first's."), schema("The second's."));
    let texts = [FIRST, &first_schema, SECOND, &second_schema];
    let read = |texts: [&str; 4]| {
        let [one, one_schema, other, other_schema] = texts;
        let schema = |text: &str| serde_json::from_str::<Value>(text).unwrap();
        unlike(
            &parts("a", &[one], &schema(one_schema)),
            &parts("b", &[other], &schema(other_schema)),
            &["definition `range`", "helper `name`", "helper `pod`"],
        )
    };
    // Which text is changed, from what, to what; and what is then found.
    let faults = [
        (2, "{{ .part }}", "{{ .root }}", "helper `name` differs"),
        (
            2,
            "include \"b.name\"",
            "include \"b.pod\"",
            "helper `labels` differs",
        ),
        (
            0,
            "Links: false",
            "Links: false\nmore: 1",
            "helper `pod` differs",
        ),
        (
            2,
            "Links: false",
            "Links: false\nmore: 1",
            "helper `pod` differs",
        ),
        (0, NO_TOKEN, "", "helper `pod` differs"),
        (0, "Token: false", "Token: true", "helper `pod` differs"),
        (3, "^[0-9]+$", "^[0-9]*$", "definition `range` differs"),
        (3, "^[a-z]+$", "^[a-z]*$", "definition `range` differs"),
        (1, "^sha256:", "sha256:", "value `image` differs"),
        (
            2,
            "define \"b.name\"",
            "define \"b.title\"",
            "helper `name` is not in both",
        ),
        (
            3,
            "\"range\"",
            "\"ranges\"",
            "definition `range` is not in both",
        ),
    ];

    let whole = read(texts);
    let found = faults.map(|(at, from, to, _)| {
        let changed = texts[at].replace(from, to);
        assert_ne!(changed, texts[at], "`{from}` is not in the text {at}");
        let mut planted = texts;
        planted[at] = &changed;
        read(planted)
    });

    assert_eq!(whole, Vec::<String>::new());
    for ((at, from, to, expected), found) in faults.into_iter().zip(found) {
        assert_eq!(found, [expected], "text {at}: `{from}` to `{to}`");
    }
}
