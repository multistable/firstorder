// SPDX-License-Identifier: Apache-2.0
//! Why a card waits, as it is told, against `contracts/card-why.json`.

use firstorder_wire::flow::{CardWhy, StateCode, Station, WaitsOn};
use firstorder_wire::{Open, Sample};
use serde_json::{Value, json};

use crate::contracts::{CARD_WHY, admits, definition, schema};

/// Why a card waits is one object, whose words are those of the contract, and which leaves out what does not hold of the card.
///
/// Scenario: the three samples are written, checked against the object that the contract defines, and read again: a card that a tag of the policy holds, one that the program is late with, and one that is closed.
///
/// Expected behavior:
/// - each is admitted, and reads back as it was;
/// - the first is what this test writes out;
/// - the second holds no `policy`, and its `since` no `line`;
/// - the third holds no `station`, no `waits_on` and no `policy`.
#[test]
fn why_a_card_waits_leaves_out_what_does_not_hold_of_the_card() {
    let shape = definition(&schema(CARD_WHY), "CardWhy");
    let samples = CardWhy::samples();

    let written: Vec<Value> = samples
        .iter()
        .map(|why| serde_json::to_value(why).unwrap())
        .collect();

    for (why, written) in samples.iter().zip(&written) {
        assert!(admits(&shape, written), "{written}");
        assert_eq!(
            serde_json::from_value::<CardWhy>(written.clone()).unwrap(),
            *why
        );
    }
    let [held, late, closed] = written.as_slice() else {
        panic!("three samples: {written:?}");
    };
    assert_eq!(
        *held,
        json!({
            "station": "build",
            "code": "paused",
            "says": "Why this card waits, in one sentence.",
            "waits_on": "engineer",
            "policy": {"rule": "paused", "number": 1},
            "since": {"at": held["since"]["at"], "line": 12},
        })
    );
    assert_eq!((&late["code"], late.get("policy")), (&json!("late"), None));
    assert_eq!(late["since"].get("line"), None);
    assert_eq!(closed["code"], "closed");
    for absent in ["station", "waits_on", "policy"] {
        assert_eq!(closed.get(absent), None, "{closed}");
    }
}

/// A station, a state and a role that a newer program tells are kept as they came, so that an older client still shows the sentence beside them.
///
/// Scenario: a sample is written, and read with its station, its code and whom it waits on each replaced by a word that this program does not know.
///
/// Expected behavior:
/// - each is read as the word that came, and the contract admits the whole.
#[test]
fn a_word_that_a_newer_program_tells_is_kept_as_it_came() {
    let shape = definition(&schema(CARD_WHY), "CardWhy");
    let mut told = serde_json::to_value(CardWhy::samples().remove(0)).unwrap();
    told["station"] = json!("review");
    told["code"] = json!("spent");
    told["waits_on"] = json!("member");

    let why: CardWhy = serde_json::from_value(told.clone()).unwrap();

    assert!(admits(&shape, &told), "{told}");
    assert_eq!(why.station, Some(newer::<Station>("review")));
    assert_eq!(why.code, newer::<StateCode>("spent"));
    assert_eq!(why.waits_on, Some(newer::<WaitsOn>("member")));
}

/// Returns the word `word` of a set that a newer program added to, as a reader keeps it.
fn newer<T>(word: &str) -> Open<T> {
    Open::Unknown(json!(word))
}
