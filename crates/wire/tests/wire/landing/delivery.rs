// SPDX-License-Identifier: Apache-2.0
//! The body of an arrival that keeps a delivery (of the forge) against `contracts/delivery-arrival.json`, and the name of a delivery's event.

use firstorder_wire::landing::{DeliveryArrival, EventName};
use firstorder_wire::{Code, Sample};
use serde_json::{Value, json};

use crate::contracts::{DELIVERY_ARRIVAL, admits, schema};

/// Returns whether the contract admits `body`, and whether the type reads it.
fn taken(body: &Value) -> (bool, bool) {
    (
        admits(&schema(DELIVERY_ARRIVAL), body),
        serde_json::from_value::<DeliveryArrival>(body.clone()).is_ok(),
    )
}

/// A delivery's arrival holds the name of its event and its body as one text, character by character, whatever the text is.
///
/// Scenario: the sample is written; then a body with two spaces, a line feed, a quotation mark, a letter outside ASCII and a NUL character in it, and one that is empty, are each written as an arrival holds it, held to the contract and read back.
///
/// Expected behavior:
/// - the sample's text names the event `pull_request`, and holds the body as a text in a text;
/// - the contract admits each of the three, and each reads back as it was.
#[test]
fn a_deliverys_arrival_holds_its_event_and_its_body_as_it_came() {
    let sample = DeliveryArrival::samples().remove(0);
    let holding = |body: &str| DeliveryArrival {
        body: body.to_owned(),
        ..sample.clone()
    };

    assert_eq!(
        serde_json::to_string(&sample).unwrap(),
        r#"{"event":"pull_request","body":"{\"action\":\"opened\"}"}"#
    );
    for whole in [
        sample.clone(),
        holding("{ \"a\":\n  \"\u{e9}\0\" }"),
        holding(""),
    ] {
        let text = serde_json::to_string(&whole).unwrap();

        assert!(admits(
            &schema(DELIVERY_ARRIVAL),
            &serde_json::from_str(&text).unwrap()
        ));
        assert_eq!(
            serde_json::from_str::<DeliveryArrival>(&text).unwrap(),
            whole
        );
    }
}

/// An arrival that lacks its event or its body, or whose event is the empty text, is no delivery's, by its contract and by its type alike, and one that a newer program gave another field is.
///
/// Scenario: the sample's text is given with its event left out, with its body left out, with an empty event, with a body that is an object and no text, and with a field that no program here knows.
///
/// Expected behavior:
/// - the contract and the type refuse each of the first four;
/// - both take the last.
#[test]
fn a_deliverys_arrival_lacks_neither_its_event_nor_its_body() {
    let refused = [
        json!({"body": "{}"}),
        json!({"event": "push"}),
        json!({"event": "", "body": "{}"}),
        json!({"event": "push", "body": {}}),
    ];

    for body in refused {
        assert_eq!(taken(&body), (false, false), "{body}");
    }
    let newer = json!({"event": "push", "body": "{}", "later": {"a": 1}});
    assert_eq!(taken(&newer), (true, true));
}

/// The name of a delivery's event is any text but the empty one, kept as it is written.
///
/// Scenario: an event's name is read from the empty text, and from a text that the program knows nothing of, with a capital and a space in it.
///
/// Expected behavior:
/// - the empty text is refused with `bad_ref`;
/// - the other is read, and is given back character by character.
#[test]
fn the_name_of_a_deliverys_event_is_any_text_but_the_empty_one() {
    let text = "An invented_text";

    assert_eq!("".parse::<EventName>().unwrap_err().code(), Code::BadRef);
    assert_eq!(text.parse::<EventName>().unwrap().as_str(), text);
}
