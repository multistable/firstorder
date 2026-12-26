// SPDX-License-Identifier: Apache-2.0
//! The checks of the member `charts`, as `verify` runs them, with the pinned helm, kubeconform and ast-grep, and the repository's own `members.toml`, rules and kept schemas, over a chart that each test plants one fault in.
//!
//! `chart/` is a chart that every check takes: a `ConfigMap` of a greeting, with a schema that closes each object, a second file of values, and values that it must refuse.

use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::tree::Tree;

mod escapes;
mod runs;
mod secrets;

/// The repository's root.
const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// The files of the repository that the member's checks read beside the charts: ast-grep's settings with the patterns that they name, the rules of ours that read what a chart gives and what it renders, and the folder of the kept schemas.
const READ: [&str; 6] = [
    "sgconfig.yml",
    "tools/xtask/patterns",
    "tools/xtask/rules/CHART-005.yml",
    "tools/xtask/rules/CHART-006.yml",
    "tools/xtask/rules/SEC-002.yml",
    "tools/xtask/kubernetes",
];

/// The chart's folder in a test's repository.
const CHART: &str = "charts/greeter";

/// The versions of Kubernetes whose schemas are kept, as a finding of CHART-003 names them.
const VERSIONS: &str = "v1.33.0, v1.36.0, v1.37.0";

/// Returns a repository of the test `name`, a checkout of git, with the repository's own members, and the files that their checks read, and with no chart.
pub(crate) fn bare(name: &str) -> Tree {
    let members = fs::read_to_string(format!("{ROOT}/members.toml")).unwrap();
    let tree = Tree::new(name, &members);
    tree.run("git init --quiet");
    for path in READ {
        copied(&tree, Path::new(ROOT), path, path);
    }
    tree.write("charts/AGENTS.md", "The charts.\n");
    tree
}

/// Returns a repository of the test `name` that holds the chart that every check takes, with the rendered copies of what it renders, written by `cargo xtask charts rendered --write` once `plant` has changed it.
fn charted(name: &str, plant: impl FnOnce(&Tree)) -> Tree {
    let tree = bare(name);
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/xtask/charts");
    copied(&tree, &here, "chart", CHART);
    plant(&tree);
    let wrote = tree.xtask("charts rendered --write");
    assert_eq!(wrote.exit, Some(0), "{}{}", wrote.out, wrote.err);
    tree
}

/// Copies the file or the folder `from` of `root` into the repository, at `to`.
fn copied(tree: &Tree, root: &Path, from: &str, to: &str) {
    let path = root.join(from);
    if path.is_file() {
        tree.write(to, &fs::read_to_string(path).unwrap());
        return;
    }
    for entry in fs::read_dir(path).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        copied(
            tree,
            root,
            &format!("{from}/{name}"),
            &format!("{to}/{name}"),
        );
    }
}

/// Returns each finding of a run of the member's checks, as `<rule> <path>:<line>: <message>`, in order, once no tool has failed.
fn found(tree: &Tree) -> Vec<String> {
    found_with(tree, &[])
}

/// Returns what [`found`] does, of a run with the variables `with` too.
fn found_with(tree: &Tree, with: &[(&str, &str)]) -> Vec<String> {
    let line = format!(
        "{} verify --member charts --format json",
        env!("CARGO_BIN_EXE_xtask")
    );
    let said = tree.run_with(&line, with);
    assert!(
        said.err.contains(" and no failed tool in 5 commands"),
        "{}",
        said.err
    );
    let found = said.out.lines().map(|line| {
        let one: Value = serde_json::from_str(line).unwrap();
        let [rule, path, message] =
            ["rule", "path", "message"].map(|key| one[key].as_str().unwrap().to_owned());
        format!("{rule} {path}:{}: {message}", one["line"])
    });
    let mut found: Vec<String> = found.collect();
    found.sort();
    found
}

/// Returns the rule and the place of each finding, as `<rule> <path>:<line>`.
fn placed(found: &[String]) -> Vec<&str> {
    found
        .iter()
        .map(|line| {
            line.split_once(": ")
                .map_or(line.as_str(), |(place, _)| place)
        })
        .collect()
}

