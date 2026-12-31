// SPDX-License-Identifier: Apache-2.0
//! The endpoints of a turn host, as the contract of the API publishes them.

use serde_json::{Value, json};

use crate::contracts::{API, schema};

/// The read of its work order by a turn host is published under the scheme of an attempt's token, which no other endpoint is, with what it answers.
///
/// Scenario: the endpoint `GET /v1/orgs/{org}/turns/{card}/{turn}/order` of the committed contract is read whole, with the parameter `turn`, and the names of the endpoints that are under the scheme of an attempt's token.
///
/// Expected behavior:
/// - it is what this test writes out: its sentence with who alone calls it, the attempt's scheme with no permission, its organisation, its card and its turn, no body, and its answer and its refusal, each of the turn host's contract;
/// - it alone is under the attempt's scheme;
/// - the turn is a part of the path, by the number that its attempt's claim gives.
#[test]
fn the_contract_holds_the_read_of_a_work_order_under_its_own_scheme() {
    let api = schema(API);
    let under_the_attempts: Vec<&Value> = api["paths"]
        .as_object()
        .unwrap()
        .values()
        .flat_map(|methods| methods.as_object().unwrap().values())
        .filter(|operation| operation["security"][0].get("attempt").is_some())
        .map(|operation| &operation["operationId"])
        .collect();

    assert_eq!(
        api["paths"]["/v1/orgs/{org}/turns/{card}/{turn}/order"],
        json!({"get": {
            "operationId": "turns.order",
            "description": "Answers the work order of the attempt whose token the request shows, whole, as the attempt's claim handed it, as often as it is asked while the attempt is live. It is refused `not_live` once the program asked the attempt to go, or holds that its claim lapsed, or that it is gone. The attempt's turn host alone calls it, with the attempt's token, and it asks no permission.",
            "security": [{"attempt": []}],
            "parameters": [
                {"$ref": "#/components/parameters/org"},
                {"$ref": "#/components/parameters/card"},
                {"$ref": "#/components/parameters/turn"},
            ],
            "responses": {
                "200": {
                    "description": "It did what was asked.",
                    "content": {"application/json": {"schema": {"$ref": "turn-host.json#/$defs/OrderAnswered"}}},
                },
                "default": {
                    "description": "It did not: a refusal, with the HTTP status of its class. A request that HTTP itself cannot read is answered with a status of the 4xx kind and no body, or not at all.",
                    "content": {"application/json": {"schema": {"$ref": "turn-host.json#/$defs/Refused"}}},
                },
            },
        }})
    );
    assert_eq!(under_the_attempts, ["turns.order"]);
    assert_eq!(
        api["components"]["parameters"]["turn"],
        json!({
            "name": "turn",
            "in": "path",
            "required": true,
            "description": "The turn, by its number on its card, as the attempt's claim gives it.",
            "schema": {"type": "string"},
        })
    );
}
