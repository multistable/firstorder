// SPDX-License-Identifier: Apache-2.0
//! Each network policy of a rendered copy, held to the workload whose pods it selects (CHART-007): what a chart's page says of who reaches each workload, and of what each reaches, held of the manifests that the chart renders, which a template that breaks it changes once its rendered copies are written again.
//!
//! A workload is a Deployment or a Job. Its pods are those of its template, which carry the template's labels, and its ports are those that its containers name. A policy is a workload's where its pod selector holds exactly that workload's labels, and nothing else.

use serde_json::Value;
use serde_saphyr::Spanned;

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
pub(super) struct Manifest {
    /// The line, from 1, at which it begins.
    pub(super) line: u32,
    /// What it holds.
    pub(super) value: Value,
}

/// A Deployment or a Job, by what its pods carry and name.
struct Workload<'a> {
    /// Its kind.
    kind: &'a str,
    /// Its name.
    name: &'a str,
    /// The line at which its manifest begins.
    line: u32,
    /// The labels of its pod template, which its pods carry.
    labels: &'a Value,
    /// Each port that a container of its pods names.
    ports: Vec<&'a Value>,
    /// The port of each address that a container is given by `--database`.
    databases: Vec<u64>,
}

/// A network policy.
struct Policy<'a> {
    /// Its name.
    name: &'a str,
    /// The line at which its manifest begins.
    line: u32,
    /// Its `spec`.
    spec: &'a Value,
}

/// Returns each manifest of the rendered copy `copy`, in its order, or what its reader says where it does not read as YAML. A document that holds nothing is none.
pub(super) fn manifests(copy: &str) -> Result<Vec<Manifest>, String> {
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

/// Returns a finding at `path` for each network policy of the rendered copy `copy` that does not hold what the rule says, and for each workload whose pods no one policy selects, each with `fix`.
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
    let workloads: Vec<Workload> = manifests.iter().filter_map(workload).collect();
    let policies: Vec<Policy> = manifests.iter().filter_map(policy).collect();
    let mut found = Vec::new();
    for workload in &workloads {
        let selecting: Vec<&str> = policies
            .iter()
            .filter(|policy| selects(policy, workload))
            .map(|policy| policy.name)
            .collect();
        let what = if selecting.is_empty() {
            "no network policy".to_owned()
        } else if selecting.len() > 1 {
            format!(
                "{} network policies, `{}`,",
                selecting.len(),
                selecting.join("`, `")
            )
        } else {
            continue;
        };
        let what = format!(
            "the pods of the {} `{}` are selected by {what} whose pod selector holds exactly the labels of their template, where one is",
            workload.kind, workload.name
        );
        found.push(finding(workload.line, &what));
    }
    for policy in &policies {
        let mut said = typed(policy);
        let bound: Vec<&Workload> = workloads
            .iter()
            .filter(|workload| selects(policy, workload))
            .collect();
        match bound.as_slice() {
            [workload] => {
                said.extend(ingress(policy, workload));
                said.extend(egress(policy, workload));
            }
            [] => said.push(
                "selects no Deployment's or Job's pods by exactly the labels of their template"
                    .to_owned(),
            ),
            more => said.push(format!(
                "selects the pods of {} workloads, whose templates carry the same labels",
                more.len()
            )),
        }
        for what in said {
            let what = format!("the network policy `{}` {what}", policy.name);
            found.push(finding(policy.line, &what));
        }
    }
    found
}

/// Returns the workload that `manifest` is, where it is a Deployment or a Job.
fn workload(manifest: &Manifest) -> Option<Workload<'_>> {
    let value = &manifest.value;
    let kind = value.get("kind").and_then(Value::as_str)?;
    if !matches!(kind, "Deployment" | "Job") {
        return None;
    }
    let containers = listed(value.pointer("/spec/template/spec/containers"));
    let ports = containers
        .iter()
        .flat_map(|container| listed(container.get("ports")))
        .collect();
    let databases = containers
        .iter()
        .flat_map(|container| given(listed(container.get("args")), "--database"))
        .filter_map(port_of)
        .collect();
    Some(Workload {
        kind,
        name: named(value),
        line: manifest.line,
        labels: value.pointer("/spec/template/metadata/labels")?,
        ports,
        databases,
    })
}

