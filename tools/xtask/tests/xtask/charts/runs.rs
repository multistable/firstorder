// SPDX-License-Identifier: Apache-2.0
//! How the member's checks run: with none of the settings of a person's own cluster, with one namespace for the release in every render, and with `--write` taken by the one check that writes.

use super::{CHART, TAKEN, bare, charted, found};
use crate::tree::unread;

/// What a person's own settings of a cluster say: a context whose namespace is not the one that the checks give a release.
const KUBECONFIG: &str = "apiVersion: v1\nkind: Config\ncurrent-context: elsewhere\ncontexts:\n  - name: elsewhere\n    context:\n      cluster: elsewhere\n      namespace: elsewhere\nclusters:\n  - name: elsewhere\n    cluster:\n      server: https://127.0.0.1:1\nusers: []\n";

/// The settings of a cluster that `KUBECONFIG` names change no verdict, since helm runs with a file of its own run's in their place.
///
/// Scenario: the template names its `ConfigMap` with a character that Kubernetes takes in no name wherever the release's namespace is not `namespace-of-the-release`, which every run of helm that renders gives it; the checks run with `KUBECONFIG` naming settings whose context's namespace is another.
///
/// Expected behavior:
/// - the member gives no finding.
#[test]
fn the_settings_of_a_person_s_own_cluster_change_no_verdict() {
    let name = "charts-kubeconfig";
    let tree = charted(name, |tree| {
        let template = tree.read(&format!("{CHART}/templates/configmap.yaml"));
        let named = template.replace(
            "{{ .Release.Name }}",
            "{{ .Release.Name }}{{ if ne .Release.Namespace \"namespace-of-the-release\" }}_{{ end }}",
        );
        tree.write(&format!("{CHART}/templates/configmap.yaml"), &named);
        tree.write("kubeconfig", KUBECONFIG);
    });
    let settings = format!("{}/{name}/kubeconfig", env!("CARGO_TARGET_TMPDIR"));

    let found = tree.found("charts", &[("KUBECONFIG", &settings)]);

    assert_eq!(found, Vec::<String>::new());
}

/// The namespace that a render gives its release is the one in which the check of network policies reads a manifest that names none, so that a policy of every pod is not let stand over a workload of the chart's.
///
/// Scenario: the chart renders a Deployment that names no namespace, with its own policy; the release's namespace, by the template's word for it; and in that one, by the same word, a policy of every pod.
///
/// Expected behavior:
/// - the findings are CHART-007's, two in each rendered copy: the policy of every pod is nobody's, and the Deployment's pods are selected by two; and no other check's.
#[test]
fn a_render_gives_its_release_the_namespace_that_a_manifest_with_none_is_read_in() {
    let tree = charted("charts-namespace", |tree| {
        tree.write(&format!("{CHART}/templates/runner.yaml"), &runner());
    });

    let found = found(&tree);

    let copy = |name: &str| format!("CHART-007 {CHART}/ci/rendered/{name}");
    let nobodys = "The network policy `every` holds in its pod selector the labels of no pod template of a Deployment or a Job in its namespace, exactly.";
    let twice = "The pods of the Deployment `runner` are selected by 2 network policies, `runner`, `every`, where one selects them.";
    let mut said: Vec<(&str, &str)> = found
        .iter()
        .map(|line| {
            let (place, what) = line.split_once(": ").unwrap();
            (place.rsplit_once(':').unwrap().0, what)
        })
        .collect();
    said.sort_unstable();
    let [other, values] = ["other.yaml", "values.yaml"].map(copy);
    assert_eq!(
        said,
        [
            (other.as_str(), nobodys),
            (other.as_str(), twice),
            (values.as_str(), nobodys),
            (values.as_str(), twice),
        ]
    );
}

/// Returns a template that renders a Deployment, `runner`, that names no namespace, and its own policy, let out at the resolver's port alone; the release's namespace; and in it a policy of every pod, `every`, let out at 443 too.
fn runner() -> String {
    let digest = "0".repeat(64);
    let names = "    - to: [{namespaceSelector: {matchLabels: {name: kube-system}}, podSelector: {matchLabels: {app: dns}}}]\n      ports: [{port: 53, protocol: UDP}, {port: 53, protocol: TCP}]\n";
    let outside =
        "    - to: [{ipBlock: {cidr: 0.0.0.0/0}}]\n      ports: [{port: 443, protocol: TCP}]\n";
    let policy = |metadata: &str, selector: &str, egress: &str| {
        format!(
            "---\napiVersion: networking.k8s.io/v1\nkind: NetworkPolicy\nmetadata:\n{metadata}spec:\n  podSelector: {selector}\n  policyTypes: [Ingress, Egress]\n  egress:\n{egress}"
        )
    };
    let deployment = format!(
        "apiVersion: apps/v1\nkind: Deployment\nmetadata:\n  name: runner\nspec:\n  selector:\n    matchLabels: {{part: runner}}\n  template:\n    metadata:\n      labels: {{part: runner}}\n    spec:\n      containers:\n        - name: runner\n          image: registry.example/runner@sha256:{digest}\n"
    );
    let own = policy("  name: runner\n", "{matchLabels: {part: runner}}", names);
    let made =
        "---\napiVersion: v1\nkind: Namespace\nmetadata:\n  name: {{ .Release.Namespace }}\n";
    let every = policy(
        "  name: every\n  namespace: {{ .Release.Namespace }}\n",
        "{}",
        &format!("{names}{outside}"),
    );
    format!("{deployment}{own}{made}{every}")
}

