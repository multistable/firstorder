// SPDX-License-Identifier: Apache-2.0
//! The list of the asks that wait: what the contract publishes of it, and how a reader takes what waits that is of a sort that it does not know.

use firstorder_wire::board::{AsksPage, Waiting};
use firstorder_wire::{Open, Sample};
use serde_json::{Value, json};

use crate::contracts::{API, ASKS_PAGE, admits, definition, schema};

/// The list of the asks is published as a read of what waits for its caller, with the three names that its query may hold, none of which is a person's.
///
/// Scenario: the endpoint at `/v1/orgs/{org}/asks` of the committed contract is read, and each parameter of its query.
///
/// Expected behavior:
/// - the path holds `asks.list` alone, which declares `card.read`, takes its organisation, its card, its page's most and where it begins, and no body, and answers the page of the asks;
/// - each parameter is of the query, may be left out and goes by its name there; the card refers to a card's id, and where the page begins is a text as a page gives it;
/// - its description says that an ask on a board that the policy hides is listed as any other.
#[test]
fn the_contract_holds_the_list_of_the_asks() {
    let api = schema(API);
    let asks = &api["paths"]["/v1/orgs/{org}/asks"];
    let list = &asks["get"];
    let parameters = [
        ("asks-of-card", "card", "asks-page.json#/$defs/CardId"),
        ("limit", "limit", ""),
        ("after-ask", "after", ""),
    ];

    assert_eq!(asks.as_object().map(serde_json::Map::len), Some(1));
    assert_eq!(list["operationId"], "asks.list");
    assert_eq!(list["security"], json!([{"token": ["card.read"]}]));
    let taken: Vec<Value> = ["org"]
        .into_iter()
        .chain(parameters.map(|(key, ..)| key))
        .map(|key| json!({"$ref": format!("#/components/parameters/{key}")}))
        .collect();
    assert_eq!(list["parameters"], json!(taken));
    assert_eq!(list.get("requestBody"), None);
    assert_eq!(
        list["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "asks-page.json#/$defs/Answered"
    );
    let held = &api["components"]["parameters"];
    for (key, name, shape) in parameters {
        let one = &held[key];
        assert_eq!(
            (&one["name"], &one["in"], &one["required"]),
            (&json!(name), &json!("query"), &json!(false)),
            "{key}"
        );
        let refers = one["schema"]["$ref"].as_str().unwrap_or_default();
        assert_eq!(refers, shape, "{key}");
    }
    assert_eq!(held["after-ask"]["schema"], held["after-card"]["schema"]);
    let said = list["description"].as_str().unwrap();
    let hidden = "An ask on a board that the policy hides is listed as any other.";
    assert!(said.contains(hidden), "{said}");
}

/// What waits, of a sort that the program does not know, is kept as it came, so that a reader of today shows the rest of a newer server's page; and a malformed one is refused.
///
/// Scenario: the first sample ask is read as what waits, and then `{"budget": {"left": 3}}`, a sort that the program does not know, alone and in the place of the first thing of the first sample page, which is read and written again; then an ask that says no kind, no field, two fields, and a text.
///
/// Expected behavior:
/// - the page's definition of what waits admits the first two, the first read as the ask that it is and the second kept as unknown, and the page is written back as it was read;
/// - each malformed one is refused by the definition and by the type.
#[test]
fn what_waits_of_another_sort_is_kept_and_a_malformed_one_is_refused() {
    let published = definition(&schema(ASKS_PAGE), "Waiting");
    let read = |waiting: &Value| serde_json::from_value::<Open<Waiting>>(waiting.clone());
    let ask = Waiting::samples().remove(0);
    let known = json!(ask);
    let mut kindless = known.clone();
    kindless["ask"].as_object_mut().unwrap().remove("kind");
    let mut two = known.clone();
    two["budget"] = json!({"left": 3});
    let newer = json!({"budget": {"left": 3}});
    let mut page = json!(AsksPage::samples()[0]);
    page["items"][0] = newer.clone();

    assert!(admits(&published, &known), "{known}");
    assert_eq!(read(&known).unwrap(), Open::Known(ask));
    assert!(admits(&published, &newer), "{newer}");
    assert_eq!(read(&newer).unwrap(), Open::Unknown(newer));
    let kept: AsksPage = serde_json::from_value(page.clone()).unwrap();
    assert_eq!(json!(kept), page);
    for malformed in [kindless, json!({}), two, json!("ask")] {
        assert!(!admits(&published, &malformed), "{malformed}");
        assert!(read(&malformed).is_err(), "{malformed}");
    }
}