/// Returns the network policy that `manifest` is, where it is one.
fn policy(manifest: &Manifest) -> Option<Policy<'_>> {
    let value = &manifest.value;
    if value.get("kind").and_then(Value::as_str) != Some("NetworkPolicy") {
        return None;
    }
    Some(Policy {
        name: named(value),
        line: manifest.line,
        spec: value.get("spec")?,
    })
}

/// Returns the name in the metadata of `value`, or none.
fn named(value: &Value) -> &str {
    let name = value.pointer("/metadata/name").and_then(Value::as_str);
    name.unwrap_or_default()
}

/// Returns the items of `value` where it is a list, and none where it is not.
fn listed(value: Option<&Value>) -> Vec<&Value> {
    value
        .and_then(Value::as_array)
        .map_or_default(|items| items.iter().collect())
}

/// Returns each value that `args` gives the flag `flag`, as `<flag> <value>` or `<flag>=<value>`.
fn given<'a>(args: Vec<&'a Value>, flag: &str) -> Vec<&'a str> {
    let words: Vec<&str> = args.into_iter().filter_map(Value::as_str).collect();
    let mut values = Vec::new();
    let mut next = false;
    for word in words {
        if next {
            values.push(word);
        }
        next = word == flag;
        if let Some(value) = word
            .strip_prefix(flag)
            .and_then(|rest| rest.strip_prefix('='))
        {
            values.push(value);
        }
    }
    values
}

/// Returns the port of the database's address `address`, its scheme's own where it names none; or none where it names one that is no number.
fn port_of(address: &str) -> Option<u64> {
    let (_, rest) = address.split_once("://")?;
    let authority = rest.split(['/', '?']).next().unwrap_or_default();
    let host = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    let port = match host.strip_prefix('[') {
        Some(bracketed) => bracketed.split_once(']')?.1.strip_prefix(':'),
        None => host.split_once(':').map(|(_, port)| port),
    };
    port.map_or(Some(POSTGRES), |port| port.parse().ok())
}

/// Whether the pod selector of `policy` holds exactly the labels of the pod template of `workload`, and nothing else.
fn selects(policy: &Policy, workload: &Workload) -> bool {
    let selector = policy.spec.get("podSelector").and_then(Value::as_object);
    let Some(selector) = selector else {
        return false;
    };
    selector.len() == 1 && selector.get("matchLabels") == Some(workload.labels)
}

/// Returns what `policy` lacks of the two types of a policy, each as what it does not set.
fn typed(policy: &Policy) -> Vec<String> {
    let set = listed(policy.spec.get("policyTypes"));
    let lacks = ["Ingress", "Egress"]
        .into_iter()
        .filter(|kind| !set.iter().any(|set| set.as_str() == Some(kind)));
    let said = |kind| format!("does not set `{kind}` among its `policyTypes`");
    lacks.map(said).collect()
}

