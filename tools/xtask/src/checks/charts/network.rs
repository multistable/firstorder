// SPDX-License-Identifier: Apache-2.0
//! Each network policy of a rendered copy, held to the workload whose pods it selects, or to the namespace that the chart makes for pods of another's making, every one of which it selects (CHART-007): what a chart's page says of who reaches each workload, and of what each reaches, held of the manifests that the chart renders, which a template that breaks it changes once its rendered copies are written again.
//!
//! A workload is a Deployment or a Job. Its pods carry the labels of its pod template, and its ports are those that its containers name. A policy is a workload's where it is in the workload's namespace, since it selects no pod of another, and its pod selector holds exactly those labels, and nothing else.
//!
//! A namespace that the chart makes, and in which it renders no Deployment and no Job, is held as a workload too, since something else makes the pods that run there, whose labels and ports no manifest says. The chart marks one by the manifest that makes it, a Namespace, and the policy is in the namespace of that name. Such a policy selects every pod there, by a pod selector that holds nothing, lets nothing in, and names each port that it lets out at alone, and in each destination a range or pods.
//!
//! A manifest that names no namespace is in the release's, which has one name in every rendered copy. So a chart that makes that namespace, by the template's own word for it, is read as rendering there each workload that names none. No chart writes that name as a text, so a namespace that is written so, as `default`, is never read as the release's, and what is in the one is not in the other.

use serde_json::{Map, Value};
use serde_saphyr::Spanned;

use super::NAMESPACE;
use crate::finding::{Finding, sentence};

#[cfg(test)]
mod tests;

/// The rule.
pub(super) const RULE: &str = "CHART-007";

/// The port of a database's address that names none, Postgres' own.
const POSTGRES: u64 = 5432;

/// The port at which the cluster's resolver of names answers.
const NAMES: u64 = 53;

/// One manifest of a rendered copy.
struct Manifest {
    /// The line, from 1, at which it begins.
    line: u32,
    /// What it holds.
    value: Value,
}

/// A Deployment or a Job, by what its pods carry and name; or a namespace that the chart makes and renders neither in, whose pods carry and name what no manifest says.
struct Workload<'a> {
    /// Its kind and its name, as a finding says them.
    said: String,
    /// The line at which its manifest begins.
    line: u32,
    /// The namespace of its pods.
    namespace: &'a str,
    /// Which pods are its own.
    pods: Pods<'a>,
    /// Each port that a container of its pods names, by its name and its protocol.
    ports: Vec<(&'a str, &'a str)>,
    /// The port of each address that a container is given by `--database`, or none where it cannot be read.
    databases: Vec<Option<u64>>,
}

/// Which pods of its namespace are a workload's.
enum Pods<'a> {
    /// Those that carry the labels of its pod template, where it gives one at least.
    Labelled(Option<&'a Map<String, Value>>),
    /// Every one, since something else than the chart makes them.
    Every,
}

/// A network policy.
struct Policy<'a> {
    /// Its name.
    name: &'a str,
    /// The line at which its manifest begins.
    line: u32,
    /// The namespace that it is in.
    namespace: &'a str,
    /// Its `spec`, where it gives one.
    spec: Option<&'a Value>,
}

/// Returns each manifest of the rendered copy `copy`, in its order, or what its reader says where it does not read as YAML. A document that holds nothing is none.
fn manifests(copy: &str) -> Result<Vec<Manifest>, String> {
    let read: Vec<Spanned<Value>> =
        serde_saphyr::from_multiple(copy).map_err(|error| error.to_string())?;
    let manifest = |one: Spanned<Value>| Manifest {
        line: u32::try_from(one.referenced.line())
            .unwrap_or(u32::MAX)
            .max(1),
        value: one.value,
    };
    Ok(read.into_iter().map(manifest).collect())
}