/// A chart whose folder cannot be opened is a failure of each check, and is never taken for a folder that holds no chart.
///
/// Scenario: each check of the charts runs over one chart while nobody may open the chart's folder.
///
/// Expected behavior:
/// - each exits 2, with no finding, and says in one line that the chart's own file cannot be read.
#[test]
fn a_chart_that_cannot_be_opened_is_never_passed_over() {
    let tree = bare("charts-closed");
    tree.takes(TAKEN, CHART);
    let checks = ["lint", "values", "rendered", "manifests"];

    let said = checks.map(|check| {
        let line = format!("charts {check}");
        tree.closed(CHART, || tree.xtask(&line)).whole()
    });

    let own = format!("{CHART}/Chart.yaml");
    assert_eq!(said, checks.map(|_| unread(&own)));
}

/// A file of a chart that cannot be read is a failure that names it, and is never told as one that is not there or that says nothing.
///
/// Scenario: over a chart that every check takes, with its rendered copies, `charts values` runs while nobody may open the chart's schema, and then a file of values that the chart must refuse; and `charts rendered` and `charts manifests` each run while nobody may open a rendered copy. Then the schema and the copy are gone, and `charts values` and `charts rendered` run again.
///
/// Expected behavior:
/// - each of the first four exits 2, with no finding, and says in one line that the file cannot be read, and to see that it can be;
/// - each of the last two exits 1: the first with a finding at the schema, that the chart has none, and the second with one at the copy, that the chart keeps none.
#[test]
fn a_file_of_a_chart_that_cannot_be_read_is_never_told_as_gone() {
    let tree = charted("charts-unread", |_| {});
    let [schema, copy] = ["values.schema.json", "ci/rendered/other.yaml"];
    let runs = [
        (schema, "charts values"),
        ("ci/refused/empty.yaml", "charts values"),
        (copy, "charts rendered"),
        (copy, "charts manifests"),
    ];
    let runs = runs.map(|(file, line)| (format!("{CHART}/{file}"), line));

    let closed = runs
        .each_ref()
        .map(|(file, line)| tree.closed(file, || tree.xtask(line)).whole());
    tree.run(&format!("rm {CHART}/{schema} {CHART}/{copy}"));
    let [values, rendered] = ["charts values", "charts rendered"].map(|line| tree.xtask(line));

    assert_eq!(closed, runs.each_ref().map(|(file, _)| unread(file)));
    for (said, file, what) in [
        (values, schema, "The chart has no schema of its values: "),
        (rendered, copy, "The chart keeps no rendered copy of "),
    ] {
        assert_eq!(said.exit, Some(1), "{}", said.err);
        let finding = format!("] {CHART}/{file}:1: {what}");
        assert!(said.out.contains(&finding), "{}", said.out);
    }
}

/// `--write` is refused to each check of the charts but `rendered`, which alone writes, and nothing is written.
///
/// Scenario: `charts lint --write`, `charts values --write` and `charts manifests --write` run where the rendered copy of the other file of values is gone.
///
/// Expected behavior:
/// - each exits 2, prints nothing on its output, and says that its check takes no `--write`;
/// - the rendered copy is still gone.
#[test]
fn write_is_refused_to_each_check_that_writes_nothing() {
    let tree = charted("charts-write", |_| {});
    tree.run(&format!("rm {CHART}/ci/rendered/other.yaml"));

    let said = ["lint", "values", "manifests"]
        .map(|check| (check, tree.xtask(&format!("charts {check} --write"))));

    for (check, said) in said {
        assert_eq!(
            (said.exit, said.out.as_str()),
            (Some(2), ""),
            "{}",
            said.err
        );
        let refused = format!("`charts {check}` takes no `--write`");
        assert!(said.err.contains(&refused), "{}", said.err);
    }
    assert_eq!(
        tree.run(&format!("ls {CHART}/ci/rendered")).out,
        "values.yaml\n"
    );
}
