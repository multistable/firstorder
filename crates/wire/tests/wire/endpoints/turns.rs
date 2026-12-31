// SPDX-License-Identifier: Apache-2.0
//! The endpoints of a turn host, as the contract of the API publishes them.

use serde_json::{Value, json};

use crate::contracts::{API, schema};

/// The read of its turn's card by a turn host is published under the scheme of an attempt's token, which no endpoint but a turn host's is, with what it answers.
///
/// Scenario: the endpoint `GET /v1/orgs/{org}/turns/{card}/{turn}/card` of the committed contract is read whole, with the parameter `turn`, and the names of the endpoints that are under the scheme of an attempt's token.
///
/// Expected behavior:
/// - it is what this test writes out: its sentence with who alone calls it, the attempt's scheme with no permission, its organisation, its card and its turn, no body, and its answer and its refusal, each of the turn host's contract;
/// - it and the two by which a turn host tells of its attempt are under the attempt's scheme, and no other is;
/// - the turn is a part of the path, by the number that its attempt's claim gives.
#[test]
fn the_contract_holds_the_read_of_a_turns_card_under_its_own_scheme() {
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
        api["paths"]["/v1/orgs/{org}/turns/{card}/{turn}/card"],
        json!({"get": {
            "operationId": "turns.card",
            "description": "Answers the card that the turn works on, as the turn may read it, with the people whom it names and the number of its last line, as often as it is asked while the attempt whose token the request shows is live. Private words for somebody else are left out. Every text is told without the characters that hide text, by the one list that the crate `hidden-text` holds: a character that shows nothing and is not on it is told as it stands. The title, the body, a comment and an ask, with what settled it, each stand beside a mark where the text held some as it was given; any other text has no mark. It keeps nothing. It is refused `not_live` once the program asked the attempt to go, or holds that its claim lapsed, or that it is gone. The attempt's turn host alone calls it, with the attempt's token, and it asks no permission.",
            "security": [{"attempt": []}],
            "parameters": [
                {"$ref": "#/components/parameters/org"},
                {"$ref": "#/components/parameters/card"},
                {"$ref": "#/components/parameters/turn"},
            ],
            "responses": {
                "200": {
                    "description": "It did what was asked.",
                    "content": {"application/json": {"schema": {"$ref": "turn-host.json#/$defs/CardAnswered"}}},
                },
                "default": {
                    "description": "It did not: a refusal, with the HTTP status of its class. A request that HTTP itself cannot read is answered with a status of the 4xx kind and no body, or not at all.",
                    "content": {"application/json": {"schema": {"$ref": "turn-host.json#/$defs/Refused"}}},
                },
            },
        }})
    );
    assert_eq!(
        under_the_attempts,
        ["turns.card", "turns.report", "turns.end"]
    );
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

/// The two endpoints by which a turn host tells of its attempt are published with what each takes and answers, by the attempt's token alone, and say what becomes of one that is sent again or late.
///
/// Scenario: the endpoints `report` and `end` of the turns, of the committed contract, are read: whole but for what each says and answers, and then those.
///
/// Expected behavior:
/// - each asks for the attempt's scheme with no permission, names its organisation, its card and its turn, and takes a body, whose description says its limit and names no runner's id;
/// - `report` takes `ReportCall` and answers `ReportAnswered`, and `end` takes `EndCall` and answers `EndAnswered`, each of the turn host's contract, and each is refused as it says;
/// - `report` says when it gives a token anew, and `end` that one sent again is answered the same; and each says that it is taken of an attempt that is not live.
#[test]
fn the_contract_holds_what_a_turn_host_tells_under_the_same_scheme() {
    let api = schema(API);
    let at = |act: &str| &api["paths"][format!("/v1/orgs/{{org}}/turns/{{card}}/{{turn}}/{act}")]["post"];
    let shape = |said: &Value| said["content"]["application/json"]["schema"]["$ref"].clone();

    for (act, takes, answers) in [
        ("report", "ReportCall", "ReportAnswered"),
        ("end", "EndCall", "EndAnswered"),
    ] {
        let told = at(act);
        assert_eq!(told["operationId"], format!("turns.{act}"));
        assert_eq!(told["security"], json!([{"attempt": []}]), "{act}");
        assert_eq!(
            told["parameters"],
            json!([
                {"$ref": "#/components/parameters/org"},
                {"$ref": "#/components/parameters/card"},
                {"$ref": "#/components/parameters/turn"},
            ]),
            "{act}"
        );
        assert_eq!(
            told["requestBody"]["description"],
            "What the call says, in 262144 bytes at most: a longer body is refused before it is read whole.",
            "{act}"
        );
        assert_eq!(
            [
                shape(&told["requestBody"]),
                shape(&told["responses"]["200"]),
                shape(&told["responses"]["default"]),
            ],
            [takes, answers, "Refused"].map(|name| json!(format!("turn-host.json#/$defs/{name}"))),
            "{act}"
        );
    }
    for (act, said) in [
        ("report", "does so too once the attempt is not live"),
        (
            "report",
            "While the attempt goes on, it gives a token anew once less than half of the life of the one that is shown is left.",
        ),
        ("end", "It is taken once the attempt is not live too."),
        (
            "end",
            "Sent again it is answered the same, and nothing more is kept.",
        ),
    ] {
        let does = at(act)["description"].as_str().unwrap();
        assert!(does.contains(said), "{does}");
    }
}
