// SPDX-License-Identifier: Apache-2.0
//! The line of a policy's change, `policy.changed`, against `contracts/events.json`.

use firstorder_wire::object::ManagedBy;
use firstorder_wire::policy::PolicyChanged;
use firstorder_wire::{Open, Sample};
use serde_json::{Value, json};

use crate::contracts::{EVENTS, admits, definition, schema};

/// A policy's change is written with the number that it made, any manager that wrote it, and each object that changed: its collection, its id, its spec whole or nothing where it was removed, and who manages it from then.
///
/// Scenario: each sample of `policy.changed` is written as JSON, held to the committed definition named for its kind, and read again: settings that a Terraform workspace wrote, and settings emptied and a board removed by hand.
///
/// Expected behavior:
/// - the first is the policy 2, written by the workspace `infra-main`, which manages the settings from then, with their spec whole;
/// - the second is the policy 3, with no manager: the settings with an empty spec, and the board `core` with none;
/// - the definition admits each, and each reads back as its sample.
#[test]
fn a_policys_change_names_each_object_with_its_spec_or_as_removed() {
    let published = definition(&schema(EVENTS), "policy.changed");
    let samples = PolicyChanged::samples();
    let written: Vec<Value> = samples
        .iter()
        .map(|change| serde_json::to_value(change).unwrap())
        .collect();

    let workspace = json!({"manager": "terraform", "id": "infra-main"});
    assert_eq!(
        written,
        [
            json!({
                "number": 2,
                "manager": workspace,
                "changed": [{
                    "collection": "settings",
                    "id": "settings",
                    "written": {"name": "Acme", "unseen_ask_after_hours": 4},
                    "managed_by": workspace,
                }],
            }),
            json!({
                "number": 3,
                "changed": [
                    {"collection": "settings", "id": "settings", "written": {}},
                    {"collection": "boards", "id": "core"},
                ],
            }),
        ]
    );
    for (sample, line) in samples.iter().zip(&written) {
        assert!(admits(&published, line), "{line}");
        assert_eq!(
            &serde_json::from_value::<PolicyChanged>(line.clone()).unwrap(),
            sample
        );
    }
}

/// A change written by a manager of a kind that this program does not know, of a collection that it does not know, is read and written back as it came.
///
/// Scenario: the first sample is given the manager `pulumi` `main`, and an object of the collection `calendars` whose spec holds a list and an object.
///
/// Expected behavior:
/// - the definition admits it, it reads with the manager kept as unknown, and it is written back as it was read.
#[test]
fn a_newer_programs_change_of_the_policy_is_kept_as_it_came() {
    let mut line = serde_json::to_value(&PolicyChanged::samples()[0]).unwrap();
    line["manager"] = json!({"manager": "pulumi", "id": "main"});
    line["changed"] = json!([{
        "collection": "calendars",
        "id": "holidays",
        "written": {"days": ["2027-01-01"], "of": {"country": "PT"}},
    }]);

    let read: PolicyChanged = serde_json::from_value(line.clone()).unwrap();

    assert!(
        admits(&definition(&schema(EVENTS), "policy.changed"), &line),
        "{line}"
    );
    assert_eq!(
        read.manager.as_ref().map(|by: &ManagedBy| &by.manager),
        Some(&Open::Unknown(json!("pulumi")))
    );
    assert_eq!(serde_json::to_value(&read).unwrap(), line);
}
