// SPDX-License-Identifier: Apache-2.0
//! Each network policy of a rendered copy, held to the workload whose pods it selects; and the paths of health that the host serves, held to the probes of the chart's rendered copies.

use serde_json::Value;

use super::{check, manifests};

/// A rendered copy that holds the rule: a front that names two ports and is given its database by `--database`; an engine and a job that name none, the job given its database by `--database=`; and a policy for each, the front's let in from two peers, each at one of its ports, and each let out at the database's port and at the resolver's.
const COPY: &str = r#"---
kind: Deployment # the front
metadata: {name: front}
spec:
  template:
    metadata:
      labels: {app: cell, part: front}
    spec:
      containers:
        - name: front
          args: [serve, --database, "postgres://front@db.invalid:6432/cell"]
          ports: [{name: http, containerPort: 7171}, {name: metrics, containerPort: 7172}]
---
kind: Deployment # the engine
metadata: {name: engine}
spec:
  template:
    metadata:
      labels: {app: cell, part: engine}
    spec:
      containers:
        - name: engine
          args: [serve, --database, "postgres://engine@db.invalid:6432/cell"]
---
kind: Job # the job
metadata: {name: migrate}
spec:
  template:
    metadata:
      labels: {app: cell, part: migrate}
    spec:
      containers:
        - name: migrate
          args: [migrate, "--database=postgres://migrate@db.invalid:6432/cell"]
---
kind: NetworkPolicy # the front's
metadata: {name: front}
spec:
  podSelector: {matchLabels: {part: front, app: cell}}
  policyTypes: [Ingress, Egress] # the front's types
  ingress:
    - from: [{namespaceSelector: {matchLabels: {name: ingress}}, podSelector: {matchLabels: {app: way-in}}}]
      ports: [{port: http, protocol: TCP}]
    - from: [{namespaceSelector: {matchLabels: {name: monitoring}}, podSelector: {matchLabels: {app: scraper}}}]
      ports: [{port: metrics}]
  egress:
    - to: [{ipBlock: {cidr: 192.0.2.0/24}}]
      ports: [{port: 6432, protocol: TCP}] # the front's database
    - to: [{namespaceSelector: {matchLabels: {name: kube-system}}, podSelector: {matchLabels: {app: dns}}}]
      ports: [{port: 53, protocol: UDP}, {port: 53, protocol: TCP}] # the front's names
---
kind: NetworkPolicy # the engine's
metadata: {name: engine}
spec:
  podSelector: {matchLabels: {app: cell, part: engine}}
  policyTypes: [Ingress, Egress] # the engine's types
  egress:
    - to: [{ipBlock: {cidr: 192.0.2.0/24}}]
      ports: [{port: 6432, protocol: TCP}]
    - to: [{namespaceSelector: {matchLabels: {name: kube-system}}, podSelector: {matchLabels: {app: dns}}}]
      ports: [{port: 53, protocol: UDP}, {port: 53, protocol: TCP}]
    - to: [{ipBlock: {cidr: 0.0.0.0/0, except: [10.0.0.0/8]}}]
      ports: [{port: 443, protocol: TCP}]
---
kind: NetworkPolicy # the job's
metadata: {name: migrate}
spec:
  podSelector: {matchLabels: {app: cell, part: migrate}}
  policyTypes: [Ingress, Egress] # the job's types
  egress:
    - to: [{ipBlock: {cidr: 192.0.2.0/24}}]
      ports: [{port: 6432, protocol: TCP}]
    - to: [{namespaceSelector: {matchLabels: {name: kube-system}}, podSelector: {matchLabels: {app: dns}}}]
      ports: [{port: 53, protocol: UDP}, {port: 53, protocol: TCP}]
"#;

/// A rule of `ingress` from the way in's pods, at the port `http`.
const WAY_IN: &str = "  ingress:\n    - from: [{namespaceSelector: {matchLabels: {name: ingress}}, podSelector: {matchLabels: {app: way-in}}}]\n      ports: [{port: http}]\n";

/// Returns `COPY` with `from`, which it holds, replaced by `to`; or none where it does not hold `from`.
fn planted(from: &str, to: &str) -> Option<String> {
    COPY.contains(from).then(|| COPY.replacen(from, to, 1))
}

/// Returns each finding of `copy`, by its line and its words.
fn found(copy: &str) -> Vec<(u32, String)> {
    let found = check("copy.yaml", copy, "Mend it.");
    found
        .into_iter()
        .map(|finding| (finding.line, finding.message))
        .collect()
}

/// Returns the line, from 1, of the first line of `COPY` that holds `text`, or 0.
fn line(text: &str) -> u32 {
    let at = COPY.lines().position(|line| line.contains(text));
    at.map_or(0, |at| u32::try_from(at + 1).unwrap_or_default())
}