/// Returns the line, from 1, of the first line of the rendered copy `name` that opens with `opening`, past its indent.
fn line_of(tree: &Tree, name: &str, opening: &str) -> usize {
    let copy = tree.read(&format!("{CHART}/ci/rendered/{name}"));
    copy.lines()
        .position(|line| line.trim_start().starts_with(opening))
        .unwrap()
        + 1
}

/// The member passes with no chart, and with a chart that every check takes; and `--write` says which rendered copies it wrote.
///
/// Scenario: the checks run where `charts/` holds its hub alone; then the chart is put there, and its rendered copies are written.
///
/// Expected behavior:
/// - with no chart, the run exits 0, with no finding and no failed tool in the five checks;
/// - the write names the rendered copy of `values.yaml` and that of the other file of values, and the run with them exits 0 with no finding.
#[test]
fn the_member_passes_with_no_chart_and_with_one_that_every_check_takes() {
    let none = bare("charts-none");
    let empty = none.xtask("verify --member charts");
    let tree = bare("charts-one");
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/xtask/charts");
    copied(&tree, &here, "chart", CHART);

    let wrote = tree.xtask("charts rendered --write");
    let found = found(&tree);

    assert_eq!(empty.exit, Some(0), "{}", empty.err);
    assert!(
        empty
            .err
            .contains("no finding and no failed tool in 5 commands"),
        "{}",
        empty.err
    );
    assert_eq!(
        wrote.out,
        format!("wrote {CHART}/ci/rendered/values.yaml\nwrote {CHART}/ci/rendered/other.yaml\n")
    );
    assert_eq!(found, Vec::<String>::new());
}

/// A chart that `helm lint` refuses is refused by it, at the template, and by no other check.
///
/// Scenario: the `ConfigMap`'s name is given a character that Kubernetes takes in no name.
///
/// Expected behavior:
/// - the one finding is `helm/lint`'s, at the template.
#[test]
fn a_chart_that_helm_lint_refuses_is_refused() {
    let tree = charted("charts-lint", |tree| {
        let template = tree.read(&format!("{CHART}/templates/configmap.yaml"));
        let named = template.replace("{{ .Release.Name }}", "{{ .Release.Name }}_");
        tree.write(&format!("{CHART}/templates/configmap.yaml"), &named);
    });

    let found = found(&tree);

    assert_eq!(
        placed(&found),
        [format!("helm/lint {CHART}/templates/configmap.yaml:1")],
        "{found:?}"
    );
}

/// A value that the schema does not take is refused, and so is an object of the schema that takes keys it does not name.
///
/// Scenario: `values.yaml` gains a value that the schema does not name, which no template reads; and the schema's object of the greeting gives up its `additionalProperties`.
///
/// Expected behavior:
/// - the findings are CHART-001's: one at the schema, naming the object by its pointer; one at `values.yaml`, with helm's words; and one at the other file of values, which is laid over it; and no other check's.
#[test]
fn a_value_that_the_schema_does_not_take_is_refused() {
    let tree = charted("charts-values", |tree| {
        let values = tree.read(&format!("{CHART}/values.yaml"));
        tree.write(
            &format!("{CHART}/values.yaml"),
            &format!("{values}colour: red\n"),
        );
        let schema = tree.read(&format!("{CHART}/values.schema.json"));
        let opened = schema.replacen("\"additionalProperties\": false,\n      ", "", 1);
        assert_ne!(opened, schema);
        tree.write(&format!("{CHART}/values.schema.json"), &opened);
    });

    let found = found(&tree);

    assert_eq!(
        placed(&found),
        [
            format!("CHART-001 {CHART}/ci/values/other.yaml:1"),
            format!("CHART-001 {CHART}/values.schema.json:1"),
            format!("CHART-001 {CHART}/values.yaml:1"),
        ],
        "{found:?}"
    );
    assert!(
        found[1].contains("The object at `/properties/greeting` of the schema"),
        "{found:?}"
    );
    for taken in [&found[0], &found[2]] {
        assert!(
            taken.contains("additional properties 'colour' not allowed"),
            "{found:?}"
        );
    }
}

