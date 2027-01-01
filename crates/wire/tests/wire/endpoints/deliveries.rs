// SPDX-License-Identifier: Apache-2.0
//! The endpoint of the forge's deliveries, as the contract of the API publishes it.

use firstorder_wire::endpoints::DELIVERY_LIMIT;
use serde_json::{Value, json};

use crate::contracts::{API, schema};

/// The endpoint that a forge sends its deliveries to is published as the one that no credential opens, with who alone calls it, the most that a body may hold, and no shape of that body, which is the forge's own.
///
/// Scenario: the endpoint `POST /v1/deliveries/{app}` of the committed contract is read whole, then the one parameter of its path, the document's own description, and the names of the endpoints that list no security.
///
/// Expected behavior:
/// - it is what this test writes out: its sentence with who alone calls it, an empty list of what secures it, its app, its body in the limit of a delivery's with no shape, and its answer and its refusal;
/// - `{app}` is a text that the caller has to give, whose description names `github`;
/// - it alone lists no security, and the document says that it is no organisation's.
#[test]
fn the_contract_holds_the_endpoint_that_no_token_opens() {
    let api = schema(API);
    let receive = &api["paths"]["/v1/deliveries/{app}"];
    let app = &api["components"]["parameters"]["app"];
    let open: Vec<&Value> = api["paths"]
        .as_object()
        .unwrap()
        .values()
        .flat_map(|methods| methods.as_object().unwrap().values())
        .filter(|operation| operation["security"] == json!([]))
        .map(|operation| &operation["operationId"])
        .collect();
    let document = api["info"]["description"].as_str().unwrap();

    assert_eq!(
        *receive,
        json!({"post": {
            "operationId": "deliveries.receive",
            "description": "Takes in what the forge tells of a pull, and answers what became of it: kept for the organisation whose installation of the forge's app it is of, or left, as its `outcome` says. The signature is of the body's bytes as they were sent, and nothing else of a delivery is read before it is found to be the forge's. A delivery that is sent again is kept once. A forge alone calls it: it signs what it sends with the secret of the app that the path names, and the endpoint asks no permission.",
            "security": [],
            "parameters": [{"$ref": "#/components/parameters/app"}],
            "requestBody": {
                "description": "The delivery, as its forge writes one, in 2097152 bytes at most: a longer body is refused before it is read whole.",
                "required": true,
                "content": {"application/json": {}},
            },
            "responses": {
                "200": {
                    "description": "It did what was asked.",
                    "content": {"application/json": {"schema": {"$ref": "deliveries.json#/$defs/ReceiveAnswered"}}},
                },
                "default": {
                    "description": "It did not: a refusal, with the HTTP status of its class. A request that HTTP itself cannot read is answered with a status of the 4xx kind and no body, or not at all.",
                    "content": {"application/json": {"schema": {"$ref": "deliveries.json#/$defs/Refused"}}},
                },
            },
        }})
    );
    assert_eq!(
        DELIVERY_LIMIT, 2_097_152,
        "say the new limit in the endpoint above"
    );
    assert_eq!(
        (&app["name"], &app["in"], &app["required"], &app["schema"]),
        (
            &json!("app"),
            &json!("path"),
            &json!(true),
            &json!({"type": "string"})
        )
    );
    assert!(
        app["description"].as_str().unwrap().contains("`github`"),
        "{app}"
    );
    assert_eq!(open, ["deliveries.receive"]);
    assert!(
        document.contains(
            "no credential opens one, which is no organisation's: a forge sends its deliveries there and signs each, and the program finds whose it is."
        ),
        "{document}"
    );
}
