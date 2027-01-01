// SPDX-License-Identifier: Apache-2.0
//! The reads of an organisation's boards, as the contract of the endpoints publishes them.

use serde_json::{Value, json};

use super::by_people_and_automations;
use crate::contracts::{API, schema};

/// The two reads of the boards are published as one that lists them a page at a time and one that names a board, each answered as the boards' own contract says, and each saying which permission an automation is asked in the place of the one that is listed.
///
/// Scenario: the endpoints `GET /v1/orgs/{org}/boards` and `GET /v1/orgs/{org}/boards/{board}` of the committed contract are read, with the parameter that names the board.
///
/// Expected behavior:
/// - each declares `board.read`, takes no body, is refused as the boards' contract states, and says that an automation is asked `board.manage` in its place;
/// - the first takes its organisation, `limit` and `after`, and answers a page; the second takes its organisation and the board, and answers it;
/// - the board is a part of the path, by its id, which must be given.
#[test]
fn the_contract_holds_the_two_reads_of_the_boards() {
    let api = schema(API);

    for (path, takes, answers) in [
        (
            "/v1/orgs/{org}/boards",
            vec!["org", "limit", "after-id"],
            "ListAnswered",
        ),
        (
            "/v1/orgs/{org}/boards/{board}",
            vec!["org", "board"],
            "ReadAnswered",
        ),
    ] {
        let read = &api["paths"][path]["get"];
        let shape = |status: &str| {
            &read["responses"][status]["content"]["application/json"]["schema"]["$ref"]
        };
        let taken: Vec<Value> = takes
            .iter()
            .map(|name| json!({"$ref": format!("#/components/parameters/{name}")}))
            .collect();
        let said = read["description"].as_str().unwrap();
        assert_eq!(read["parameters"], json!(taken), "{path}");
        assert_eq!(read["security"], by_people_and_automations(&["board.read"]));
        assert!(said.contains("automation") && said.contains("`board.manage`"));
        assert_eq!(read.get("requestBody"), None);
        assert_eq!(
            shape("200"),
            &json!(format!("boards.json#/$defs/{answers}"))
        );
        assert_eq!(shape("default"), "boards.json#/$defs/Refused");
    }
    let board = &api["components"]["parameters"]["board"];
    assert_eq!(
        (&board["name"], &board["in"], &board["required"]),
        (&json!("board"), &json!("path"), &json!(true))
    );
}
