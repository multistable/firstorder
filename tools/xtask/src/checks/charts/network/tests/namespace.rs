// SPDX-License-Identifier: Apache-2.0
//! The policy of a namespace that the chart makes and renders no workload in, whose pods something else makes: that there is one, that it selects every pod there, and what it lets in and out.

use super::found;
use crate::checks::charts::NAMESPACE;

/// A rendered copy that holds the rule: a runner with its policy, in the release's namespace; and a namespace that the chart makes, with the one policy of every pod there, let out at the resolver's port and at 443.
const COPY: &str = r"---
kind: Deployment # the runner
metadata: {name: runner}
spec: {template: {metadata: {labels: {part: runner}}, spec: {containers: [{name: runner}]}}}
---
kind: NetworkPolicy # the runner's
metadata: {name: runner}
spec:
  podSelector: {matchLabels: {part: runner}}
  policyTypes: [Ingress, Egress]
  egress:
    - to: [{namespaceSelector: {matchLabels: {name: kube-system}}, podSelector: {matchLabels: {app: dns}}}]
      ports: [{port: 53, protocol: UDP}, {port: 53, protocol: TCP}]
---
kind: Namespace # the sessions
metadata: {name: sessions}
---
kind: NetworkPolicy # the sessions'
metadata: {name: every, namespace: sessions}
spec:
  podSelector: {} # every pod
  policyTypes: [Ingress, Egress] # every pod's types
  egress:
    - to: [{namespaceSelector: {matchLabels: {name: kube-system}}, podSelector: {matchLabels: {app: dns}}}]
      ports: [{port: 53, protocol: UDP}, {port: 53, protocol: TCP}] # every pod's names
    - to: [{ipBlock: {cidr: 0.0.0.0/0, except: [10.0.0.0/8]}}] # outside
      ports: [{port: 443, protocol: TCP}] # outside's port
";

/// Returns `COPY` with `from`, which it holds, replaced by `to`.
fn planted(from: &str, to: &str) -> String {
    assert!(COPY.contains(from), "{from}");
    COPY.replacen(from, to, 1)
}

/// Returns the finding, at the line of `copy` that holds `at`, that says `what`.
fn at(copy: &str, at: &str, what: &str) -> (u32, String) {
    let line = copy.lines().position(|line| line.contains(at)).unwrap();
    (u32::try_from(line + 1).unwrap(), what.to_owned())
}

/// Returns the finding, at the line of `copy` that holds `mark`, that the policy `name` is of no workload's pods.
fn nobodys(copy: &str, mark: &str, name: &str) -> (u32, String) {
    let said = format!(
        "The network policy `{name}` holds in its pod selector the labels of no pod template of a Deployment or a Job in its namespace, exactly."
    );
    at(copy, mark, &said)
}

/// Returns the finding, at the namespace that `copy` makes, `name`, that no policy there is of every pod.
fn bare(copy: &str, name: &str) -> (u32, String) {
    let said = format!(
        "No network policy in the namespace `{name}`, in which the chart renders no Deployment and no Job, selects every pod, by a pod selector that holds nothing."
    );
    at(copy, "kind: Namespace", &said)
}

/// Returns the finding, at the line of `copy` that holds `mark`, that the two policies `both` select the pods of `pods`.
fn twice(copy: &str, mark: &str, pods: &str, both: &str) -> (u32, String) {
    let said = format!(
        "The pods of the {pods} are selected by 2 network policies, {both}, where one selects them."
    );
    at(copy, mark, &said)
}

