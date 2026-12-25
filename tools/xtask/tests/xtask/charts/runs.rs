// SPDX-License-Identifier: Apache-2.0
//! How the member's checks run: with none of the settings of a person's own cluster, and with `--write` taken by the one check that writes.

use super::{CHART, charted, found_with};

/// What a person's own settings of a cluster say: a context whose namespace is not `default`.
const KUBECONFIG: &str = "apiVersion: v1\nkind: Config\ncurrent-context: elsewhere\ncontexts:\n  - name: elsewhere\n    context:\n      cluster: elsewhere\n      namespace: elsewhere\nclusters:\n  - name: elsewhere\n    cluster:\n      server: https://127.0.0.1:1\nusers: []\n";

/// The settings of a cluster that `KUBECONFIG` names change no verdict, since helm runs with a file of its own run's in their place.
///
/// Scenario: the template names its `ConfigMap` with a character that Kubernetes takes in no name wherever the release's namespace is not `default`; the checks run with `KUBECONFIG` naming settings whose context's namespace is another.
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
            "{{ .Release.Name }}{{ if ne .Release.Namespace \"default\" }}_{{ end }}",
        );
        tree.write(&format!("{CHART}/templates/configmap.yaml"), &named);
        tree.write("kubeconfig", KUBECONFIG);
    });
    let settings = format!("{}/{name}/kubeconfig", env!("CARGO_TARGET_TMPDIR"));

    let found = found_with(&tree, &[("KUBECONFIG", &settings)]);

    assert_eq!(found, Vec::<String>::new());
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
