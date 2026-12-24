// SPDX-License-Identifier: Apache-2.0
//! A pool's four calls against `contracts/pool-runner.json`: what each takes and answers goes through its definition and back as it was; every message about an attempt names its card, its turn and its attempt; and the answer to retire says true alone.

use std::fmt::Debug;

use firstorder_wire::Sample;
use firstorder_wire::board::CardId;
use firstorder_wire::flow::{
    AttemptNumber, AttemptRef, Claim, Claimed, Done, Register, Retire, Return, Returned, TurnNumber,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::contracts::{POOL_RUNNER, admits, definition, schema};

/// Returns, for each sample of `T`, whether the definition `name` of the pool's calls admits it as written, and whether it reads back as it was.
fn through<T>(name: &str) -> Vec<(bool, bool)>
where
    T: Sample + Serialize + DeserializeOwned + PartialEq + Debug,
{
    let defined = definition(&schema(POOL_RUNNER), name);
    T::samples()
        .iter()
        .map(|sample| {
            let value = serde_json::to_value(sample).unwrap();
            let back = serde_json::from_value::<T>(value.clone()).unwrap();
            (admits(&defined, &value), back == *sample)
        })
        .collect()
}

/// What each of a pool's calls takes and answers goes through its definition and back as it was.
///
/// Scenario: each sample of what `register`, `claim`, `return` and `retire` take, and of what they answer, is written, held to the definition of its type, and read back.
///
/// Expected behavior:
/// - each definition admits each of its samples, and each reads back as it was: a `claim` that lists one Job and one that could not read them; an answer that hands two claims, stops one attempt and finds one lapsed, one that hands nothing, and one that tells its caller to retire; and a `return` taken and one that tells its caller to retire.
#[test]
fn what_each_call_takes_and_answers_goes_through_its_definition_and_back() {
    let both = (true, true);

    assert_eq!(through::<Register>("Register"), [both]);
    assert_eq!(through::<Claim>("Claim"), [both, both]);
    assert_eq!(through::<Return>("Return"), [both]);
    assert_eq!(through::<Retire>("Retire"), [both]);
    assert_eq!(through::<Done>("Done"), [both]);
    assert_eq!(through::<Claimed>("Claimed"), [both, both, both]);
    assert_eq!(through::<Returned>("Returned"), [both, both]);
}

/// Every message of a pool's calls that names an attempt names its card, its turn and its attempt, so that two cards whose turns bear the same numbers are never taken for one another.
///
/// Scenario: each definition of the pool's calls that has a field `attempt` is asked which of `card`, `turn` and `attempt` it requires; then two attempts of two cards, at the same turn and attempt, are written and read back.
///
/// Expected behavior:
/// - an attempt's reference, what `return` takes, a claim handed out and a work order each require all three; an earlier attempt, which a work order names within its own card, requires its turn and its attempt alone, and no other definition has the field;
/// - the two attempts write two values, which read back as the two that were written.
#[test]
fn every_message_about_an_attempt_names_its_card_its_turn_and_its_attempt() {
    let root = schema(POOL_RUNNER);
    let named: Vec<(&str, Vec<&str>)> = root["$defs"]
        .as_object()
        .unwrap()
        .iter()
        .filter(|(_, defined)| defined["properties"].get("attempt").is_some())
        .map(|(name, defined)| {
            let required = defined["required"].as_array().unwrap();
            let held = ["card", "turn", "attempt"]
                .into_iter()
                .filter(|field| required.contains(&json!(field)))
                .collect();
            (name.as_str(), held)
        })
        .collect();
    let all = vec!["card", "turn", "attempt"];
    let of = |card: &str| AttemptRef {
        card: card.parse::<CardId>().unwrap(),
        turn: TurnNumber::FIRST,
        attempt: AttemptNumber::FIRST,
    };
    let two = [
        of("00000000-0000-0000-0000-000000000001"),
        of("00000000-0000-0000-0000-000000000002"),
    ];
    let written: Vec<Value> = two
        .iter()
        .map(|attempt| serde_json::to_value(attempt).unwrap())
        .collect();

    assert_eq!(
        named,
        [
            ("AttemptRef", all.clone()),
            ("Return", all.clone()),
            ("HandedClaim", all.clone()),
            ("WorkOrder", all),
            ("EarlierAttempt", vec!["turn", "attempt"]),
        ]
    );
    assert_ne!(written[0], written[1]);
    assert_eq!(
        written
            .into_iter()
            .map(|value| serde_json::from_value::<AttemptRef>(value).unwrap())
            .collect::<Vec<_>>(),
        two
    );
}

/// The answer that tells a runner (of a pool) to retire says true alone, and is never read from false.
///
/// Scenario: `{"retire": true}` and `{"retire": false}` are read as what `claim` and `return` answer, and held to their definitions.
///
/// Expected behavior:
/// - true reads as the answer to retire, for both;
/// - false is admitted by neither definition, and neither answer reads it as the answer to retire.
#[test]
fn the_answer_to_retire_says_true_alone() {
    let root = schema(POOL_RUNNER);
    let retire = json!({"retire": true});
    let not = json!({"retire": false});

    assert_eq!(
        serde_json::from_value::<Claimed>(retire.clone()).unwrap(),
        Claimed::samples()[2]
    );
    assert_eq!(
        serde_json::from_value::<Returned>(retire).unwrap(),
        Returned::samples()[0]
    );
    assert!(!admits(&definition(&root, "Claimed"), &not));
    assert!(!admits(&definition(&root, "Returned"), &not));
    assert!(!matches!(
        serde_json::from_value::<Claimed>(not.clone()),
        Ok(Claimed::NotActive(_))
    ));
    assert!(!matches!(
        serde_json::from_value::<Returned>(not),
        Ok(Returned::NotActive(_))
    ));
}
