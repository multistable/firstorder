// SPDX-License-Identifier: Apache-2.0
//! The forms by which a fault could pass the member's checks unseen, each planted in the chart that every check takes: a file of values that helm does not render with, files that are not named as the checks read them, and manifests and schemas written in another of their forms; and a file that git ignores, which is no fault.

use super::{CHART, charted, found, line_of, stands_in};
use crate::tree::placed;

/// A file of values that the chart does not render with is refused at that file, with helm's words, though `helm lint` takes it.
///
/// Scenario: once the rendered copies are written, the template asks for a value by `required` that no file of values sets, which `helm lint` warns of and passes.
///
/// Expected behavior:
/// - the findings are CHART-004's, one at `values.yaml` and one at the other file of values, each with helm's words; and no other check's.
#[test]
fn a_file_of_values_that_the_chart_does_not_render_with_is_refused() {
    let tree = charted("charts-unrendered", |_| {});
    let template = tree.read(&format!("{CHART}/templates/configmap.yaml"));
    let asked = "  digest: {{ required \"a digest is required\" .Values.digest | quote }}\n";
    tree.write(
        &format!("{CHART}/templates/configmap.yaml"),
        &format!("{template}{asked}"),
    );

    let found = found(&tree);

    assert_eq!(
        placed(&found),
        [
            format!("CHART-004 {CHART}/ci/values/other.yaml:1"),
            format!("CHART-004 {CHART}/values.yaml:1"),
        ],
        "{found:?}"
    );
    for refused in &found {
        assert!(refused.contains("a digest is required"), "{found:?}");
    }
}

/// A file under a chart's `ci/` that is not named `<name>.yaml` in lower case is refused, and so is a file of values that takes the name of `values.yaml`, whose rendered copy is the chart's own.
///
/// Scenario: before the rendered copies are written, `ci/values/` gains `prod.yml`, `Prod.YAML` and `values.yaml`, each with another greeting; `ci/refused/` gains `typo.yml`; and `ci/rendered/` gains `stray.yml`.
///
/// Expected behavior:
/// - each of the five is a finding at its file: CHART-002's for the refused values, and CHART-004's for the others; and no other check's, and no rendered copy is written for any of them.
#[test]
fn a_file_that_is_not_named_as_the_checks_read_it_is_refused() {
    let greeting = "greeting:\n  text: good night\n";
    let tree = charted("charts-named", |tree| {
        for file in [
            "values/prod.yml",
            "values/Prod.YAML",
            "values/values.yaml",
            "refused/typo.yml",
            "rendered/stray.yml",
        ] {
            tree.write(&format!("{CHART}/ci/{file}"), greeting);
        }
    });

    let found = found(&tree);

    assert_eq!(
        placed(&found),
        [
            format!("CHART-002 {CHART}/ci/refused/typo.yml:1"),
            format!("CHART-004 {CHART}/ci/rendered/stray.yml:1"),
            format!("CHART-004 {CHART}/ci/values/Prod.YAML:1"),
            format!("CHART-004 {CHART}/ci/values/prod.yml:1"),
            format!("CHART-004 {CHART}/ci/values/values.yaml:1"),
        ],
        "{found:?}"
    );
    assert_eq!(
        tree.run(&format!("ls {CHART}/ci/rendered")).out,
        "other.yaml\nstray.yml\nvalues.yaml\n"
    );
}

/// A file under a chart's `ci/` that git ignores is no file of the chart's, and no finding.
///
/// Scenario: the person's own git settings ignore `.DS_Store`, and one stands in each of the chart's `ci/values/`, `ci/refused/` and `ci/rendered/`.
///
/// Expected behavior:
/// - git lists none of the three, and the member gives no finding.
#[test]
fn a_file_that_git_ignores_is_no_finding() {
    let tree = charted("charts-ignored", |tree| {
        tree.write("global", "[core]\n\texcludesFile = {root}/ignored\n");
        tree.write("ignored", ".DS_Store\n");
        for folder in ["values", "refused", "rendered"] {
            tree.write(&format!("{CHART}/ci/{folder}/.DS_Store"), "\0\u{1}");
        }
    });

    let found = found(&tree);

    assert_eq!(found, Vec::<String>::new());
    let status = tree.run("git status --porcelain --untracked-files=all").out;
    assert!(status.contains("ci/values/other.yaml"), "{status}");
    assert!(!status.contains(".DS_Store"), "{status}");
}