/// Returns a finding at `path` for each network policy of the rendered copy `copy` that does not hold what the rule says; for each Deployment, each Job, and each namespace that the chart makes and in which it renders neither, whose pods are not selected by one policy of its own; and for each `List`; each with `fix`.
pub(super) fn check(path: &str, copy: &str, fix: &str) -> Vec<Finding> {
    let finding = |line: u32, what: &str| Finding {
        path: path.to_owned(),
        line,
        rule: RULE.to_owned(),
        message: sentence(what),
        fix: fix.to_owned(),
    };
    let manifests = match manifests(copy) {
        Ok(manifests) => manifests,
        Err(said) => {
            let what = format!("the rendered copy does not read as YAML: {said}");
            return vec![finding(1, &what)];
        }
    };
    let mut workloads: Vec<Workload> = manifests.iter().filter_map(workload).collect();
    let made: Vec<Workload> = manifests
        .iter()
        .filter_map(namespace)
        .filter(|made| !workloads.iter().any(|one| one.namespace == made.namespace))
        .collect();
    workloads.extend(made);
    let policies: Vec<Policy> = manifests.iter().filter_map(policy).collect();
    let lists = manifests
        .iter()
        .filter(|manifest| kind(manifest) == Some("List"));
    let mut found: Vec<Finding> = lists
        .map(|list| {
            let what = format!(
                "the manifest `{}` is a `List`, and this rule reads none of what it holds",
                name(&list.value)
            );
            finding(list.line, &what)
        })
        .collect();
    for workload in &workloads {
        if let Some(what) = unselected(workload, &policies) {
            found.push(finding(workload.line, &what));
        }
    }
    for policy in &policies {
        let mut said = untyped(policy);
        let mut own = workloads.iter().filter(|one| policy.is_of(one)).peekable();
        if own.peek().is_none() {
            said.push(
                "holds in its pod selector the labels of no pod template of a Deployment or a Job in its namespace, exactly"
                    .to_owned(),
            );
        }
        for workload in own {
            said.extend(ingress(policy, workload));
            said.extend(egress(policy, workload));
        }
        for what in said {
            let what = format!("the network policy `{}` {what}", policy.name);
            found.push(finding(policy.line, &what));
        }
    }
    found
}

/// Returns the kind that `manifest` names, or none where it names none.
fn kind(manifest: &Manifest) -> Option<&str> {
    manifest.value.get("kind").and_then(Value::as_str)
}

/// Returns the workload that `manifest` is, where it is a Deployment or a Job.
fn workload(manifest: &Manifest) -> Option<Workload<'_>> {
    let value = &manifest.value;
    let kind = kind(manifest)?;
    if !matches!(kind, "Deployment" | "Job") {
        return None;
    }
    let pod = value.pointer("/spec/template/spec");
    let containers: Vec<&Value> = ["initContainers", "containers"]
        .into_iter()
        .flat_map(|key| listed(pod, key))
        .collect();
    let ports = containers
        .iter()
        .flat_map(|container| listed(Some(container), "ports"))
        .filter_map(|port| Some((port.get("name")?.as_str()?, protocol(port))))
        .collect();
    let databases = containers
        .iter()
        .flat_map(|container| given(container, "--database"))
        .map(port_of)
        .collect();
    Some(Workload {
        said: format!("{kind} `{}`", name(value)),
        line: manifest.line,
        namespace: within(value),
        pods: Pods::Labelled(labels(value.pointer("/spec/template/metadata/labels"))),
        ports,
        databases,
    })
}

/// Returns the namespace that `manifest` makes, as a workload of every pod there, where it is a Namespace.
fn namespace(manifest: &Manifest) -> Option<Workload<'_>> {
    let value = &manifest.value;
    (kind(manifest) == Some("Namespace")).then(|| Workload {
        said: format!("namespace `{}`", name(value)),
        line: manifest.line,
        namespace: name(value),
        pods: Pods::Every,
        ports: Vec::new(),
        databases: Vec::new(),
    })
}