/// Returns what the rules of `policy`'s `ingress` let in that the rule does not allow, of the pods of `workload`.
fn ingress(policy: &Policy, workload: &Workload) -> Vec<String> {
    let rules = listed(policy.spec.get("ingress"));
    if workload.ports.is_empty() {
        if rules.is_empty() {
            return Vec::new();
        }
        return vec![format!(
            "lets in to the pods of the {} `{}` by its `ingress`, where their containers name no port, so that nothing is to reach them",
            workload.kind, workload.name
        )];
    }
    let mut said = Vec::new();
    // Each declared port that a rule names, by its place among the workload's, with that rule.
    let mut named: Vec<(usize, usize)> = Vec::new();
    for (at, rule) in rules.iter().enumerate() {
        let number = at + 1;
        let by = format!("lets in, by its rule {number} of `ingress`,");
        let ports = listed(rule.get("ports"));
        match ports.len() {
            0 => said.push(format!("{by} at every port, since the rule names none")),
            1 => {}
            many => said.push(format!("{by} at {many} ports, where a rule names one")),
        }
        for port in ports {
            if port.get("port").is_none() {
                let protocol = protocol_of(port);
                said.push(format!(
                    "{by} at every port over {protocol}, since an entry of its `ports` names none"
                ));
                continue;
            }
            let which = workload
                .ports
                .iter()
                .position(|declared| same(declared, port));
            match which {
                None => said.push(format!(
                    "{by} at the port {}, which no container of the {} `{}` names",
                    shown(port),
                    workload.kind,
                    workload.name
                )),
                Some(which) => match named.iter().find(|(declared, _)| *declared == which) {
                    Some((_, first)) => said.push(format!(
                        "{by} at the port {}, which its rule {first} names too",
                        shown(port)
                    )),
                    None => named.push((which, number)),
                },
            }
        }
        let peers = listed(rule.get("from"));
        if peers.is_empty() {
            said.push(format!(
                "{by} every pod and every address, since the rule names no peer"
            ));
        }
        for (at, peer) in peers.iter().enumerate() {
            let peer_number = at + 1;
            for (selector, what) in [
                ("namespaceSelector", "a namespace"),
                ("podSelector", "its pods"),
            ] {
                let labels = peer.pointer(&format!("/{selector}/matchLabels"));
                let none = labels
                    .and_then(Value::as_object)
                    .is_none_or(serde_json::Map::is_empty);
                if none {
                    said.push(format!(
                        "{by} from the rule's peer {peer_number}, which names no label of {what}"
                    ));
                }
            }
        }
    }
    said
}

/// Returns what the rules of `policy`'s `egress` do not name, of what the rule asks that the pods of `workload` are let out at.
fn egress(policy: &Policy, workload: &Workload) -> Vec<String> {
    let rules = listed(policy.spec.get("egress"));
    let mut said = Vec::new();
    for (at, rule) in rules.iter().enumerate() {
        if listed(rule.get("ports")).is_empty() {
            said.push(format!(
                "lets out, by its rule {} of `egress`, at every port, since the rule names none",
                at + 1
            ));
        }
    }
    let open = |number: u64, protocol: &str| {
        let ports = rules.iter().flat_map(|rule| listed(rule.get("ports")));
        ports.into_iter().any(|port| {
            port.get("port").and_then(Value::as_u64) == Some(number)
                && protocol_of(port) == protocol
        })
    };
    let pods = format!("no pod of the {} `{}`", workload.kind, workload.name);
    for protocol in ["UDP", "TCP"] {
        if !open(NAMES, protocol) {
            said.push(format!(
                "lets {pods} out at port {NAMES} over {protocol}, at which the cluster's resolver of names answers"
            ));
        }
    }
    for port in &workload.databases {
        if !open(*port, "TCP") {
            said.push(format!(
                "lets {pods} out at port {port}, that of the address that it is given by `--database`"
            ));
        }
    }
    said
}

/// Whether the port `port` of a rule names the port `declared` of a container: by its name, or by its number; over one protocol.
fn same(declared: &Value, port: &Value) -> bool {
    let by = match port.get("port") {
        Some(Value::String(name)) => declared.get("name").and_then(Value::as_str) == Some(name),
        Some(number @ Value::Number(_)) => declared.get("containerPort") == Some(number),
        Some(_) | None => false,
    };
    by && protocol_of(declared) == protocol_of(port)
}

/// Returns the protocol that `port` names, `TCP` where it names none, as Kubernetes reads it.
fn protocol_of(port: &Value) -> &str {
    port.get("protocol")
        .and_then(Value::as_str)
        .unwrap_or("TCP")
}

/// Returns the port that an entry of a rule's `ports` names as a finding says it: its name or its number, quoted.
fn shown(port: &Value) -> String {
    match port.get("port") {
        Some(Value::String(name)) => format!("`{name}`"),
        Some(other) => format!("`{other}`"),
        None => "`*`".to_owned(),
    }
}