/// A rendered copy that git ignores is no kept copy, to the check of the rendered copies as to the check of their manifests, as in a clone, which lacks it.
///
/// Scenario: the repository's own exclude file ignores the rendered copy of the other file of values, and the `ConfigMap` is given an `immutable` that is text, which its schema refuses; then the rendered copies are written, the ignored one among them.
///
/// Expected behavior:
/// - the findings are CHART-003's at the rendered copy of `values.yaml`, and CHART-004's at the ignored copy, that the chart keeps no rendered copy of what it renders with the other file of values; and no other.
#[test]
fn a_rendered_copy_that_git_ignores_is_not_kept() {
    let tree = charted("charts-ignored-copy", |tree| {
        tree.write(
            ".git/info/exclude",
            &format!("/{CHART}/ci/rendered/other.yaml\n"),
        );
        let template = tree.read(&format!("{CHART}/templates/configmap.yaml"));
        tree.write(
            &format!("{CHART}/templates/configmap.yaml"),
            &format!("{template}immutable: \"yes\"\n"),
        );
    });

    let found = found(&tree);

    assert_eq!(
        placed(&found),
        [
            format!("CHART-003 {CHART}/ci/rendered/values.yaml:1"),
            format!("CHART-004 {CHART}/ci/rendered/other.yaml:1"),
        ],
        "{found:?}"
    );
    assert!(
        found[1].contains("keeps no rendered copy of what it renders with"),
        "{found:?}"
    );
}

/// A Secret whose kind is quoted, and an image named by its tag in a mapping of flow style, are refused; an image named by its digest in single quotes is not.
///
/// Scenario: the templates render three Secrets, one whose kind is in double quotes, one in single quotes, and one written as JSON, and a Pod with two containers: one written in flow style, whose image is named by its tag in double quotes, and one whose image is named by its digest in single quotes. The two kinds' schemas stand in the kept ones for the test.
///
/// Expected behavior:
/// - in each rendered copy, CHART-005 refuses each Secret at the line of its kind, and CHART-006 the flow-style container at its line; and no other finding.
#[test]
fn a_secret_and_an_image_in_another_form_of_yaml_are_refused() {
    let digest = "0".repeat(64);
    let tree = charted("charts-forms", |tree| {
        stands_in(tree, "secret-v1.json");
        stands_in(tree, "pod-v1.json");
        let secrets = "apiVersion: v1\nkind: \"Secret\"\nmetadata:\n  name: double\n---\napiVersion: v1\nkind: 'Secret'\nmetadata:\n  name: single\n---\n{\"apiVersion\": \"v1\", \"kind\": \"Secret\", \"metadata\": {\"name\": \"json\"}}\n";
        tree.write(&format!("{CHART}/templates/secrets.yaml"), secrets);
        let pod = format!(
            "apiVersion: v1\nkind: Pod\nmetadata:\n  name: greeter\nspec:\n  containers:\n    - {{name: tagged, image: \"registry.example/greeter:1.0\"}}\n    - name: pinned\n      image: 'registry.example/greeter@sha256:{digest}'\n"
        );
        tree.write(&format!("{CHART}/templates/pod.yaml"), &pod);
    });

    let found = found(&tree);

    let at = |rule: &str, name: &str, opening: &str| {
        let line = line_of(&tree, name, opening);
        format!("{rule} {CHART}/ci/rendered/{name}:{line}")
    };
    let mut expected = Vec::new();
    for name in ["other.yaml", "values.yaml"] {
        expected.push(at("CHART-005", name, "kind: \"Secret\""));
        expected.push(at("CHART-005", name, "kind: 'Secret'"));
        expected.push(at("CHART-005", name, "{\"apiVersion\": \"v1\", \"kind\""));
        expected.push(at("CHART-006", name, "- {name: tagged"));
    }
    expected.sort();
    assert_eq!(placed(&found), expected, "{found:?}");
}

