// SPDX-License-Identifier: Apache-2.0
//! Each network policy of a rendered copy, held to the workload whose pods it selects, or to the namespace that the chart makes for pods of another's making, every one of which it selects; that no manifest is a `List`; and, in `egress`, to what it lets them out to; in `namespace`, the policy of a namespace that the chart makes and renders no workload in; in `health`, the paths of health that the host serves, held to the probes of the chart's rendered copies; in `keys`, the files of the front's keys in those copies, held to the rights with which the host reads one; and, in `region`, the region that those copies give each workload, held to the variable that the host reads.

use super::{check, manifests};
use crate::checks::charts::NAMESPACE;

mod egress;
mod health;
mod keys;
mod namespace;
mod region;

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

/// Returns the finding, at the line of `at`, that no policy is `workload`'s own.
fn alone(at: &str, workload: &str) -> (u32, String) {
    let said = format!(
        "No network policy in the namespace of the {workload} holds in its pod selector exactly the labels of its pod template."
    );
    (line(at), said)
}

/// Returns what a finding says of `policy`, which is no workload's own.
fn unowned(policy: &str) -> String {
    format!(
        "The network policy `{policy}` holds in its pod selector the labels of no pod template of a Deployment or a Job in its namespace, exactly."
    )
}

/// Returns the finding, at the line of `at`, that `policy` is no workload's own.
fn nobodys(at: &str, policy: &str) -> (u32, String) {
    (line(at), unowned(policy))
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
/// Scenario: seven plants in the copy: the front's selector is misspelt; it holds `matchExpressions` beside the right labels; the job's policy is left out; the front's selector holds one label alone, which every pod carries, and then no label; the engine's template carries the front's labels and one more; and the front's template gives no label.
///
/// Expected behavior:
/// - the misspelt selector, and the one that `matchExpressions` narrows, are refused at the front, which has no policy of its own, and at the policy, which is no workload's;
/// - the job left with no policy is refused at the job alone;
/// - the selector of one label and that of none are refused as the misspelt one is, and at the engine and the job, whose pods each selects beside their own policies;
/// - the engine whose template carries more is refused with its policy, whose labels are no longer its own;
/// - the front with no label is refused for that, with its policy.
#[test]
fn a_policy_that_selects_no_workload_by_its_labels_is_refused() {
    let misspelt = planted("{part: front, app: cell}", "{part: frnot, app: cell}").unwrap();
    let narrowed = planted(
        "{part: front, app: cell}",
        "{part: front, app: cell}, matchExpressions: [{key: app, operator: Exists}]",
    )
    .unwrap();
    let (left_out, _) = COPY
        .split_once("---\nkind: NetworkPolicy # the job's")
        .unwrap();
    let one = planted("{part: front, app: cell}", "{app: cell}").unwrap();
    let every = planted("{matchLabels: {part: front, app: cell}}", "{}").unwrap();
    let more = planted(
        "labels: {app: cell, part: engine}",
        "labels: {app: cell, part: front, more: engine}",
    )
    .unwrap();
    let none = planted("labels: {app: cell, part: front}", "labels: {}").unwrap();

    let copies = [
        misspelt.as_str(),
        &narrowed,
        left_out,
        &one,
        &every,
        &more,
        &none,
    ];
    let found = copies.map(found);

    let twice = |at: &str, workload: &str, own: &str| {
        (
            line(at),
            format!(
                "The pods of the {workload} are selected by 2 network policies, `front`, `{own}`, where one selects them."
            ),
        )
    };
    let front = alone("# the front", "Deployment `front`");
    let fronts = nobodys("# the front's", "front");
    let both = vec![front.clone(), fronts.clone()];
    let shared = vec![
        front,
        twice("# the engine", "Deployment `engine`", "engine"),
        twice("# the job", "Job `migrate`", "migrate"),
        fronts.clone(),
    ];
    let unlabelled = "The pod template of the Deployment `front` gives no label, so no network policy is its own.";
    assert_eq!(
        found,
        [
            both.clone(),
            both,
            vec![alone("# the job", "Job `migrate`")],
            shared.clone(),
            shared,
            vec![
                alone("# the engine", "Deployment `engine`"),
                nobodys("# the engine's", "engine"),
            ],
            vec![(line("# the front"), unlabelled.to_owned()), fronts],
        ]
    );
}

/// A policy selects pods of its own namespace alone, so it is a workload's own only where the two are in one namespace: where neither names one, or both name the same.
///
/// Scenario: four plants: the front's policy names a namespace that the front does not; that policy also holds one label alone, which every pod carries; the front names a namespace that its policy does not; and both name the same.
///
/// Expected behavior:
/// - each of the first three is refused at the front and at its policy, and nowhere else, so that the policy of another namespace is not counted among those of the engine's pods or the job's;
/// - the last has no finding.
#[test]
fn a_policy_of_another_namespace_is_no_workloads_own() {
    let workload = "# the front\nmetadata: {name: front";
    let policy = "# the front's\nmetadata: {name: front";
    let elsewhere = |text: &str| format!("{text}, namespace: elsewhere");
    let away = planted(policy, &elsewhere(policy)).unwrap();
    let wide = away.replacen("{part: front, app: cell}", "{app: cell}", 1);
    let left = planted(workload, &elsewhere(workload)).unwrap();
    let together = away.replacen(workload, &elsewhere(workload), 1);

    let found = [away, wide, left, together].map(|copy| found(&copy));

    let apart = vec![
        alone("# the front", "Deployment `front`"),
        nobodys("# the front's", "front"),
    ];
    assert_eq!(found, [apart.clone(), apart.clone(), apart, Vec::new()]);
}

/// A namespace that is given as nothing is the release's, which every render gives one name: Kubernetes reads a null one and an empty text as none, and helm installs what names none into its release's.
///
/// Scenario: six plants: the front, and then its policy, gives its namespace as null, as an empty text, and then by the name that every render gives the release's, where the other of the two names none.
///
/// Expected behavior:
/// - none of them has a finding.
#[test]
fn a_namespace_given_as_nothing_is_the_releases() {
    let given = |text: &str, namespace: &str| {
        planted(text, &format!("{text}, namespace: {namespace}")).unwrap()
    };
    let workload = "# the front\nmetadata: {name: front";
    let policy = "# the front's\nmetadata: {name: front";
    let copies = [
        given(workload, "null"),
        given(workload, "\"\""),
        given(workload, NAMESPACE),
        given(policy, "null"),
        given(policy, "\"\""),
        given(policy, NAMESPACE),
    ];

    let found = copies.map(|copy| found(&copy));

    assert_eq!(found, [const { Vec::new() }; 6]);
}

/// The namespace `default`, written as a text, is not the release's, since a release may be installed into any other: a policy that is in the one selects no pod of the other.
///
/// Scenario: three plants: the front's policy writes `default`, where the front names no namespace; the front writes it, where its policy names none; and both write it.
///
/// Expected behavior:
/// - each of the first two is refused at the front, which has no policy of its own, and at its policy, which is no workload's;
/// - the last has no finding.
#[test]
fn the_namespace_default_is_not_the_releases() {
    let workload = "# the front\nmetadata: {name: front";
    let policy = "# the front's\nmetadata: {name: front";
    let written = |text: &str| format!("{text}, namespace: default");
    let away = planted(policy, &written(policy)).unwrap();
    let left = planted(workload, &written(workload)).unwrap();
    let together = away.replacen(workload, &written(workload), 1);

    let found = [away, left, together].map(|copy| found(&copy));

    let apart = vec![
        alone("# the front", "Deployment `front`"),
        nobodys("# the front's", "front"),
    ];
    assert_eq!(found, [apart.clone(), apart, Vec::new()]);
}

/// A `List` is refused, whatever it holds, since the rule judges each manifest of a rendered copy, and none that stands inside another.
///
/// Scenario: a manifest of kind `List` stands at the end of the copy that holds the rule: one that holds a policy of every pod, let in from everywhere and out to everywhere, and then one that holds a Deployment that has no policy.
///
/// Expected behavior:
/// - each is refused at the `List`, by its name, and nothing else is.
#[test]
fn a_list_of_manifests_is_refused() {
    let policy = "{kind: NetworkPolicy, metadata: {name: wide}, spec: {podSelector: {}, policyTypes: [Ingress, Egress], ingress: [{}], egress: [{}]}}";
    let workload = "{kind: Deployment, metadata: {name: hidden}, spec: {template: {metadata: {labels: {part: hidden}}, spec: {containers: [{name: hidden}]}}}}";
    let copies = [policy, workload].map(|item| {
        format!("{COPY}---\nkind: List\nmetadata: {{name: listed}}\nitems: [{item}]\n")
    });

    let found = copies.map(|copy| found(&copy));

    let refused = vec![(
        u32::try_from(COPY.lines().count() + 2).unwrap(),
        "The manifest `listed` is a `List`, and this rule reads none of what it holds.".to_owned(),
    )];
    assert_eq!(found, [refused.clone(), refused]);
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
/// Scenario: ten plants in the second rule of the front's policy: it names no port; its one entry names none; it names two; it names a port that no container names; it gives a port by its number; it names a container's port over another protocol; it names the port of the first rule; its peer selects every pod, and then every namespace; and it names no peer.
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
            "[{port: metrics, protocol: UDP}]",
            "at the port \"metrics\" over UDP, which no container of the Deployment `front` names",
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
        (
            "namespaceSelector: {matchLabels: {name: monitoring}}",
            "namespaceSelector: {}",
            "from its peer 1, which names no label of a namespace",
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
