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
/// Scenario: the copy whose policies each select their workload's labels, set both types, and let in and out as the rule says; then the same copy with a mapping left open.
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
    let kinds: Vec<u32> = COPY
        .lines()
        .zip(1..)
        .filter(|(line, _)| line.starts_with("kind: "))
        .map(|(_, at)| at)
        .collect();
    assert_eq!(lines, kinds);
    assert_eq!(unread.len(), 1, "{unread:?}");
    let (at, said) = &unread[0];
    assert_eq!(*at, 1);
    assert!(
        said.starts_with("The rendered copy does not read as YAML: "),
        "{said}"
    );
}

/// A workload's pods are selected by one policy, its own, whose pod selector holds exactly the labels of its pod template; and each policy is a workload's.
///
/// Scenario: five plants in the copy: the front's selector is misspelt; the job's policy is left out; the front's selector holds one label alone, which every pod carries; the engine's template carries the front's labels and one more; and the front's template gives no label.
///
/// Expected behavior:
/// - the misspelt selector is refused at the front, which has no policy of its own, and at the policy, which is no workload's;
/// - the job left with no policy is refused at the job alone;
/// - the selector of one label is refused as the misspelt one is, and at the engine and the job, whose pods it selects beside their own policies;
/// - the engine whose template carries more is refused with its policy, whose labels are no longer its own;
/// - the front with no label is refused for that, with its policy.
#[test]
fn a_policy_that_selects_no_workload_by_its_labels_is_refused() {
    let misspelt = planted("{part: front, app: cell}", "{part: frnot, app: cell}").unwrap();
    let (left_out, _) = COPY
        .split_once("---\nkind: NetworkPolicy # the job's")
        .unwrap();
    let one = planted("{part: front, app: cell}", "{app: cell}").unwrap();
    let more = planted(
        "labels: {app: cell, part: engine}",
        "labels: {app: cell, part: front, more: engine}",
    )
    .unwrap();
    let none = planted("labels: {app: cell, part: front}", "labels: {}").unwrap();

    let found = [misspelt.as_str(), left_out, &one, &more, &none].map(found);

    let alone = |at: &str, workload: &str| {
        (
            line(at),
            format!(
                "No network policy holds in its pod selector exactly the labels of the pod template of the {workload}."
            ),
        )
    };
    let twice = |at: &str, workload: &str, own: &str| {
        (
            line(at),
            format!(
                "The pods of the {workload} are selected by 2 network policies, `front`, `{own}`, where one selects them."
            ),
        )
    };
    let nobodys = |at: &str, policy: &str| {
        (
            line(at),
            format!(
                "The network policy `{policy}` holds in its pod selector the labels of no Deployment's or Job's pod template, exactly."
            ),
        )
    };
    let front = alone("# the front", "Deployment `front`");
    let fronts = nobodys("# the front's", "front");
    let unlabelled = "The pod template of the Deployment `front` gives no label, so no network policy is its own.";
    assert_eq!(
        found,
        [
            vec![front.clone(), fronts.clone()],
            vec![alone("# the job", "Job `migrate`")],
            vec![
                front,
                twice("# the engine", "Deployment `engine`", "engine"),
                twice("# the job", "Job `migrate`", "migrate"),
                fronts.clone(),
            ],
            vec![
                alone("# the engine", "Deployment `engine`"),
                nobodys("# the engine's", "engine"),
            ],
            vec![(line("# the front"), unlabelled.to_owned()), fronts],
        ]
    );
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

    let found = [no_egress, no_ingress].map(|copy| found(&copy));

    let lacks = |at: &str, policy: &str, kind: &str| {
        let said =
            format!("The network policy `{policy}` does not set `{kind}` among its `policyTypes`.");
        vec![(line(at), said)]
    };
    assert_eq!(
        found,
        [
            lacks("# the front's", "front", "Egress"),
            lacks("# the engine's", "engine", "Ingress"),
        ]
    );
}

/// A rule of `ingress` lets in at one port, by a name that a container of its workload gives and that no other rule names, from peers that each name labels of a namespace and of its pods.
///
/// Scenario: eight plants in the second rule of the front's policy: it names no port; its one entry names none; it names two; it names a port that no container names; it gives a port by its number; it names the port of the first rule; its peer selects every pod; and it names no peer.
///
/// Expected behavior:
/// - each is refused at the front's policy, by that rule, and nothing else is.
#[test]
fn a_rule_that_lets_in_more_than_a_port_from_its_peers_is_refused() {
    let ports = "[{port: metrics}]";
    let peer = "podSelector: {matchLabels: {app: scraper}}";
    let from = "from: [{namespaceSelector: {matchLabels: {name: monitoring}}, podSelector: {matchLabels: {app: scraper}}}]";
    let none = "at every port, since it names none";
    let plants = [
        (ports, "[]", none),
        (ports, "[{protocol: TCP}]", none),
        (
            ports,
            "[{port: metrics}, {port: http}]",
            "at 2 ports, where a rule names one",
        ),
        (
            ports,
            "[{port: admin}]",
            "at the port \"admin\" over TCP, which no container of the Deployment `front` names",
        ),
        (
            ports,
            "[{port: 7172}]",
            "at the port 7172 over TCP, which no container of the Deployment `front` names",
        ),
        (
            ports,
            "[{port: http}]",
            "at the port `http`, which its rule 1 names too",
        ),
        (
            peer,
            "podSelector: {}",
            "from its peer 1, which names no label of its pods",
        ),
        (from, "from: []", "from everywhere, since it names no peer"),
    ];

    let found = plants.map(|(from, to, _)| found(&planted(from, to).unwrap()));

    let by = "The network policy `front` lets in, by rule 2 of its `ingress`,";
    let twice = "at the port `http`, which its rule 1 names too";
    let expected = plants.map(|(_, to, what)| {
        let mut said = vec![(line("# the front's"), format!("{by} {what}."))];
        // The second of two ports is the first rule's.
        if to.contains("metrics}, {") {
            said.push((line("# the front's"), format!("{by} {twice}.")));
        }
        said
    });
    assert_eq!(found, expected);
}

