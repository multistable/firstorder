// SPDX-License-Identifier: Apache-2.0
//! The read of how an organisation stands, as the contract of the endpoints publishes it.

use serde_json::{Value, json};

use super::by_people_and_automations;
use crate::contracts::{API, schema};

/// How an organisation stands is published as one read of the organisation, which names nothing else, asks one permission and answers a contract of its own.
///
/// Scenario: the endpoint `GET /v1/orgs/{org}/state` of the committed contract is read, and what its path holds beside it.
///
/// Expected behavior:
/// - it takes its organisation and nothing else, takes no body, and declares `board.read` under each credential that opens it;
/// - it answers, and refuses, as its own contract states;
/// - no other method is published there.
#[test]
fn the_contract_holds_the_read_of_how_an_organisation_stands() {
    let api = schema(API);
    let path = &api["paths"]["/v1/orgs/{org}/state"];
    let read = &path["get"];
    let shape = |status: &str| -> Value {
        read["responses"][status]["content"]["application/json"]["schema"]["$ref"].clone()
    };

    assert_eq!(
        read["parameters"],
        json!([{"$ref": "#/components/parameters/org"}])
    );
    assert_eq!(read["security"], by_people_and_automations(&["board.read"]));
    assert_eq!(read.get("requestBody"), None);
    assert_eq!(shape("200"), "organisation-state.json#/$defs/Answered");
    assert_eq!(shape("default"), "organisation-state.json#/$defs/Refused");
    assert_eq!(
        path.as_object().unwrap().keys().collect::<Vec<_>>(),
        ["get"]
    );
}
