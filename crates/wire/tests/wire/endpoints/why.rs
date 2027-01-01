// SPDX-License-Identifier: Apache-2.0
//! The read of why a card waits, as the contract of the endpoints publishes it.

use serde_json::{Value, json};

use super::by_people_and_automations;
use crate::contracts::{API, schema};

/// Why a card waits is published as a read of its own beside the card's, by the same permission and of the same card, which answers a contract of its own.
///
/// Scenario: the endpoints `GET /v1/orgs/{org}/cards/{card}/why` and `GET /v1/orgs/{org}/cards/{card}` of the committed contract are read.
///
/// Expected behavior:
/// - both take their organisation and their card and nothing else, take no body, and declare `card.read`;
/// - the first answers, and refuses, as its own contract states.
#[test]
fn the_contract_holds_the_read_of_why_a_card_waits() {
    let api = schema(API);
    let [why, card] = [
        "/v1/orgs/{org}/cards/{card}/why",
        "/v1/orgs/{org}/cards/{card}",
    ]
    .map(|path| &api["paths"][path]["get"]);
    let shape = |status: &str| -> Value {
        why["responses"][status]["content"]["application/json"]["schema"]["$ref"].clone()
    };

    for read in [why, card] {
        assert_eq!(
            read["parameters"],
            json!([
                {"$ref": "#/components/parameters/org"},
                {"$ref": "#/components/parameters/card"},
            ])
        );
        assert_eq!(read["security"], by_people_and_automations(&["card.read"]));
        assert_eq!(read.get("requestBody"), None);
    }
    assert_eq!(shape("200"), "card-why.json#/$defs/Answered");
    assert_eq!(shape("default"), "card-why.json#/$defs/Refused");
}
