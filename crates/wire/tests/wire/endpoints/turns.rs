// SPDX-License-Identifier: Apache-2.0
//! The endpoints of a turn host, as the contract of the API publishes them.

use firstorder_wire::board::Command;
use firstorder_wire::endpoints::{Endpoint, declared};
use serde_json::{Value, json};

use crate::contracts::{API, schema};

/// The read of its turn's card by a turn host is published under the scheme of an attempt's token, which no endpoint but a turn host's is, with what it answers.
///
/// Scenario: the endpoint `GET /v1/orgs/{org}/turns/{card}/{turn}/card` of the committed contract is read whole, with the parameters of its card and its turn, and the names of the endpoints that are under the scheme of an attempt's token.
///
/// Expected behavior:
/// - it is what this test writes out: its sentence with who alone calls it, the attempt's scheme with no permission, its organisation, its card and its turn, no body, and its answer and its refusal, each of the turn host's contract;
/// - it, the two by which a turn host tells of its attempt and those by which its turn sends each command are under the attempt's scheme, and no other is;
/// - the card is a part of the path, by its id alone, and so is the turn, by the number that its attempt's claim gives.
#[test]
fn the_contract_holds_the_read_of_a_turns_card_under_its_own_scheme() {
    let api = schema(API);
    let under_the_attempts: Vec<&str> = api["paths"]
        .as_object()
        .unwrap()
        .values()
        .flat_map(|methods| methods.as_object().unwrap().values())
        .filter(|operation| operation["security"][0].get("attempt").is_some())
        .map(|operation| operation["operationId"].as_str().unwrap())
        .collect();

    assert_eq!(
        api["paths"]["/v1/orgs/{org}/turns/{card}/{turn}/card"],
        json!({"get": {
            "operationId": "turns.card",
            "description": "Answers the card that the turn works on, as the turn may read it, with the people whom it names and the number of its last line, as often as it is asked while the attempt whose token the request shows is live. Private words for somebody else are left out. Every text is told without the characters that hide text, by the one list that the crate `hidden-text` holds: a character that shows nothing and is not on it is told as it stands. The title, the body, a comment, a consult's question and an ask, with what settled it, each stand beside a mark where the text held some as it was given; any other text has no mark. It keeps nothing. It is refused `not_live` once the program asked the attempt to go, or holds that its claim lapsed, or that it is gone. The attempt's turn host alone calls it, and it asks no permission.",
            "security": [{"attempt": []}],
            "parameters": [
                {"$ref": "#/components/parameters/org"},
                {"$ref": "#/components/parameters/turns-card"},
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
    let own = ["card", "report", "end"].into_iter();
    let acts = own.chain(Command::NAMES.iter().copied());
    assert_eq!(
        under_the_attempts,
        acts.map(|act| format!("turns.{act}")).collect::<Vec<_>>()
    );
    assert_eq!(
        [
            &api["components"]["parameters"]["turns-card"],
            &api["components"]["parameters"]["turn"]
        ],
        [
            &json!({
                "name": "card",
                "in": "path",
                "required": true,
                "description": "The card of the turn, by its id alone, as the attempt's claim gives it: its key names it in no path of a turn host's.",
                "schema": {"$ref": "work-order.json#/$defs/CardId"},
            }),
            &json!({
                "name": "turn",
                "in": "path",
                "required": true,
                "description": "The turn, by its number on its card, as the attempt's claim gives it.",
                "schema": {"type": "string", "pattern": "^[1-9][0-9]*$"},
            }),
        ]
    );
}

/// The commands that no kind of session declares, in the commands' order: a turn is always refused each.
const NEVER_A_TURNS: [&str; 15] = [
    "edit",
    "accept",
    "decline",
    "close",
    "reopen",
    "take",
    "hand-back",
    "assign",
    "set-owner",
    "pass",
    "pause",
    "resume",
    "answer",
    "confirm-shown",
    "waive",
];

/// A command that a turn sends is published as the same command to a card is, but for whose token it takes, whose card it is sent to and what judges it, so that whoever writes a client of a turn's learns nothing anew.
///
/// Scenario: each command of the committed contract is read as a turn sends it, beside the same command as it is sent to a card, and what the row of that one says it does.
///
/// Expected behavior:
/// - each is under the attempt's scheme, with no permission, and takes the turn, and the turn's card by its id, beside what the other takes; `create` takes that card too;
/// - each takes the other's body, and answers what the other does;
/// - each says what the other does, and nothing of who sends that one, and then that the attempt's turn host alone calls it, and that it is judged as the same command to a card is;
/// - the fifteen that no kind of session declares say last that a turn is always refused them, and no other says so; `consult` says last that a build's turn alone sends it, and `handover` that an investigation's alone does: a build may split, check and prove, and consult, an investigation may create, and hand over, and both may send the rest.
#[test]
fn the_contract_holds_each_command_of_a_turn_as_the_cards_own() {
    let api = schema(API);

    for act in Command::NAMES {
        let sent = &api["paths"]
            [format!("/v1/orgs/{{org}}/turns/{{card}}/{{turn}}/commands/{act}")]["post"];
        let to_a_card = match *act {
            "create" => &api["paths"]["/v1/orgs/{org}/cards"]["post"],
            act => &api["paths"][format!("/v1/orgs/{{org}}/cards/{{card}}/{act}")]["post"],
        };
        let mut names: Vec<&str> = to_a_card["parameters"]
            .as_array()
            .unwrap()
            .iter()
            .map(|parameter| parameter["$ref"].as_str().unwrap())
            .filter(|name| !name.ends_with("/card"))
            .collect();
        names.splice(
            1..1,
            [
                "#/components/parameters/turns-card",
                "#/components/parameters/turn",
            ],
        );
        let taken: Vec<Value> = names.iter().map(|name| json!({ "$ref": name })).collect();

        assert_eq!(sent["operationId"], format!("turns.{act}"));
        assert_eq!(sent["security"], json!([{"attempt": []}]), "{act}");
        assert_eq!(sent["parameters"], json!(taken), "{act}");
        assert_eq!(sent["requestBody"], to_a_card["requestBody"], "{act}");
        assert_eq!(sent["responses"], to_a_card["responses"], "{act}");
        let of_a_card = |row: &&Endpoint| row.collection == "cards" && row.act == *act;
        let says = declared().find(of_a_card).unwrap().says;
        let who = match *act {
            "consult" => {
                " A build's turn alone sends it: an investigation's is refused it each time, `not_yours`."
            }
            "handover" => {
                " An investigation's turn alone sends it: a build's is refused it each time, `not_yours`."
            }
            act if NEVER_A_TURNS.contains(&act) => {
                " A turn is always refused it: no kind of session declares that its turns may send it."
            }
            _ => "",
        };
        assert_eq!(
            sent["description"],
            format!(
                "{says} The attempt's turn host alone calls it, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card.{who}"
            ),
            "{act}"
        );
    }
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
                {"$ref": "#/components/parameters/turns-card"},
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