/// A schema whose object is closed by `unevaluatedProperties`, and names its keys in the parts of an `allOf`, is closed, and refuses a key that no part names.
///
/// Scenario: the chart's schema names the greeting's key in an `allOf` of the greeting's object, which `unevaluatedProperties` closes; then a file of values sets a key that no part names.
///
/// Expected behavior:
/// - with the chart's own values, the member gives no finding;
/// - with the other key, the one finding is CHART-001's, at that file, with helm's words.
#[test]
fn an_object_that_unevaluated_properties_closes_is_closed() {
    let schema = r#"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "greeting": {
      "type": "object",
      "unevaluatedProperties": false,
      "allOf": [{ "properties": { "text": { "type": "string", "minLength": 1 } } }]
    }
  }
}
"#;
    let tree = charted("charts-evaluated", |tree| {
        tree.write(&format!("{CHART}/values.schema.json"), schema);
    });
    let closed = found(&tree);
    let other = format!("{CHART}/ci/values/other.yaml");
    tree.write(&other, "greeting:\n  text: good day\n  colour: red\n");

    let refused = found(&tree);

    assert_eq!(closed, Vec::<String>::new());
    assert_eq!(
        placed(&refused),
        [format!("CHART-001 {other}:1")],
        "{refused:?}"
    );
}

/// A part that gives an `additionalProperties` of `true` opens the object that `unevaluatedProperties` closes, and is refused, though helm takes a key that no part names.
///
/// Scenario: the chart's schema names the greeting's key in the one part of an `anyOf` of the greeting's object, which `unevaluatedProperties` closes, and that part gives an `additionalProperties` of `true`; and the other file of values sets a key that no part names.
///
/// Expected behavior:
/// - the one finding is CHART-001's, at the schema, naming the part by its pointer; helm takes the other file of values, and no finding names it.
#[test]
fn a_part_that_takes_every_key_opens_the_object_that_it_stands_in_the_place_of() {
    let schema = r#"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "greeting": {
      "type": "object",
      "unevaluatedProperties": false,
      "anyOf": [
        {
          "properties": { "text": { "type": "string", "minLength": 1 } },
          "additionalProperties": true
        }
      ]
    }
  }
}
"#;
    let tree = charted("charts-opened", |tree| {
        tree.write(&format!("{CHART}/values.schema.json"), schema);
        tree.write(
            &format!("{CHART}/ci/values/other.yaml"),
            "greeting:\n  text: good day\n  colour: red\n",
        );
    });

    let found = found(&tree);

    assert_eq!(
        placed(&found),
        [format!("CHART-001 {CHART}/values.schema.json:1")],
        "{found:?}"
    );
    assert!(
        found[0].contains("`/properties/greeting/anyOf/0`"),
        "{found:?}"
    );
}

/// A part that gives an `additionalProperties` of `true` under an object that `unevaluatedProperties` closes is refused with the move that mends it, to take the `true` away, and not to give it `false`, which would refuse the keys that the object names beside it.
///
/// Scenario: the chart's schema closes the greeting's object by `unevaluatedProperties`, names a key of its own there, and names the text in the one part of an `anyOf`, which gives an `additionalProperties` of `true`; the other file of values sets the text and the object's own key.
///
/// Expected behavior:
/// - the one finding is CHART-001's, at the schema, naming the part by its pointer and saying to take the `true` away;
/// - the rule's own fix says the same move.
#[test]
fn a_part_that_takes_every_key_is_refused_with_the_move_that_mends_it() {
    let schema = r#"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "greeting": {
      "type": "object",
      "unevaluatedProperties": false,
      "properties": { "extra": { "type": "string" } },
      "anyOf": [
        {
          "properties": { "text": { "type": "string", "minLength": 1 } },
          "additionalProperties": true
        }
      ]
    }
  }
}
"#;
    let tree = charted("charts-mended", |tree| {
        tree.write(&format!("{CHART}/values.schema.json"), schema);
        tree.write(
            &format!("{CHART}/ci/values/other.yaml"),
            "greeting:\n  text: good day\n  extra: more\n",
        );
    });

    let found = found(&tree);
    let explained = tree.xtask("explain CHART-001");

    assert_eq!(
        placed(&found),
        [format!("CHART-001 {CHART}/values.schema.json:1")],
        "{found:?}"
    );
    assert!(
        found[0].contains("`/properties/greeting/anyOf/0`")
            && found[0].contains("take the `true` away"),
        "{found:?}"
    );
    assert!(
        explained.out.contains("take the `true` away"),
        "{}{}",
        explained.out,
        explained.err
    );
}