/// Returns the network policy that `manifest` is, where it is one.
fn policy(manifest: &Manifest) -> Option<Policy<'_>> {
    let value = &manifest.value;
    (kind(manifest) == Some("NetworkPolicy")).then(|| Policy {
        name: name(value),
        line: manifest.line,
        namespace: within(value),
        spec: value.get("spec"),
    })
}

impl Policy<'_> {
    /// Whether it is in the namespace of `workload`, and its pod selector holds exactly the labels of the pods of `workload`, and nothing else; or nothing at all, where every pod there is the workload's.
    fn is_of(&self, workload: &Workload) -> bool {
        let selector = self.spec.and_then(|spec| spec.get("podSelector"));
        let keys = selector.and_then(Value::as_object).map(Map::len);
        let held = labels(selector.and_then(|selector| selector.get("matchLabels")));
        self.namespace == workload.namespace
            && match workload.pods {
                Pods::Labelled(carried) => keys == Some(1) && held.is_some() && held == carried,
                Pods::Every => keys == Some(0),
            }
    }

    /// Whether it is in the namespace of `workload`, and the labels of its pod selector are all carried by the pods of `workload`, so that it selects them, as a selector of no label does. Where every pod there is the workload's, it may select some of them, whatever its labels.
    fn selects(&self, workload: &Workload) -> bool {
        let held = self
            .spec
            .and_then(|spec| spec.pointer("/podSelector/matchLabels"));
        self.namespace == workload.namespace
            && match workload.pods {
                Pods::Labelled(carried) => labels(held).is_none_or(|held| {
                    held.iter().all(|(label, value)| {
                        carried.and_then(|carried| carried.get(label)) == Some(value)
                    })
                }),
                Pods::Every => true,
            }
    }
}

/// Returns why the pods of `workload` are not selected by one of `policies` that is its own, or none where they are.
fn unselected(workload: &Workload, policies: &[Policy]) -> Option<String> {
    let said = &workload.said;
    let own = policies.iter().any(|policy| policy.is_of(workload));
    match workload.pods {
        Pods::Labelled(None) => {
            return Some(format!(
                "the pod template of the {said} gives no label, so no network policy is its own"
            ));
        }
        Pods::Labelled(Some(_)) if !own => {
            return Some(format!(
                "no network policy in the namespace of the {said} holds in its pod selector exactly the labels of its pod template"
            ));
        }
        Pods::Every if !own => {
            return Some(format!(
                "no network policy in the {said}, in which the chart renders no Deployment and no Job, selects every pod, by a pod selector that holds nothing"
            ));
        }
        Pods::Labelled(Some(_)) | Pods::Every => {}
    }
    let selecting: Vec<&str> = policies
        .iter()
        .filter(|policy| policy.selects(workload))
        .map(|policy| policy.name)
        .collect();
    (selecting.len() > 1).then(|| {
        format!(
            "the pods of the {said} are selected by {} network policies, `{}`, where one selects them",
            selecting.len(),
            selecting.join("`, `")
        )
    })
}

/// Returns, for each of the two types of a policy, that `policy` does not set it, where it does not.
fn untyped(policy: &Policy) -> Vec<String> {
    let set = listed(policy.spec, "policyTypes");
    ["Ingress", "Egress"]
        .into_iter()
        .filter(|kind| !set.iter().any(|set| set.as_str() == Some(kind)))
        .map(|kind| format!("does not set `{kind}` among its `policyTypes`"))
        .collect()
}