/// Nothing is let in to a workload whose containers name no port.
///
/// Scenario: the engine's policy, and then the job's, is given a rule of `ingress` from the way in's pods at the port `http`.
///
/// Expected behavior:
/// - each is refused at its policy, once.
#[test]
fn a_rule_that_reaches_a_workload_that_names_no_port_is_refused() {
    let given = |types: &str| planted(types, &format!("{types}{WAY_IN}"));
    let engine = given("# the engine's types\n").unwrap();
    let job = given("# the job's types\n").unwrap();

    let found = [engine, job].map(|copy| found(&copy));

    let reached = |at: &str, policy: &str, workload: &str| {
        let said = format!(
            "The network policy `{policy}` lets something in to the pods of the {workload}, whose containers name no port."
        );
        vec![(line(at), said)]
    };
    assert_eq!(
        found,
        [
            reached("# the engine's", "engine", "Deployment `engine`"),
            reached("# the job's", "migrate", "Job `migrate`"),
        ]
    );
}

/// A workload's pods are let out only at ports that each rule names: the resolver's over both protocols, and that of the address that `--database` gives them, Postgres' own where it names none.
///
/// Scenario: nine plants: the front's rule to the database names no port, and then has an entry that names none; that rule names 3354, where the address says 6432; the rule to the resolver leaves out UDP, and then TCP; the front's address names no port; it names one that is no number; the job is given an address at 3354 by its container's command; and the engine is given one by a container that starts its pods.
///
/// Expected behavior:
/// - a rule or an entry with no port is refused as letting out at every port, and the database's port, which no rule then names, is refused too;
/// - the wrong port, and the port that the address leaves to Postgres, are refused as the database's that no rule names;
/// - the resolver is refused at port 53 over the protocol left out;
/// - the port that is no number is refused as one that cannot be read;
/// - the job's and the engine's other address is refused at the policy of each, by its port.
#[test]
fn a_workload_not_let_out_as_the_rule_says_is_refused() {
    let database = "[{port: 6432, protocol: TCP}] # the front's database";
    let names = "[{port: 53, protocol: UDP}, {port: 53, protocol: TCP}] # the front's names";
    let address = "front@db.invalid:6432";
    let copies = [
        planted(database, "[]"),
        planted(database, "[{protocol: TCP}]"),
        planted(database, "[{port: 3354, protocol: TCP}]"),
        planted(names, "[{port: 53, protocol: TCP}]"),
        planted(names, "[{port: 53, protocol: UDP}]"),
        planted(address, "front@db.invalid"),
        planted(address, "front@db.invalid:port"),
        planted(
            "args: [migrate, \"--database=postgres://migrate@db.invalid:6432",
            "command: [migrate, \"--database=postgres://migrate@db.invalid:3354",
        ),
        planted(
            "containers:\n        - name: engine\n          args: [serve, --database, \"postgres://engine@db.invalid:6432",
            "initContainers:\n        - name: engine\n          args: [serve, --database, \"postgres://engine@db.invalid:3354",
        ),
    ];

    let found = copies.map(|copy| found(&copy.unwrap()));

    let said = |what: String| {
        (
            line("# the front's"),
            format!("The network policy `front` {what}."),
        )
    };
    let every = said(
        "lets out, by rule 1 of its `egress`, at every port, since it does not name each"
            .to_owned(),
    );
    let pods = "does not let the pods of the Deployment `front` out at port";
    let unlet = |port: u32| {
        said(format!(
            "{pods} {port}, that of the address that `--database` gives them"
        ))
    };
    let unnamed = |over: &str| {
        said(format!(
            "{pods} 53 over {over}, at which the cluster's resolver of names answers"
        ))
    };
    let other = |at: &str, policy: &str, workload: &str| {
        let said = format!(
            "The network policy `{policy}` does not let the pods of the {workload} out at port 3354, that of the address that `--database` gives them."
        );
        vec![(line(at), said)]
    };
    let unread = "is of the Deployment `front`, whose `--database` is given an address whose port cannot be read";
    assert_eq!(
        found,
        [
            vec![every.clone(), unlet(6432)],
            vec![every, unlet(6432)],
            vec![unlet(6432)],
            vec![unnamed("UDP")],
            vec![unnamed("TCP")],
            vec![unlet(5432)],
            vec![said(unread.to_owned())],
            other("# the job's", "migrate", "Job `migrate`"),
            other("# the engine's", "engine", "Deployment `engine`"),
        ]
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