/// A namespace that the chart makes and renders no workload in has one network policy, which selects every pod there; and a policy that selects every pod is let stand in no other.
///
/// Scenario: a copy that holds the rule, and nine plants in it: the namespace's policy is left out; it selects its pods by a label, and then by an expression alone; its pod selector is given as nothing; it leaves its namespace to the release, whose runner it then selects beside the runner's own; the copy makes no namespace, and then one of another name; the namespace gets a second policy, by a label; and the runner and its policy are moved into the namespace.
///
/// Expected behavior:
/// - the copy has no finding;
/// - each namespace that is left with no policy of every pod is refused for that, and the policy that is then nobody's too;
/// - two policies in the namespace are refused at the namespace, and the second as nobody's;
/// - a namespace in which the chart renders a workload is no longer held so: its policy of every pod is nobody's, and the runner, which it selects too, has two.
#[test]
fn a_namespace_whose_pods_the_chart_does_not_render_has_one_policy_of_every_pod() {
    let policy = "---\nkind: NetworkPolicy # the sessions'";
    let (left_out, _) = COPY.split_once(policy).unwrap();
    let labelled = planted("{} # every pod", "{matchLabels: {part: session}}");
    let expressed = planted(
        "{} # every pod",
        "{matchExpressions: [{key: part, operator: DoesNotExist}]}",
    );
    let nothing = planted("{} # every pod", "null");
    let released = planted("{name: every, namespace: sessions}", "{name: every}");
    let unmade = planted("kind: Namespace # the sessions", "kind: ConfigMap");
    let renamed = planted("metadata: {name: sessions}", "metadata: {name: others}");
    let second = format!(
        "{COPY}---\nkind: NetworkPolicy # the second\nmetadata: {{name: second, namespace: sessions}}\nspec:\n  podSelector: {{matchLabels: {{part: session}}}}\n  policyTypes: [Ingress, Egress]\n"
    );
    let filled = COPY.replace(
        "{name: runner}\nspec",
        "{name: runner, namespace: sessions}\nspec",
    );
    let copies = [
        COPY, left_out, &labelled, &expressed, &nothing, &released, &unmade, &renamed, &second,
        &filled,
    ];

    let found = copies.map(found);

    let every = |copy: &str| nobodys(copy, "# the sessions'", "every");
    let runners = |copy: &str| {
        let both = "`runner`, `every`";
        twice(copy, "# the runner", "Deployment `runner`", both)
    };
    assert_eq!(
        found,
        [
            Vec::new(),
            vec![bare(left_out, "sessions")],
            vec![bare(&labelled, "sessions"), every(&labelled)],
            vec![bare(&expressed, "sessions"), every(&expressed)],
            vec![bare(&nothing, "sessions"), every(&nothing)],
            vec![
                runners(&released),
                bare(&released, "sessions"),
                every(&released)
            ],
            vec![every(&unmade)],
            vec![bare(&renamed, "others"), every(&renamed)],
            vec![
                twice(
                    &second,
                    "kind: Namespace",
                    "namespace `sessions`",
                    "`every`, `second`"
                ),
                nobodys(&second, "# the second", "second"),
            ],
            vec![runners(&filled), every(&filled)],
        ]
    );
}

/// A policy of every pod is let stand over no Job of the chart's, and over no workload in the release's own namespace, which the chart may make by the template's word for it while its workload names none.
///
/// Scenario: four plants in the copy: the runner, as a Job, and its policy are moved into the namespace that the chart makes; and the chart makes the namespace that every render gives its release, with a policy there of every pod, let out at 443, while the runner and its own policy, let out at the resolver's port alone, give no namespace, then a null one, and then an empty text.
///
/// Expected behavior:
/// - each is refused at the runner, whose pods two policies select, and at the policy of every pod, which is nobody's; and the namespace that the chart makes is refused for nothing.
#[test]
fn a_policy_of_every_pod_is_refused_over_a_job_and_in_the_releases_own_namespace() {
    let runner = "{name: runner}\nspec";
    let given = |copy: &str, namespace: &str| {
        let named = format!("{{name: runner, namespace: {namespace}}}\nspec");
        copy.replace(runner, &named)
    };
    let job = given(COPY, "sessions").replacen("kind: Deployment", "kind: Job", 1);
    let own = COPY
        .replacen("{name: sessions}", &format!("{{name: {NAMESPACE}}}"), 1)
        .replacen(
            "namespace: sessions}",
            &format!("namespace: {NAMESPACE}}}"),
            1,
        );
    let copies = [
        ("Job `runner`", job),
        ("Deployment `runner`", own.clone()),
        ("Deployment `runner`", given(&own, "null")),
        ("Deployment `runner`", given(&own, "\"\"")),
    ];

    for (workload, copy) in copies {
        let found = found(&copy);

        let both = "`runner`, `every`";
        let expected = [
            twice(&copy, "# the runner", workload, both),
            nobodys(&copy, "# the sessions'", "every"),
        ];
        assert_eq!(found, expected, "{copy}");
    }
}

/// A namespace that the chart makes by the text `default` is not the release's, so a policy of every pod that names no namespace is not in it.
///
/// Scenario: a copy that holds that namespace and a policy of every pod alone: the policy names no namespace, and then writes `default`.
///
/// Expected behavior:
/// - the first is refused at the namespace, whose pods no policy selects, and at the policy, which is nobody's;
/// - the second has no finding.
#[test]
fn a_policy_of_every_pod_that_names_no_namespace_is_not_in_a_made_default() {
    let (_, sessions) = COPY.split_once("---\nkind: Namespace").unwrap();
    let made = format!("---\nkind: Namespace{sessions}").replacen(
        "{name: sessions}",
        "{name: default}",
        1,
    );
    let unnamed = made.replacen(", namespace: sessions}", "}", 1);
    let written = made.replacen("namespace: sessions}", "namespace: default}", 1);

    let of_unnamed = found(&unnamed);
    let of_written = found(&written);

    assert_eq!(
        of_unnamed,
        [
            bare(&unnamed, "default"),
            nobodys(&unnamed, "# the sessions'", "every"),
        ]
    );
    assert_eq!(of_written, []);
}