/// The host's own source, which declares the paths of health that it serves.
const SERVE: &str = include_str!("../../../../../../crates/hosts/firstorder/src/serve.rs");

/// The chart's rendered copies, by name.
const RENDERED: [(&str, &str); 4] = [
    (
        "cell.yaml",
        include_str!("../../../../../../charts/firstorder/ci/rendered/cell.yaml"),
    ),
    (
        "example.yaml",
        include_str!("../../../../../../charts/firstorder/ci/rendered/example.yaml"),
    ),
    (
        "values.yaml",
        include_str!("../../../../../../charts/firstorder/ci/rendered/values.yaml"),
    ),
    (
        "yaml-words.yaml",
        include_str!("../../../../../../charts/firstorder/ci/rendered/yaml-words.yaml"),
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

/// A rendered copy that holds the rule has no finding, and one that does not read as YAML has one, at its first line; and each manifest is read with the line at which it begins.
///
/// Scenario: the copy whose policies each select their workload's labels, set both types, let in and out as the rule says; then the same copy with a mapping left open.
///
/// Expected behavior:
/// - the first has no finding, and its six manifests begin at the lines of their kinds;
/// - the second has one finding, at its first line, that says it does not read as YAML.
#[test]
fn a_copy_that_holds_the_rule_has_no_finding() {
    let broken = format!("{COPY}\nkind: {{");

    let clean = found(COPY);
    let read = manifests(COPY).unwrap();
    let unread = found(&broken);

    assert_eq!(clean, []);
    let lines: Vec<u32> = read.iter().map(|manifest| manifest.line).collect();
    let kinds: Vec<u32> = [
        "the front",
        "the engine",
        "the job",
        "the front's",
        "the engine's",
        "the job's",
    ]
    .iter()
    .map(|kind| line(&format!("# {kind}")))
    .collect();
    assert_eq!(lines, kinds);
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].0, 1);
    assert!(
        unread[0]
            .1
            .starts_with("The rendered copy does not read as YAML: "),
        "{unread:?}"
    );
}

/// A policy is its workload's where its pod selector holds exactly the labels of the workload's template, and a workload whose pods no policy selects so is refused, as is a policy that selects none so.
///
/// Scenario: three plants in the copy: the front's selector misspelt; the job's policy left out; and the front's selector of one label alone, which the other pods carry too.
///
/// Expected behavior:
/// - the misspelt selector and the selector of one label are each refused at the front, selected by no policy, and at the front's policy, which selects no workload's pods;
/// - the job left with no policy is refused at the job, and nothing else is.
#[test]
fn a_policy_that_selects_no_workload_by_its_labels_is_refused() {
    let misspelt = planted("{part: front, app: cell}", "{part: frnot, app: cell}").unwrap();
    let (kept, _) = COPY
        .split_once("---\nkind: NetworkPolicy # the job's")
        .unwrap();
    let one = planted("{part: front, app: cell}", "{app: cell}").unwrap();

    let found_misspelt = found(&misspelt);
    let found_left_out = found(kept);
    let found_one = found(&one);

    let unselected = |kind: &str, name: &str, at: &str| {
        (
            line(at),
            format!(
                "The pods of the {kind} `{name}` are selected by no network policy whose pod selector holds exactly the labels of their template, where one is."
            ),
        )
    };
    let selecting_none = (
        line("# the front's"),
        "The network policy `front` selects no Deployment's or Job's pods by exactly the labels of their template.".to_owned(),
    );
    let front = unselected("Deployment", "front", "# the front");
    assert_eq!(found_misspelt, [front.clone(), selecting_none.clone()]);
    assert_eq!(found_left_out, [unselected("Job", "migrate", "# the job")]);
    assert_eq!(found_one, [front, selecting_none]);
}

/// A policy that does not set both types is refused, by the type that it lacks.
///
/// Scenario: the front's policy sets `Ingress` alone, and the engine's `Egress` alone.
///
/// Expected behavior:
/// - each is refused at its policy, by the type that it does not set.
#[test]
fn a_policy_that_lacks_a_type_is_refused() {
    let no_egress = planted("[Ingress, Egress] # the front's types", "[Ingress]").unwrap();
    let no_ingress = planted("[Ingress, Egress] # the engine's types", "[Egress]").unwrap();

    let found_egress = found(&no_egress);
    let found_ingress = found(&no_ingress);

    let lacks = |at: &str, name: &str, kind: &str| {
        (
            line(at),
            format!("The network policy `{name}` does not set `{kind}` among its `policyTypes`."),
        )
    };
    assert_eq!(found_egress, [lacks("# the front's", "front", "Egress")]);
    assert_eq!(
        found_ingress,
        [lacks("# the engine's", "engine", "Ingress")]
    );
}

