// SPDX-License-Identifier: Apache-2.0
//! The values of a pool's sessions: what each session's Job is made of in the pool's cluster, as one file, which the pool's chart writes and its runner (of a pool) reads.
//!
//! The chart's rule of admission is made of the same values, and refuses a Job of any other. So the reader is closed: a field that it does not know is refused by its name, since a runner (of a pool) that passed one over would make Jobs that the rule refuses.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::sample::Sample;

/// What the sessions of a pool run as in its cluster, as the chart that made their namespace was given it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PoolSessions {
    /// The program's own image, by its digest, which a session runs whose kind is given none.
    pub image: String,
    /// What each kind of session is given.
    pub kinds: SessionKinds,
    /// The runtime class of each pod. Absent where each has the cluster's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runtime_class: Option<String>,
    /// The labels that the node of each pod carries: none where any node will do.
    pub node_selector: BTreeMap<String, String>,
    /// The taints of a node that each pod tolerates, in the order in which the rule of admission asks for them.
    pub tolerations: Vec<SessionToleration>,
    /// The annotations of each Job and of its pod, each with its value.
    pub annotations: BTreeMap<String, String>,
}

/// What each kind of session is given, every kind stated.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SessionKinds {
    /// What a session that writes is given.
    pub build: SessionKind,
    /// What a session that only reads is given.
    pub investigate: SessionKind,
}

/// What the sessions of one kind are given.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SessionKind {
    /// The service account, by which the rule of admission tells the kind.
    pub account: String,
    /// The kind's own image, by its digest, which runs the command that it was built with. It says itself as which user it runs, and a node begins none that says root, or that names no number. Absent where the kind runs the program's own image, as a scripted turn.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// The share of the processor, as Kubernetes writes one: a session's request and its limit.
    pub cpu: String,
    /// The memory, likewise.
    pub memory: String,
    /// The room of the folder that the session may write, likewise.
    pub scratch: String,
    /// The names of the Secrets whose files the session reads, each of which exists in the sessions' namespace.
    pub secrets: Vec<String>,
    /// Whether the session may write the root of its container. Absent where it may not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub writable_root: bool,
}

/// A taint of a node that a session's pod tolerates, in Kubernetes' own words, each absent where the chart was given none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SessionToleration {
    /// The taint's key.
    pub key: String,
    /// How its value is compared: `Equal` or `Exists`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operator: Option<String>,
    /// Its value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// Its effect, or every effect where there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect: Option<String>,
}

impl Sample for PoolSessions {
    /// Returns the values of a pool whose chart was given every one, whose builds run the program's own image, and whose investigations run an image of their own, the root of which they may write; and those of the same pool, where its chart was given nothing but its kinds.
    fn samples() -> Vec<Self> {
        let pair = |name: &str, value: &str| [(name.to_owned(), value.to_owned())].into();
        let kind = |kind: &str| SessionKind {
            account: format!("the-{kind}-account"),
            image: None,
            cpu: "2".to_owned(),
            memory: "8Gi".to_owned(),
            scratch: "20Gi".to_owned(),
            secrets: Vec::new(),
            writable_root: false,
        };
        let given = Self {
            image: "registry.example/firstorder".to_owned(),
            kinds: SessionKinds {
                build: SessionKind {
                    secrets: vec!["model".to_owned(), "packages".to_owned()],
                    ..kind("build")
                },
                investigate: SessionKind {
                    image: Some("registry.example/sessions/investigate".to_owned()),
                    writable_root: true,
                    ..kind("investigate")
                },
            },
            runtime_class: Some("apart".to_owned()),
            node_selector: pair("example.com/nodes", "sessions"),
            tolerations: vec![
                SessionToleration {
                    key: "example.com/sessions".to_owned(),
                    operator: Some("Exists".to_owned()),
                    value: None,
                    effect: Some("NoSchedule".to_owned()),
                },
                SessionToleration {
                    key: "example.com/kept".to_owned(),
                    operator: None,
                    value: Some("yes".to_owned()),
                    effect: None,
                },
            ],
            annotations: pair("example.com/evict", "false"),
        };
        let bare = Self {
            runtime_class: None,
            node_selector: BTreeMap::new(),
            tolerations: Vec::new(),
            annotations: BTreeMap::new(),
            ..given.clone()
        };
        vec![given, bare]
    }
}