/// Values that the chart must refuse are refused where it takes them, where they give no words, and where helm refuses them with others; and a chart with none is refused.
///
/// Scenario: beside the refused values that the chart refuses, one that it takes, one with no line of words, and one whose words are not helm's; then a second repository, whose chart holds no refused values.
///
/// Expected behavior:
/// - each of the three is a finding of CHART-002, at the line of its words, or at its first line where it gives none;
/// - the chart with no refused values is a finding of CHART-002, at the folder.
#[test]
fn values_that_the_chart_takes_and_must_refuse_are_refused() {
    let words = "# SPDX-License-Identifier: Apache-2.0\n# Helm says: minLength\n";
    let tree = charted("charts-refused", |tree| {
        let refused =
            |name: &str, text: &str| tree.write(&format!("{CHART}/ci/refused/{name}"), text);
        refused("taken.yaml", &format!("{words}greeting:\n  text: hi\n"));
        refused("silent.yaml", "greeting:\n  text: \"\"\n");
        refused(
            "other.yaml",
            "# Helm says: required\ngreeting:\n  text: \"\"\n",
        );
    });
    let none = charted("charts-unrefused", |tree| {
        tree.run(&format!("rm -r {CHART}/ci/refused"));
    });

    let unrefused = found(&none);
    let found = found(&tree);

    assert_eq!(
        found,
        [
            format!(
                "CHART-002 {CHART}/ci/refused/other.yaml:1: It is refused, and not with `required`: values don't meet the specifications of the schema(s) in the following chart(s): greeter: - at '/greeting/text': minLength: got 0, want 1."
            ),
            format!(
                "CHART-002 {CHART}/ci/refused/silent.yaml:1: It gives no line `# Helm says: <words>`, the words that helm refuses it with."
            ),
            format!("CHART-002 {CHART}/ci/refused/taken.yaml:2: The chart takes it."),
        ]
    );
    assert_eq!(
        placed(&unrefused),
        [format!("CHART-002 {CHART}/ci/refused:1")]
    );
}

/// A manifest that its kind's schema refuses is refused at every kept version, and so is a kind whose schema is not kept.
///
/// Scenario: the `ConfigMap` is given an `immutable` that is text, where its schema asks for a boolean, and a `ReplicationController` is rendered beside it: a kind of Kubernetes' own, which Deployments replace, so that no chart renders it and no schema of it is kept.
///
/// Expected behavior:
/// - each rendered copy holds two findings of CHART-003, one for each manifest, each naming the three kept versions; and no other check's.
#[test]
fn a_manifest_that_its_kind_s_schema_refuses_is_refused() {
    let tree = charted("charts-manifests", |tree| {
        let template = tree.read(&format!("{CHART}/templates/configmap.yaml"));
        tree.write(
            &format!("{CHART}/templates/configmap.yaml"),
            &format!("{template}immutable: \"yes\"\n"),
        );
        let unkept =
            "apiVersion: v1\nkind: ReplicationController\nmetadata:\n  name: {{ .Release.Name }}\n";
        tree.write(
            &format!("{CHART}/templates/replicationcontroller.yaml"),
            unkept,
        );
    });

    let found = found(&tree);

    let copy = |name: &str| format!("CHART-003 {CHART}/ci/rendered/{name}:1");
    assert_eq!(
        placed(&found),
        [
            copy("other.yaml"),
            copy("other.yaml"),
            copy("values.yaml"),
            copy("values.yaml")
        ],
        "{found:?}"
    );
    let said = |what: &str| {
        found
            .iter()
            .filter(|line| line.contains(what) && line.ends_with(&format!(", at {VERSIONS}.")))
            .count()
    };
    assert_eq!(
        said("The ConfigMap `greeter` of `v1` does not pass its schema: at `/immutable`: "),
        2,
        "{found:?}"
    );
    assert_eq!(
        said(
            "The ReplicationController `greeter` of `v1` is not judged: could not find schema for ReplicationController"
        ),
        2,
        "{found:?}"
    );
}

