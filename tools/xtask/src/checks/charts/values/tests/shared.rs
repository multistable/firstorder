// SPDX-License-Identifier: Apache-2.0
//! What the two charts both have, each helper and each definition of their schemas by its name, held to be one text: the pool's chart holds a copy of what the chart of a cell's control plane has, since no chart here takes another as a dependency.
//!
//! It does not see a file of helpers that [`CELL`] or [`POOL`] does not list; a shape that stands under `properties` of a schema and is no definition, but `image`'s; a default of `values.yaml`; two files of refused values of one name; `.helmignore` and `Chart.yaml`; nor one thing that the charts write under two names, or that one of them writes in line. The last stands today, twice: the chart of a pool writes ranges of addresses by its helper `network.ranges`, and the chart `firstorder` writes them in line, in `templates/networkpolicy.yaml`; and the chart `firstorder` writes the rule for the address that hands a pod its cloud role by its helper `network.cloud-role`, and the chart of a pool writes it in line, in `templates/networkpolicy-sessions.yaml`.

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

/// The name of each thing that both charts have: one that both come to have is compared as it lands, and is refused until it is listed here, so that none leaves one chart later, or changes its name there, unseen.
const SHARED: [&str; 21] = [
    "definition `cidr`",
    "definition `cpu`",
    "definition `key`",
    "definition `labels`",
    "definition `memory`",
    "definition `metadata`",
    "definition `name`",
    "definition `outside`",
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

/// Returns each helper that `template` defines in the one form that is read, `{{- define "<prefix>.<name>" -}}` to `{{- end -}}`: its name, its text to its last `end` in that form, and what follows that `end`, up to the next helper.
fn helpers<'a>(prefix: &str, template: &'a str) -> Vec<(&'a str, &'a str, &'a str)> {
    let opens = format!("{{{{- define \"{prefix}.");
    let read = template.split(&opens).skip(1).map(|helper| {
        let (name, text) = helper.split_once('"').unwrap_or((helper, ""));
        let (body, after) = text.rsplit_once("{{- end -}}").unwrap_or(("", text));
        (name, body, after)
    });
    read.collect()
}

/// Returns what follows the comments that `text` opens with, and the space around them.
fn past_comments(text: &str) -> &str {
    let text = text.trim_start();
    let opened = text
        .strip_prefix("{{- /*")
        .or_else(|| text.strip_prefix("{{/*"));
    let closed = opened.and_then(|comment| comment.split_once("*/"));
    let after = closed.and_then(|(_, after)| {
        after
            .strip_prefix(" -}}")
            .or_else(|| after.strip_prefix("}}"))
    });
    after.map_or(text, past_comments)
}

/// Returns a sentence for each way in which `templates` hold a helper that [`parts`] would not read whole: more `define` actions, of any spacing, than helpers in the one form; and a text that is no comment after the last `end` of a helper, as where the helper closes in another form.
fn unread(prefix: &str, templates: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    for template in templates {
        let actions = template.split("{{").skip(1);
        let defined = actions
            .filter(|action| {
                let action = action.strip_prefix('-').unwrap_or(action);
                action.trim_start().starts_with("define")
            })
            .count();
        let read = helpers(prefix, template);
        if defined != read.len() {
            found.push(format!(
                "{defined} helpers are defined, and {} of them open as `{{{{- define \"{prefix}.<name>\"`",
                read.len()
            ));
        }
        let open = read
            .into_iter()
            .filter(|(_, _, after)| !past_comments(after).is_empty());
        found.extend(open.map(|(name, ..)| {
            format!("helper `{name}` has more than a comment after its last `{{{{- end -}}}}`")
        }));
    }
    found
}

