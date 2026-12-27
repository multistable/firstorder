// SPDX-License-Identifier: Apache-2.0
//! The policy of a namespace that the chart makes and renders no workload in, whose pods something else makes: that there is one, that it selects every pod there, and what it lets in and out.

use super::found;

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

/// A namespace that the chart makes and renders no workload in has one network policy, which selects every pod there; and a policy that selects every pod is let stand in no other.
///
/// Scenario: a copy that holds the rule, and eight plants in it: the namespace's policy is left out; it selects its pods by a label; its pod selector is given as nothing; it leaves its namespace to the release, whose runner it then selects beside the runner's own; the copy makes no namespace, and then one of another name; the namespace gets a second policy, by a label; and the runner and its policy are moved into the namespace.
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
        COPY, left_out, &labelled, &nothing, &released, &unmade, &renamed, &second, &filled,
    ];

    let found = copies.map(found);

    let bare = |copy: &str, name: &str| {
        let said = format!(
            "No network policy in the namespace `{name}`, in which the chart renders no Deployment and no Job, selects every pod, by a pod selector that holds nothing."
        );
        at(copy, "kind: Namespace", &said)
    };
    let nobodys = |copy: &str, mark: &str, name: &str| {
        let said = format!(
            "The network policy `{name}` holds in its pod selector the labels of no pod template of a Deployment or a Job in its namespace, exactly."
        );
        at(copy, mark, &said)
    };
    let every = |copy: &str| nobodys(copy, "# the sessions'", "every");
    let twice = |copy: &str, mark: &str, pods: &str, both: &str| {
        let said = format!(
            "The pods of the {pods} are selected by 2 network policies, {both}, where one selects them."
        );
        at(copy, mark, &said)
    };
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