/// Returns what `policy` lets in to the pods of `workload` that the rule does not allow.
fn ingress(policy: &Policy, workload: &Workload) -> Vec<String> {
    let rules = listed(policy.spec, "ingress");
    if workload.ports.is_empty() && !rules.is_empty() {
        let why = match workload.pods {
            Pods::Labelled(_) => "whose containers name no port",
            Pods::Every => "whose ports no manifest says",
        };
        return vec![format!(
            "lets something in to the pods of the {}, {why}",
            workload.said
        )];
    }
    let mut said = Vec::new();
    // Each port that a rule names, with the first rule that names it.
    let mut named: Vec<((&str, &str), usize)> = Vec::new();
    for (rule, number) in rules.into_iter().zip(1..) {
        let by = format!("lets in, by rule {number} of its `ingress`,");
        let ports = listed(Some(rule), "ports");
        match ports.len() {
            0 => said.push(format!("{by} at every port, since it names none")),
            1 => {}
            many => said.push(format!("{by} at {many} ports, where a rule names one")),
        }
        for port in ports {
            let Some(at) = port.get("port") else {
                said.push(format!("{by} at every port, since it names none"));
                continue;
            };
            let one = at.as_str().map(|at| (at, protocol(port)));
            let Some(one) = one.filter(|one| workload.ports.contains(one)) else {
                said.push(format!(
                    "{by} at the port {at} over {}, which no container of the {} names",
                    protocol(port),
                    workload.said
                ));
                continue;
            };
            match named.iter().find(|(before, _)| *before == one) {
                Some((_, first)) => said.push(format!(
                    "{by} at the port `{}`, which its rule {first} names too",
                    one.0
                )),
                None => named.push((one, number)),
            }
        }
        said.extend(unnamed(rule).into_iter().map(|from| format!("{by} {from}")));
    }
    said
}

/// Returns, for each peer that `rule` lets in and that the rule of this check does not allow, whom it lets in.
fn unnamed(rule: &Value) -> Vec<String> {
    let peers = listed(Some(rule), "from");
    if peers.is_empty() {
        return vec!["from everywhere, since it names no peer".to_owned()];
    }
    let mut said = Vec::new();
    for (peer, number) in peers.into_iter().zip(1..) {
        for (selector, whose) in [
            ("namespaceSelector", "a namespace"),
            ("podSelector", "its pods"),
        ] {
            let named = labels(peer.pointer(&format!("/{selector}/matchLabels")));
            if named.is_none() {
                said.push(format!(
                    "from its peer {number}, which names no label of {whose}"
                ));
            }
        }
    }
    said
}

/// Returns what `policy` lets the pods of `workload` out at that the rule does not allow, and each port that it does not let them out at and that the rule asks for.
fn egress(policy: &Policy, workload: &Workload) -> Vec<String> {
    let mut said = Vec::new();
    // Each port that a rule names, with its protocol.
    let mut open: Vec<(u64, &str)> = Vec::new();
    for (rule, number) in listed(policy.spec, "egress").into_iter().zip(1..) {
        let by = format!("lets out, by rule {number} of its `egress`,");
        let ports = listed(Some(rule), "ports");
        if ports.is_empty() || ports.iter().any(|port| port.get("port").is_none()) {
            said.push(format!("{by} at every port, since it does not name each"));
        }
        if listed(Some(rule), "to").is_empty() {
            said.push(format!("{by} to everywhere, since it names no destination"));
        }
        match workload.pods {
            Pods::Labelled(_) => {}
            Pods::Every => said.extend(unsaid(rule).into_iter().map(|what| format!("{by} {what}"))),
        }
        let number_of = |port: &&Value| port.get("port").and_then(Value::as_u64);
        open.extend(
            ports
                .iter()
                .filter_map(|port| Some((number_of(port)?, protocol(port)))),
        );
    }
    let pods = &workload.said;
    for over in ["UDP", "TCP"] {
        if !open.contains(&(NAMES, over)) {
            said.push(format!(
                "does not let the pods of the {pods} out at port {NAMES} over {over}, at which the cluster's resolver of names answers"
            ));
        }
    }
    for database in &workload.databases {
        match database {
            None => said.push(format!(
                "is of the {pods}, whose `--database` is given an address whose port cannot be read"
            )),
            Some(port) if !open.contains(&(*port, "TCP")) => said.push(format!(
                "does not let the pods of the {pods} out at port {port}, that of the address that `--database` gives them"
            )),
            Some(_) => {}
        }
    }
    said
}

