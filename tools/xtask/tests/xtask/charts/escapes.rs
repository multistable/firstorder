// SPDX-License-Identifier: Apache-2.0
//! The forms by which a fault could pass the member's checks unseen, each planted in the chart that every check takes: a file of values that helm does not render with, files that are not named as the checks read them, and manifests and schemas written in another of their forms.

use super::{CHART, charted, found, placed};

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