/// A rendered copy that the chart no longer renders is refused, and so are a file of values whose rendered copy is not kept and a rendered copy that no file of values renders.
///
/// Scenario: once the rendered copies are written, the template's greeting gains a word; the rendered copy of the other file of values is taken away; and a rendered copy is kept that no file of values is named for.
///
/// Expected behavior:
/// - the findings are CHART-004's: at the line of the greeting in the rendered copy of `values.yaml`, with both lines; at the missing rendered copy; and at the stray one; and no other check's.
#[test]
fn a_rendered_copy_that_the_chart_no_longer_renders_is_refused() {
    let tree = charted("charts-rendered", |_| {});
    let template = tree.read(&format!("{CHART}/templates/configmap.yaml"));
    tree.write(
        &format!("{CHART}/templates/configmap.yaml"),
        &template.replace("| quote", "| printf \"%s!\" | quote"),
    );
    tree.run(&format!("rm {CHART}/ci/rendered/other.yaml"));
    tree.write(&format!("{CHART}/ci/rendered/gone.yaml"), "");
    let line = line_of(&tree, "values.yaml", "greeting:");

    let found = found(&tree);

    let copy = |name: &str, line: usize| format!("CHART-004 {CHART}/ci/rendered/{name}:{line}");
    assert_eq!(
        placed(&found),
        [
            copy("gone.yaml", 1),
            copy("other.yaml", 1),
            copy("values.yaml", line)
        ],
        "{found:?}"
    );
    assert!(
        found[2].contains(
            "it keeps `greeting: \"hello\"`, and the chart renders `greeting: \"hello!\"`"
        ),
        "{found:?}"
    );
}

/// A chart that makes a Secret is refused, at the Secret's kind in each rendered copy.
///
/// Scenario: a template renders a Secret, whose kind's schema stands in the kept ones for the test, so that the Secret is the one fault.
///
/// Expected behavior:
/// - the findings are CHART-005's, one at the line of `kind: Secret` in each rendered copy; and no other check's.
#[test]
fn a_chart_that_makes_a_secret_is_refused() {
    let tree = charted("charts-secret", |tree| {
        stands_in(tree, "secret-v1.json");
        let secret = "apiVersion: v1\nkind: Secret\nmetadata:\n  name: {{ .Release.Name }}\nstringData:\n  word: open\n";
        tree.write(&format!("{CHART}/templates/secret.yaml"), secret);
    });

    let found = found(&tree);

    let line = line_of(&tree, "values.yaml", "kind: Secret");
    let copy = |name: &str| format!("CHART-005 {CHART}/ci/rendered/{name}:{line}");
    assert_eq!(
        placed(&found),
        [copy("other.yaml"), copy("values.yaml")],
        "{found:?}"
    );
}

/// An image named by its tag is refused at its line in each rendered copy, and one named by its digest is not.
///
/// Scenario: a template renders a Pod with two containers, one whose image is named by its tag and one by its digest. The Pod's schema stands in the kept ones for the test, so that the tag is the one fault.
///
/// Expected behavior:
/// - the findings are CHART-006's, one at the line of the tagged image in each rendered copy; and no other check's.
#[test]
fn an_image_named_by_its_tag_is_refused() {
    let digest = "0".repeat(64);
    let tree = charted("charts-image", |tree| {
        stands_in(tree, "pod-v1.json");
        let pod = format!(
            "apiVersion: v1\nkind: Pod\nmetadata:\n  name: {{{{ .Release.Name }}}}\nspec:\n  containers:\n    - name: tagged\n      image: registry.example/greeter:1.0\n    - name: pinned\n      image: registry.example/greeter@sha256:{digest}\n"
        );
        tree.write(&format!("{CHART}/templates/pod.yaml"), &pod);
    });

    let found = found(&tree);

    let line = line_of(&tree, "values.yaml", "image: registry.example/greeter:1.0");
    let copy = |name: &str| format!("CHART-006 {CHART}/ci/rendered/{name}:{line}");
    assert_eq!(
        placed(&found),
        [copy("other.yaml"), copy("values.yaml")],
        "{found:?}"
    );
}

/// Puts a schema that takes any object in the place of the kept schema `file`, at each kept version.
fn stands_in(tree: &Tree, file: &str) {
    for version in VERSIONS.split(", ") {
        tree.write(
            &format!("tools/xtask/kubernetes/{version}/{file}"),
            "{\"type\": \"object\"}\n",
        );
    }
}