/// Returns what `rule` lets out at and to without naming it, which the rule of this check does not allow of pods that something else than the chart makes: a range of ports, by the key `endPort`, whatever it holds, and a destination that names neither a range of addresses nor pods.
fn unsaid(rule: &Value) -> Vec<&'static str> {
    let ports = listed(Some(rule), "ports");
    let ranged = ports.iter().any(|port| port.get("endPort").is_some());
    let names = |peer: &&Value| {
        ["ipBlock", "namespaceSelector", "podSelector"]
            .into_iter()
            .any(|key| peer.get(key).is_some_and(Value::is_object))
    };
    let destined = listed(Some(rule), "to").iter().all(names);
    let mut said = Vec::new();
    if ranged {
        said.push("at a range of ports, by `endPort`, where it names each port alone");
    }
    if !destined {
        said.push("to a destination that names nothing");
    }
    said
}

/// Returns the name in the metadata of `value`, or nothing where it gives none.
fn name(value: &Value) -> &str {
    let name = value.pointer("/metadata/name").and_then(Value::as_str);
    name.unwrap_or_default()
}

/// Returns the namespace that `value` is in: the one that its metadata names, or the release's where it names none, or gives it as null or as an empty text. Kubernetes reads both of those as none, and helm installs a manifest that names none into its release's.
fn within(value: &Value) -> &str {
    let named = value.pointer("/metadata/namespace").and_then(Value::as_str);
    named.filter(|named| !named.is_empty()).unwrap_or(NAMESPACE)
}

/// Returns the labels that `value` holds, where it holds one at least: a selector of none selects everything.
fn labels(value: Option<&Value>) -> Option<&Map<String, Value>> {
    let labels = value.and_then(Value::as_object);
    labels.filter(|labels| !labels.is_empty())
}

/// Returns the items of the list that `value` holds under `key`, and none where it holds no list there.
fn listed<'a>(value: Option<&'a Value>, key: &str) -> Vec<&'a Value> {
    let list = value.and_then(|value| value.get(key));
    let items = list.and_then(Value::as_array);
    items.map_or_default(|items| items.iter().collect())
}

/// Returns the protocol that `port` names: TCP where it names none, as Kubernetes reads it.
fn protocol(port: &Value) -> &str {
    let named = port.get("protocol").and_then(Value::as_str);
    named.unwrap_or("TCP")
}

/// Returns each value that `container` is given for `flag`, as `<flag> <value>` or `<flag>=<value>`, in its command or its arguments.
fn given<'a>(container: &'a Value, flag: &str) -> Vec<&'a str> {
    let words: Vec<&str> = ["command", "args"]
        .into_iter()
        .flat_map(|key| listed(Some(container), key))
        .filter_map(Value::as_str)
        .collect();
    let after = words.iter().zip(words.iter().skip(1));
    let apart = after
        .filter(|(word, _)| **word == flag)
        .map(|(_, next)| *next);
    let joined = words
        .iter()
        .filter_map(|word| word.strip_prefix(flag)?.strip_prefix('='));
    apart.chain(joined).collect()
}

/// Returns the port of the database's address `address`, Postgres' own where it names none, or none where it is no address or its port is no number.
fn port_of(address: &str) -> Option<u64> {
    let (_, rest) = address.split_once("://")?;
    let place = rest.split(['/', '?']).next()?;
    let host = place.rsplit_once('@').map_or(place, |(_, host)| host);
    // An IPv6 address stands in brackets, and holds colons of its own.
    let after = host.rsplit_once(']').map_or(host, |(_, after)| after);
    let port = after.split_once(':').map(|(_, port)| port);
    port.map_or(Some(POSTGRES), |port| port.parse().ok())
}
