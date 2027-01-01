// SPDX-License-Identifier: Apache-2.0
//! The list of the cards: how its query names a holder, and what the contract publishes of it.

use firstorder_wire::board::{ActorId, Holder};
use firstorder_wire::endpoints::{holder, written_holder};
use serde_json::{Value, json};

use super::by_people_and_automations;
use crate::contracts::{API, schema};

/// A holder is read from a query as it is written there, so that what writes a query and what reads it hold one form of each.
///
/// Scenario: the program, no one and the person numbered 4 are each written and read back; and a word of another case, the case's name of a person alone, an id in capitals and an empty text are read.
///
/// Expected behavior:
/// - they are written `program`, `no_one` and the person's id, and each is read back as it was;
/// - of the rest, the id in capitals alone is read, as the same person.
#[test]
fn a_holder_is_read_from_a_query_as_it_is_written_there() {
    let actor = ActorId::numbered(4);
    let holders = [Holder::Program, Holder::NoOne, Holder::Person { actor }];
    let id = actor.to_string();

    let written = holders.map(written_holder);

    assert_eq!(written, ["program", "no_one", id.as_str()]);
    assert_eq!(
        written.each_ref().map(|text| holder(text)),
        holders.map(Some)
    );
    assert_eq!(
        ["Program", "person", "", id.to_uppercase().as_str()].map(holder),
        [None, None, None, Some(Holder::Person { actor })]
    );
}

/// The list of the cards is published beside the create, at the one path that they share, with each name that its query may hold.
///
/// Scenario: the two endpoints at `/v1/orgs/{org}/cards` of the committed contract are read, and each parameter of the query of the one that lists.
///
/// Expected behavior:
/// - the path holds `cards.list` and `cards.create`, each under its own method;
/// - the list declares `card.read`, takes its organisation, its six narrowings, its page's most and where it begins, and no body, and answers the page of the cards;
/// - each parameter is of the query, may be left out, goes by its name there, and refers to the shape of its value, but a holder, the most that a page holds, and where it begins, which is a text as a page gives it.
#[test]
fn the_contract_holds_the_list_of_the_cards_beside_the_create() {
    let api = schema(API);
    let cards = &api["paths"]["/v1/orgs/{org}/cards"];
    let list = &cards["get"];
    let parameters = [
        ("of-board", "board", "cards-page.json#/$defs/BoardId"),
        ("of-role", "role", "commands.json#/$defs/Role"),
        ("of-owner", "owner", "cards-page.json#/$defs/ActorId"),
        ("of-holder", "holder", ""),
        ("of-tag", "tag", "cards-page.json#/$defs/TagId"),
        ("of-type", "type", "cards-page.json#/$defs/CardType"),
        ("limit", "limit", ""),
        ("after-card", "after", ""),
    ];

    assert_eq!(
        [&list["operationId"], &cards["post"]["operationId"]],
        ["cards.list", "cards.create"]
    );
    assert_eq!(list["security"], by_people_and_automations(&["card.read"]));
    let taken: Vec<Value> = ["org"]
        .into_iter()
        .chain(parameters.map(|(key, ..)| key))
        .map(|key| json!({"$ref": format!("#/components/parameters/{key}")}))
        .collect();
    assert_eq!(list["parameters"], json!(taken));
    assert_eq!(list.get("requestBody"), None);
    assert_eq!(
        list["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "cards-page.json#/$defs/Answered"
    );
    for (key, name, shape) in parameters {
        let one = &api["components"]["parameters"][key];
        assert_eq!(
            (&one["name"], &one["in"], &one["required"]),
            (&json!(name), &json!("query"), &json!(false)),
            "{key}"
        );
        let refers = one["schema"]["$ref"].as_str().unwrap_or_default();
        assert_eq!(refers, shape, "{key}");
    }
}