/// A rule of `ingress` lets in at one port that a container of its workload names, a port that no other rule names, from peers that each name labels of a namespace and of its pods.
///
/// Scenario: four plants in the front's policy: its second rule names no port; it names a port `admin` that no container names; its peer selects every pod; and it names the port `http`, which the first rule names.
///
/// Expected behavior:
/// - each is refused at the front's policy, by its rule 2: at every port; at the port `admin`; from its peer 1, which names no label of its pods; and at the port `http`, which its rule 1 names too.
#[test]
fn a_rule_of_ingress_that_lets_in_more_than_its_port_from_its_peers_is_refused() {
    let no_ports = planted("\n      ports: [{port: metrics}]", "").unwrap();
    let undeclared = planted("{port: metrics}", "{port: admin}").unwrap();
    let every_pod = planted(
        "podSelector: {matchLabels: {app: scraper}}",
        "podSelector: {}",
    )
    .unwrap();
    let twice = planted("{port: metrics}", "{port: http}").unwrap();

    let findings: Vec<Vec<(u32, String)>> = [no_ports, undeclared, every_pod, twice]
        .iter()
        .map(|copy| found(copy))
        .collect();

    let at = line("# the front's");
    let by = "The network policy `front` lets in, by its rule 2 of `ingress`,";
    let said = |what: &str| vec![(at, format!("{by} {what}."))];
    assert_eq!(
        findings,
        [
            said("at every port, since the rule names none"),
            said("at the port `admin`, which no container of the Deployment `front` names"),
            said("from the rule's peer 1, which names no label of its pods"),
            said("at the port `http`, which its rule 1 names too"),
        ]
    );
}

/// Nothing is let in to a workload whose containers name no port.
///
/// Scenario: the engine's policy, and then the job's, is given a rule of `ingress` from the way in's pods at the port `http`.
///
/// Expected behavior:
/// - each is refused at its policy, once, as letting in to the pods of its workload, whose containers name no port.
#[test]
fn a_rule_that_reaches_a_workload_that_names_no_port_is_refused() {
    let engine = planted(
        "# the engine's types\n",
        &format!("# the engine's types\n{WAY_IN}"),
    )
    .unwrap();
    let job = planted(
        "# the job's types\n",
        &format!("# the job's types\n{WAY_IN}"),
    )
    .unwrap();

    let found_engine = found(&engine);
    let found_job = found(&job);

    let reached = |at: &str, name: &str, kind: &str, workload: &str| {
        (
            line(at),
            format!(
                "The network policy `{name}` lets in to the pods of the {kind} `{workload}` by its `ingress`, where their containers name no port, so that nothing is to reach them."
            ),
        )
    };
    assert_eq!(
        found_engine,
        [reached("# the engine's", "engine", "Deployment", "engine")]
    );
    assert_eq!(
        found_job,
        [reached("# the job's", "migrate", "Job", "migrate")]
    );
}

/// A workload's pods are let out only at the ports that each rule names: at the resolver's port over both protocols, and at the port of the address that it is given by `--database`.
///
/// Scenario: three plants in the front's policy: its rule to the database names no port; that rule names 3354, where the address says 6432; and the rule to the resolver names TCP alone.
///
/// Expected behavior:
/// - the rule with no port is refused, by its rule 1, at every port, and so is the database's port, which no rule then names;
/// - the wrong port is refused as the database's port that no rule names;
/// - the resolver is refused at port 53 over UDP.
#[test]
fn a_workload_let_out_but_at_its_database_and_its_resolver_is_refused() {
    let no_ports = planted(
        "\n      ports: [{port: 6432, protocol: TCP}] # the front's database",
        "",
    )
    .unwrap();
    let wrong_port = planted(
        "{port: 6432, protocol: TCP}] # the front's database",
        "{port: 3354, protocol: TCP}]",
    )
    .unwrap();
    let tcp_alone = planted(
        "[{port: 53, protocol: UDP}, {port: 53, protocol: TCP}] # the front's names",
        "[{port: 53, protocol: TCP}]",
    )
    .unwrap();

    let found_no_ports = found(&no_ports);
    let found_wrong = found(&wrong_port);
    let found_tcp = found(&tcp_alone);

    let at = line("# the front's");
    let said = |what: &str| (at, format!("The network policy `front` {what}."));
    let database = said(
        "lets no pod of the Deployment `front` out at port 6432, that of the address that it is given by `--database`",
    );
    assert_eq!(
        found_no_ports,
        [
            said("lets out, by its rule 1 of `egress`, at every port, since the rule names none"),
            database.clone(),
        ]
    );
    assert_eq!(found_wrong, [database]);
    assert_eq!(
        found_tcp,
        [said(
            "lets no pod of the Deployment `front` out at port 53 over UDP, at which the cluster's resolver of names answers"
        )]
    );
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

    let asked: Vec<(&str, Option<Vec<(String, Value, Value)>>)> = RENDERED
        .iter()
        .map(|(name, copy)| (*name, probes(copy)))
        .collect();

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
