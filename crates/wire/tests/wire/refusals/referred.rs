// SPDX-License-Identifier: Apache-2.0
//! Which contracts hold a refusal, and that each refers to the one contract of a refusal for it.

use firstorder_wire::generated;
use serde_json::{Value, json};

use crate::contracts::schema;

/// Each contract that holds a refusal refers to the contract of a refusal for the refusal, its code and its class, and holds none of the three itself, so that a code is written in one contract.
///
/// Scenario: the definitions `Refusal`, `Code` and `Class` of each contract that the crate writes, but the refusal's own, are read.
///
/// Expected behavior:
/// - the contracts that hold a refusal are those that this test lists, and hold all three, each a reference to the contract of a refusal, with no more beside the refusal's than its `if` and its `then`;
/// - no other contract holds any of the three.
#[test]
fn each_contract_refers_to_the_one_refusal() {
    let shared = [
        ("Refusal", json!({"$ref": "refusal.json"})),
        ("Code", json!({"$ref": "refusal.json#/$defs/Code"})),
        ("Class", json!({"$ref": "refusal.json#/$defs/Class"})),
    ];
    let mut holding = Vec::new();

    for file in generated() {
        let root = schema(&file.text);
        let held: Vec<Value> = shared
            .iter()
            .filter_map(|(name, _)| root["$defs"].get(*name).cloned())
            .map(|mut definition| {
                if let Some(definition) = definition.as_object_mut() {
                    definition.retain(|key, _| key != "if" && key != "then");
                }
                definition
            })
            .collect();
        if held.is_empty() || file.path == "contracts/refusal.json" {
            continue;
        }

        let referred: Vec<Value> = shared.iter().map(|(_, to)| to.clone()).collect();
        assert_eq!(held, referred, "{}", file.path);
        holding.push(file.path);
    }
    assert_eq!(
        holding,
        [
            "contracts/describe.json",
            "contracts/listing.json",
            "contracts/skill-show.json",
            "contracts/skill-install.json",
            "contracts/dev-cases.json",
            "contracts/dev-read.json",
            "contracts/dev-guards.json",
            "contracts/policy-check.json",
            "contracts/receipt.json",
            "contracts/serve.json",
            "contracts/up.json",
            "contracts/smoke.json",
            "contracts/pool-run.json",
            "contracts/doctor.json",
            "contracts/card-view.json",
            "contracts/card-why.json",
            "contracts/cards-page.json",
            "contracts/asks-page.json",
            "contracts/ask-view.json",
            "contracts/committed.json",
            "contracts/feed.json",
            "contracts/feed-page.json",
            "contracts/dev-replay.json",
            "contracts/migrate.json",
            "contracts/org-create.json",
            "contracts/org-invite.json",
            "contracts/org-list.json",
            "contracts/automation-create.json",
            "contracts/caller.json",
            "contracts/permission-list.json",
            "contracts/policy.json",
            "contracts/organisation-state.json",
            "contracts/boards.json",
            "contracts/settings.json",
            "contracts/tags.json",
            "contracts/repositories.json",
            "contracts/pools.json",
            "contracts/pool-runner.json",
            "contracts/turn-host.json",
            "contracts/tokens.json",
            "contracts/deliveries.json",
        ]
    );
}