/// An object that `unevaluatedProperties` closes, and that takes the keys of a definition by `$ref`, is closed, and so is the definition, where it stands under `$defs`.
///
/// Scenario: the chart's schema gives the greeting's object a `$ref` to a definition that names the greeting's text, a key of its own, and `unevaluatedProperties` of `false`; the definition gives nothing that closes it. The other file of values sets the greeting's own key; then a key that neither names.
///
/// Expected behavior:
/// - with the chart's own values and the greeting's own key, the member gives no finding;
/// - with the other key, the one finding is CHART-001's, at that file, with helm's words.
#[test]
fn a_definition_that_a_closed_object_takes_by_ref_is_closed() {
    let schema = r##"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "greeting": {
      "$ref": "#/$defs/base",
      "properties": { "extra": { "type": "string" } },
      "unevaluatedProperties": false
    }
  },
  "$defs": {
    "base": {
      "type": "object",
      "properties": { "text": { "type": "string", "minLength": 1 } }
    }
  }
}
"##;
    let other = format!("{CHART}/ci/values/other.yaml");
    let tree = charted("charts-referred", |tree| {
        tree.write(&format!("{CHART}/values.schema.json"), schema);
        tree.write(&other, "greeting:\n  text: good day\n  extra: more\n");
    });
    let closed = found(&tree);
    tree.write(&other, "greeting:\n  text: good day\n  colour: red\n");

    let refused = found(&tree);

    assert_eq!(closed, Vec::<String>::new());
    assert_eq!(
        placed(&refused),
        [format!("CHART-001 {other}:1")],
        "{refused:?}"
    );
}

/// A definition that a closed object takes by its pointer is open where an object that nothing closes takes it by its anchor, which the walk does not follow, though helm takes a key that the definition does not name there.
///
/// Scenario: the chart's schema gives the greeting's object a `$ref` to a definition by its pointer, and `unevaluatedProperties` of `false`; another object of the values takes the same definition by `$ref` to its `$anchor`, and nothing closes it; and the other file of values sets that object's text and a key that the definition does not name.
///
/// Expected behavior:
/// - the one finding is CHART-001's, at the schema, naming the definition by its pointer; helm takes the other file of values, and no finding names it.
#[test]
fn a_definition_that_an_open_object_takes_by_its_anchor_is_open() {
    let schema = r##"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "greeting": { "$ref": "#/$defs/g", "unevaluatedProperties": false },
    "other": { "$ref": "#g" }
  },
  "$defs": {
    "g": {
      "$anchor": "g",
      "type": "object",
      "properties": { "text": { "type": "string", "minLength": 1 } }
    }
  }
}
"##;
    let tree = charted("charts-anchored", |tree| {
        tree.write(&format!("{CHART}/values.schema.json"), schema);
        tree.write(
            &format!("{CHART}/ci/values/other.yaml"),
            "other:\n  text: x\n  colour: red\n",
        );
    });

    let found = found(&tree);

    assert_eq!(
        placed(&found),
        [format!("CHART-001 {CHART}/values.schema.json:1")],
        "{found:?}"
    );
    assert!(found[0].contains("`/$defs/g`"), "{found:?}");
}
