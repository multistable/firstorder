// SPDX-License-Identifier: Apache-2.0
//! What the sessions of a pool are given, for a test that asks nothing of what they are.

use crate::{KindSession, Sessions, Toleration};

/// Returns what the sessions of a pool are given where a test does not say: every value that a chart gives, each another one than the chart's own.
#[must_use]
pub fn sessions() -> Sessions {
    let given = |kind: &str, secrets: &[&str]| KindSession {
        image: format!("registry.example/sessions/{kind}"),
        account: format!("the-{kind}-account"),
        cpu: "2".to_owned(),
        memory: "8Gi".to_owned(),
        scratch: "20Gi".to_owned(),
        secrets: secrets.iter().map(ToString::to_string).collect(),
    };
    let pair = |name: &str, value: &str| [(name.to_owned(), value.to_owned())].into();
    Sessions {
        build: given("build", &["model", "packages"]),
        investigate: given("investigate", &[]),
        runtime_class: Some("apart".to_owned()),
        node_selector: pair("example.com/nodes", "sessions"),
        tolerations: vec![Toleration {
            key: "example.com/sessions".to_owned(),
            operator: Some("Exists".to_owned()),
            value: None,
            effect: Some("NoSchedule".to_owned()),
        }],
        annotations: pair("example.com/evict", "false"),
        program: "https://cells.example".to_owned(),
        order_key: "the public half of the engine's key".to_owned(),
    }
}