/// The policy of a namespace whose pods the chart does not render names each port that it lets out at alone, and in each destination a range or pods; that of a workload is not held to either.
///
/// Scenario: in the way outside of that policy, nine plants: its port opens a range of them, by `endPort`; a second port beside it does; its port gives an `endPort` of null; its destination is an empty mapping, then null, and then names a selector of pods as null; an empty one stands beside the range of addresses; and its destination is pods by their own labels, and then by their namespace's. Then the runner's policy is let out at such a range of ports, to an empty destination.
///
/// Expected behavior:
/// - each `endPort`, the null one too, and each destination that names nothing, are refused at that policy, each for its own fault alone;
/// - pods named by either selector alone are a destination, and have no finding;
/// - the runner's policy has no finding.
#[test]
fn the_policy_of_a_namespace_names_each_port_and_each_destination() {
    let port = "[{port: 443, protocol: TCP}] # outside's port";
    let to = "[{ipBlock: {cidr: 0.0.0.0/0, except: [10.0.0.0/8]}}] # outside";
    let range = Some("at a range of ports, by `endPort`, where it names each port alone");
    let nothing = Some("to a destination that names nothing");
    let plants = [
        (port, "[{port: 1, endPort: 65535, protocol: TCP}]", range),
        (
            port,
            "[{port: 443, protocol: TCP}, {port: 1, endPort: 65535, protocol: TCP}]",
            range,
        ),
        (port, "[{port: 443, endPort: null, protocol: TCP}]", range),
        (to, "[{}]", nothing),
        (to, "[null]", nothing),
        (to, "[{podSelector: null}]", nothing),
        (to, "[{ipBlock: {cidr: 192.0.2.0/24}}, {}]", nothing),
        (to, "[{podSelector: {matchLabels: {app: way-out}}}]", None),
        (
            to,
            "[{namespaceSelector: {matchLabels: {name: way-out}}}]",
            None,
        ),
    ];
    let runners = "policyTypes: [Ingress, Egress]\n  egress:\n";
    let loose = "    - to: [{}]\n      ports: [{port: 1, endPort: 65535}]\n";
    let workloads = planted(runners, &format!("{runners}{loose}"));

    let of_a_workload = found(&workloads);

    assert_eq!(of_a_workload, []);
    for (from, given, what) in plants {
        let copy = planted(from, given);

        let found = found(&copy);

        let said = |what| {
            let by = "The network policy `every` lets out, by rule 2 of its `egress`,";
            at(&copy, "# the sessions'", &format!("{by} {what}."))
        };
        let expected: Vec<(u32, String)> = what.map(said).into_iter().collect();
        assert_eq!(found, expected, "{given}");
    }
}

/// The policy of a namespace whose pods the chart does not render is held to its types and to its ways in and out, as any other is, and lets nothing in, since no manifest says what those pods listen on.
///
/// Scenario: seven plants in that policy: it sets `Ingress` alone, and then `Egress` alone; it lets a peer in at a port; its way outside names no destination, and then no port; and the resolver's port is left out over UDP, and then over TCP.
///
/// Expected behavior:
/// - each is refused at that policy, for its own fault alone.
#[test]
fn the_policy_of_a_namespace_is_held_to_its_ways_in_and_out() {
    let types = "[Ingress, Egress] # every pod's types";
    let names = "[{port: 53, protocol: UDP}, {port: 53, protocol: TCP}] # every pod's names";
    let peer = "{namespaceSelector: {matchLabels: {name: way-in}}, podSelector: {matchLabels: {app: way-in}}}";
    let let_in = format!("{types}\n  ingress: [{{from: [{peer}], ports: [{{port: http}}]}}]");
    let unlet = |over: &str| {
        format!(
            "does not let the pods of the namespace `sessions` out at port 53 over {over}, at which the cluster's resolver of names answers"
        )
    };
    let plants = [
        (types, "[Ingress]", "does not set `Egress` among its `policyTypes`".to_owned()),
        (types, "[Egress]", "does not set `Ingress` among its `policyTypes`".to_owned()),
        (
            types,
            let_in.as_str(),
            "lets something in to the pods of the namespace `sessions`, whose ports no manifest says".to_owned(),
        ),
        (
            "[{ipBlock: {cidr: 0.0.0.0/0, except: [10.0.0.0/8]}}] # outside",
            "[]",
            "lets out, by rule 2 of its `egress`, to everywhere, since it names no destination".to_owned(),
        ),
        (
            "[{port: 443, protocol: TCP}] # outside's port",
            "[]",
            "lets out, by rule 2 of its `egress`, at every port, since it does not name each".to_owned(),
        ),
        (names, "[{port: 53, protocol: TCP}]", unlet("UDP")),
        (names, "[{port: 53, protocol: UDP}]", unlet("TCP")),
    ];

    for (from, to, what) in plants {
        let copy = planted(from, to);

        let found = found(&copy);

        let said = format!("The network policy `every` {what}.");
        assert_eq!(found, [at(&copy, "# the sessions'", &said)], "{to}");
    }
}
