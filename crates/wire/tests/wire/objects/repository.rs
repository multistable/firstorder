// SPDX-License-Identifier: Apache-2.0
//! A repository as an object, against `contracts/repositories.json`: its spec, which is written as the policy's file writes it but for its id, and what the object says of each value that the spec leaves out.

use firstorder_wire::Sample;
use firstorder_wire::object::{Object, RepositorySpec};
use serde_json::{Value, json};

use crate::contracts::{REPOSITORIES, admits, definition, schema};

/// Returns each sample repository as an object, as JSON writes it.
fn written() -> Vec<Value> {
    let samples = Object::<RepositorySpec>::samples();
    samples
        .iter()
        .map(|object| serde_json::to_value(object).unwrap())
        .collect()
}

/// The contract of the repositories admits each sample, and each reads back as it was written.
///
/// Scenario: the two samples, a repository of which its name alone was said and one that a Terraform workspace manages whose spec gives each field, are each written, checked against the definition `Repository` of the contract and read again; and both are read field by field.
///
/// Expected behavior:
/// - each is admitted by the contract, and reads as the one that was written;
/// - each is what this test writes out.
#[test]
fn a_repository_is_written_as_its_contract_says() {
    let contract = definition(&schema(REPOSITORIES), "Repository");
    let (samples, written) = (Object::<RepositorySpec>::samples(), written());

    for (value, object) in written.iter().zip(&samples) {
        assert!(admits(&contract, value), "{value}");
        assert_eq!(
            &serde_json::from_value::<Object<RepositorySpec>>(value.clone()).unwrap(),
            object
        );
    }
    assert_eq!(
        json!(written),
        json!([
            {
                "id": "core",
                "etag": "e07b52",
                "generation": 1,
                "spec": {"name": "acme/core"},
                "defaults": {
                    "forge_id": {"from": "forge"},
                    "merge": {"value": "direct", "from": "binary"},
                    "required": {"from": "forge"},
                },
                "status": {"observed": 1, "conditions": []},
            },
            {
                "id": "infrastructure",
                "etag": "38ac19",
                "generation": 3,
                "managed_by": {"manager": "terraform", "id": "infra-main"},
                "spec": {
                    "forge_id": 870_214_563,
                    "name": "acme/Infrastructure.live",
                    "required": ["plan"],
                    "merge": "queue",
                    "applied_by": "apply/",
                },
                "defaults": {},
                "status": {"observed": 3, "conditions": []},
            },
        ])
    );
}

/// What a repository's object says of the statuses that it requires is nothing at all where nobody said them: that they are the forge's to say, with no value, and never that there are none; a spec that requires an empty list says so itself.
///
/// Scenario: the values that a spec leaves out are asked for of one that gives its name alone, and of one that gives its name and an empty `required`.
///
/// Expected behavior:
/// - the first's `required` is from `forge` and has no value;
/// - the second's `required` is no default, and stands in the spec as an empty list.
#[test]
fn required_left_out_is_not_known_and_never_none() {
    let of = |spec: Value| {
        let spec: RepositorySpec = serde_json::from_value(spec).unwrap();
        let defaults = serde_json::to_value(spec.defaults()).unwrap();
        (serde_json::to_value(spec).unwrap(), defaults)
    };

    let (spec, defaults) = of(json!({"name": "acme/core"}));
    let (says_none, of_none) = of(json!({"name": "acme/core", "required": []}));

    assert_eq!(spec, json!({"name": "acme/core"}));
    assert_eq!(defaults["required"], json!({"from": "forge"}));
    assert_eq!(says_none["required"], json!([]));
    assert_eq!(of_none.get("required"), None);
}