/// Returns, by its name, each part of a chart that another may hold a copy of: each helper that `templates` define, as [`helpers`] reads it, with the chart's `prefix` taken off each name that it includes, so that the comment above it is no part of it; and, with no description, each definition of `schema` and the schema of the value `image`.
fn parts(prefix: &str, templates: &[&str], schema: &Value) -> BTreeMap<String, Value> {
    let prefixed = format!("\"{prefix}.");
    let mut found = BTreeMap::new();
    for template in templates {
        for (name, body, _) in helpers(prefix, template) {
            let body = body.replace(&prefixed, "\"");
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

/// Returns each of `shared` that one of the two charts does not have; then each part that both have and `shared` does not name; and then each part that both have, whether or not `shared` names it, that is not one text in both.
fn unlike(
    cell: &BTreeMap<String, Value>,
    pool: &BTreeMap<String, Value>,
    shared: &[&str],
) -> Vec<String> {
    let left = shared
        .iter()
        .filter(|name| !cell.contains_key(**name) || !pool.contains_key(**name))
        .map(|name| format!("{name} is not in both"));
    let unlisted = cell
        .keys()
        .filter(|name| pool.contains_key(*name) && !shared.contains(&name.as_str()))
        .map(|name| format!("{name} is in both, and is not listed"));
    let differing = cell
        .iter()
        .filter(|(name, part)| pool.get(*name).is_some_and(|copy| !alike(name, part, copy)))
        .map(|(name, _)| format!("{name} differs"));
    left.chain(unlisted).chain(differing).collect()
}

/// Each helper, each definition and the image's schema that both charts have is one text in both, but for the descriptions, the comment above a helper and one line of the helper `pod`: a difference is a mend that one chart alone was given.
///
/// Scenario: the helpers that the templates of the charts `firstorder` and `firstorder-pool` define, each with its chart's prefix taken off, and the schemas of their values, each read as the repository keeps it; what both have is found by its name.
///
/// Expected behavior:
/// - each helper of both charts is read whole;
/// - both charts have the eight helpers, the twelve definitions and the value `image` that [`SHARED`] lists, and nothing else is in both;
/// - nothing that both have differs.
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

    assert_eq!(
        unread("firstorder", &CELL),
        Vec::<String>::new(),
        "in `charts/firstorder/`"
    );
    assert_eq!(
        unread("firstorder-pool", &POOL),
        Vec::<String>::new(),
        "in `charts/firstorder-pool/`"
    );
    assert_eq!(
        found,
        Vec::<String>::new(),
        "`charts/firstorder/` is the source of what both have, and `charts/firstorder-pool/` holds its copy; the name of each is listed in `SHARED`"
    );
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

/// A part that both charts have and that differs is found by its name, whether or not it is listed, and so is a listed one that one chart lost, and one that both have and nothing lists.
///
/// Scenario: two small charts share a helper that includes another, the helper `pod`, a definition and the image's schema, each of which is listed; a comment and a description differ, and the first alone has a helper of its own. Then one fault at a time is planted in the text of one of them: a body that changes, an include of another helper, a line more in either `pod`, the first's `pod` without its one line, and with that line changed, a pattern of the definition, a property of it that is named `description`, the image's pattern, a listed helper and a listed definition by another name, and a copy of the first's own helper, whole and with another body.
///
/// Expected behavior:
/// - with no fault, nothing is found;
/// - each fault is found alone, by the name of the part, as one that differs or as one that is not in both; the copy, as one that is not listed; and the copy with another body, as that and as one that differs.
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
            &[
                "definition `range`",
                "helper `labels`",
                "helper `name`",
                "helper `pod`",
                "value `image`",
            ],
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
        (
            2,
            "{{- define \"b.pod\"",
            "{{- define \"b.own\" -}}\nown: true\n{{- end -}}\n{{- define \"b.pod\"",
            "helper `own` is in both, and is not listed",
        ),
        (
            2,
            "{{- define \"b.pod\"",
            "{{- define \"b.own\" -}}\nown: 1\n{{- end -}}\n{{- define \"b.pod\"",
            "helper `own` is in both, and is not listed; helper `own` differs",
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
        assert_eq!(found.join("; "), expected, "text {at}: `{from}` to `{to}`");
    }
}

/// A helper that would not be read whole is refused, and a comment after a helper is not.
///
/// Scenario: the helpers of a small chart, some with a comment above them and one with an inner `end` in the form that closes a helper; then with a comment more after the last, in either form of one. Then one fault at a time: a helper that opens with other spacing, with no `-`, on a new line, or under another prefix; one that closes in another form after an inner `end` in the first form; one that closes so with no `end` before it; and a text after a helper, before the next one and after the last.
///
/// Expected behavior:
/// - with no fault, and with either comment more, nothing is refused;
/// - each fault is refused alone: a helper that opens otherwise by how many are defined and how many are read, and any other by the name of its helper.
#[test]
fn a_helper_that_would_not_be_read_whole_is_refused() {
    let commented = [
        format!("{FIRST}\n{{{{/* The last. */}}}}\n"),
        format!("{FIRST}\n{{{{- /* The last. */ -}}}}\n"),
    ];
    let opened =
        "4 helpers are defined, and 3 of them open as `{{- define \"a.<name>\"`".to_owned();
    let closed = |name: &str| {
        format!("helper `{name}` has more than a comment after its last `{{{{- end -}}}}`")
    };
    let last = "own: true\n{{- end -}}";
    // What is changed, from what, to what; and what is then refused.
    let faults = [
        ("{{- define \"a.name\"", "{{ define \"a.name\"", &opened),
        ("{{- define \"a.name\"", "{{define \"a.name\"", &opened),
        ("{{- define \"a.name\"", "{{-  define \"a.name\"", &opened),
        ("{{- define \"a.name\"", "{{- define  \"a.name\"", &opened),
        ("{{- define \"a.name\"", "{{-\ndefine \"a.name\"", &opened),
        ("{{- define \"a.name\"", "{{- define \"c.name\"", &opened),
        (
            "{{- end -}}\n{{- end -}}",
            "{{- end -}}\n{{- end }}",
            &closed("name"),
        ),
        (last, "own: true\n{{- end }}", &closed("own")),
        (
            "{{- define \"a.pod\"",
            "more: 1\n{{- define \"a.pod\"",
            &closed("labels"),
        ),
        (last, "own: true\n{{- end -}}\nmore: 1", &closed("own")),
    ];

    let whole = unread("a", &[FIRST]);
    let more = commented.each_ref().map(|text| unread("a", &[text]));
    let found = faults.map(|(from, to, _)| {
        assert_eq!(FIRST.matches(from).count(), 1, "`{from}`");
        unread("a", &[&FIRST.replace(from, to)])
    });

    assert_eq!(whole, Vec::<String>::new());
    assert_eq!(more, [Vec::<String>::new(), Vec::new()]);
    for ((from, to, expected), found) in faults.into_iter().zip(found) {
        assert_eq!(found, [expected.as_str()], "`{from}` to `{to}`");
    }
}
