// SPDX-License-Identifier: Apache-2.0
//! The paths of health that the host serves, held to the probes of the chart's rendered copies, which are read as the rule of the network policies reads them.

use serde_json::Value;

use super::super::manifests;

/// The host's own source, which declares the paths of health that it serves.
const SERVE: &str = include_str!("../../../../../../../crates/hosts/firstorder/src/serve.rs");

/// The chart's rendered copies, by name.
pub(super) const RENDERED: [(&str, &str); 4] = [
    (
        "cell.yaml",
        include_str!("../../../../../../../charts/firstorder/ci/rendered/cell.yaml"),
    ),
    (
        "example.yaml",
        include_str!("../../../../../../../charts/firstorder/ci/rendered/example.yaml"),
    ),
    (
        "values.yaml",
        include_str!("../../../../../../../charts/firstorder/ci/rendered/values.yaml"),
    ),
    (
        "yaml-words.yaml",
        include_str!("../../../../../../../charts/firstorder/ci/rendered/yaml-words.yaml"),
    ),
];

/// Returns the path that the constant `name` of the host's `serve.rs` holds, where it declares one as `const <name>: &str = "<path>";`.
fn declared(name: &str) -> Option<&'static str> {
    let (_, after) = SERVE.split_once(&format!("const {name}: &str = \""))?;
    after.split_once('"').map(|(path, _)| path)
}

/// Returns, for each probe of each container of each workload of `copy` that asks a path, which probe it is and the path and the port that it asks; or none where `copy` does not read as YAML.
fn probes(copy: &str) -> Option<Vec<(String, Value, Value)>> {
    let mut asked = Vec::new();
    for manifest in manifests(copy).ok()? {
        let containers = manifest.value.pointer("/spec/template/spec/containers");
        for container in containers.and_then(Value::as_array).into_iter().flatten() {
            for probe in ["startupProbe", "livenessProbe", "readinessProbe"] {
                if let Some(http) = container.pointer(&format!("/{probe}/httpGet")) {
                    let at = |key: &str| http.get(key).cloned().unwrap_or_default();
                    asked.push((probe.to_owned(), at("path"), at("port")));
                }
            }
        }
    }
    Some(asked)
}

/// The host declares its two paths of health once, and every probe of the chart's rendered copies asks them at the port `http`: whether it has started and whether it lives at the first, whether it is ready at the second.
///
/// Scenario: the constants `HEALTH` and `READY` of the host's `serve.rs`, and the probes of each rendered copy of the chart.
///
/// Expected behavior:
/// - the host declares both, and the test says which it does not where one is not found;
/// - each rendered copy holds a probe of each of the three kinds;
/// - each probe of a start or of a life asks `HEALTH`, and each of readiness `READY`, each at the port `http`.
#[test]
fn every_probe_asks_the_paths_that_the_host_serves() {
    let health = declared("HEALTH");
    let ready = declared("READY");

    let asked = RENDERED.map(|(name, copy)| (name, probes(copy)));

    let health = health.expect("`serve.rs` declares no `const HEALTH: &str = \"<path>\";`");
    let ready = ready.expect("`serve.rs` declares no `const READY: &str = \"<path>\";`");
    for (name, probes) in asked {
        let probes = probes.unwrap_or_else(|| panic!("`{name}` does not read as YAML"));
        for kind in ["startupProbe", "livenessProbe", "readinessProbe"] {
            assert!(
                probes.iter().any(|(probe, _, _)| probe == kind),
                "`{name}` holds no `{kind}`"
            );
        }
        for (probe, path, port) in probes {
            let served = if probe == "readinessProbe" {
                ready
            } else {
                health
            };
            assert_eq!(path, Value::from(served), "`{name}`: `{probe}`");
            assert_eq!(port, Value::from("http"), "`{name}`: `{probe}`");
        }
    }
}
