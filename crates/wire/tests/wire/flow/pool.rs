// SPDX-License-Identifier: Apache-2.0
//! The four calls of a pool against `contracts/pool-runner.json`: what each takes and answers goes through its definition and back as it was; an order that cannot be read, or whose signature cannot, costs its own claim alone; every message about an attempt names its card, its turn and its attempt; and each type reads only what its definition admits.

use std::fmt::Debug;

use firstorder_wire::board::CardId;
use firstorder_wire::flow::{
    Acknowledged, AttemptNumber, AttemptRef, AttemptToken, ClaimAnswer, ClaimCall, Claims,
    RegisterCall, RetireCall, ReturnAnswer, ReturnCall, TurnNumber, WhyNeverStarted, WorkOrder,
};
use firstorder_wire::{Code, Envelope, Open, Refusal, Sample};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::contracts::{POOL_RUNNER, WORK_ORDER, admits, definition, schema};

/// Returns, for each sample of `T`, whether the definition `name` of the pool's calls admits it as written, and whether it reads back as it was.
fn through<T>(name: &str) -> Vec<(bool, bool)>
where
    T: Sample + Serialize + DeserializeOwned + PartialEq + Debug,
{
    through_of::<T>(POOL_RUNNER, name)
}

/// Returns, for each sample of `T`, whether the definition `name` of `contract` admits it as written, and whether it reads back as it was.
pub(super) fn through_of<T>(contract: &str, name: &str) -> Vec<(bool, bool)>
where
    T: Sample + Serialize + DeserializeOwned + PartialEq + Debug,
{
    let defined = definition(&schema(contract), name);
    T::samples()
        .iter()
        .map(|sample| {
            let value = serde_json::to_value(sample).unwrap();
            let back = serde_json::from_value::<T>(value.clone()).unwrap();
            (admits(&defined, &value), back == *sample)
        })
        .collect()
}

/// Returns the answer that hands two claims, stops one attempt and finds one lapsed, as JSON writes it, with the first claim's work order changed by `change`.
fn with_first_order(change: impl FnOnce(&mut Value)) -> Value {
    let mut answer = serde_json::to_value(&ClaimAnswer::samples()[0]).unwrap();
    change(&mut answer["claims"][0]["work_order"]);
    answer
}

/// Returns the attempt of the card numbered `card`, at the first attempt of its first turn.
fn first_of(card: u128) -> AttemptRef {
    AttemptRef {
        card: CardId::numbered(card),
        turn: TurnNumber::FIRST,
        attempt: AttemptNumber::FIRST,
    }
}

/// Returns what the answer `value` hands, where its caller is active.
fn handed(value: Value) -> Claims {
    match serde_json::from_value::<ClaimAnswer>(value).unwrap() {
        ClaimAnswer::Claims(claims) => claims,
        ClaimAnswer::NotActive(answer) => panic!("{answer:?}"),
    }
}

/// What `claim` takes and answers goes through its definition and back as it was.
///
/// Scenario: each sample of what `claim` takes and of what it answers is written, held to the definition of its type, and read back.
///
/// Expected behavior:
/// - each definition admits each of its samples, and each reads back as it was: a call that lists one attempt and one that could not read them all; an answer that hands two claims, stops one attempt and finds one lapsed, one that hands nothing, and one that tells its caller to retire.
#[test]
fn what_a_claim_takes_and_answers_goes_through_its_definition_and_back() {
    let both = (true, true);

    assert_eq!(through::<ClaimCall>("ClaimCall"), [both, both]);
    assert_eq!(through::<ClaimAnswer>("ClaimAnswer"), [both, both, both]);
}

/// What `register`, `return` and `retire` take and answer goes through its definition and back as it was.
///
/// Scenario: each sample of what the three take, and of the two answers that they are given, is written, held to the definition of its type, and read back; and the four returns are asked how they say that their attempt was lost.
///
/// Expected behavior:
/// - each definition admits each of its samples, and each reads back as it was: one `register`, one `retire`, one return for each of the four ways, the answer that a call was taken, and, of a return, that one and the one that tells its caller to retire;
/// - the four ways are written `never_started`, `crashed`, `preempted` and `unreachable`.
#[test]
fn what_the_other_calls_take_and_answer_goes_through_its_definition_and_back() {
    let both = (true, true);

    assert_eq!(through::<RegisterCall>("RegisterCall"), [both]);
    assert_eq!(through::<ReturnCall>("ReturnCall"), [both; 4]);
    assert_eq!(through::<RetireCall>("RetireCall"), [both]);
    assert_eq!(through::<Acknowledged>("Acknowledged"), [both]);
    assert_eq!(through::<ReturnAnswer>("ReturnAnswer"), [both; 2]);
    let ways: Vec<Value> = ReturnCall::samples()
        .iter()
        .map(|call| serde_json::to_value(call.how).unwrap())
        .collect();
    assert_eq!(
        ways,
        ["never_started", "crashed", "preempted", "unreachable"]
    );
}

/// Returns, for each sample of an answer `T`, whether the definition `name` of the pool's contract admits it in the envelope that an endpoint writes, and whether it admits it bare.
fn enveloped<T: Sample + Serialize>(name: &str) -> Vec<(bool, bool)> {
    enveloped_of::<T>(POOL_RUNNER, name)
}

/// Returns, for each sample of an answer `T`, whether the definition `name` of `contract` admits it in the envelope that an endpoint writes, and whether it admits it bare.
pub(super) fn enveloped_of<T: Sample + Serialize>(contract: &str, name: &str) -> Vec<(bool, bool)> {
    let defined = definition(&schema(contract), name);
    T::samples()
        .into_iter()
        .map(|sample| {
            let bare = serde_json::to_value(&sample).unwrap();
            let answered = Envelope::answered("POST /claim", sample, Vec::new());
            let whole = serde_json::to_value(answered).unwrap();
            (admits(&defined, &whole), admits(&defined, &bare))
        })
        .collect()
}

/// The whole answer of each call goes through the definition named for the call, and a refusal of any through the one of a refusal.
///
/// Scenario: each sample of what the four calls answer is written in the envelope that an endpoint writes, and bare, and held to the definition of its call's whole answer; then the refusal of a pool that is not there is held to the definition of a refusal, and to that of an answer.
///
/// Expected behavior:
/// - each definition admits each of its answers in the envelope, and none bare;
/// - the refusal is admitted by the definition `Refused`, and not by `ClaimAnswered`.
#[test]
fn each_calls_whole_answer_and_its_refusal_go_through_their_definitions() {
    let whole = (true, false);
    let refusal = Refusal::new(Code::NoPool, "No pool has this id.");
    let refused =
        Envelope::<ClaimAnswer>::refused("POST /claim", refusal, "Read the file.", Vec::new());
    let refused = serde_json::to_value(refused).unwrap();

    assert_eq!(enveloped::<Acknowledged>("RegisterAnswered"), [whole]);
    assert_eq!(enveloped::<ClaimAnswer>("ClaimAnswered"), [whole; 3]);
    assert_eq!(enveloped::<ReturnAnswer>("ReturnAnswered"), [whole; 2]);
    assert_eq!(enveloped::<Acknowledged>("RetireAnswered"), [whole]);
    assert_eq!(
        ["Refused", "ClaimAnswered"]
            .map(|name| admits(&definition(&schema(POOL_RUNNER), name), &refused)),
        [true, false]
    );
}

/// The answer that a call was taken is never read from one that says `retire`, and an answer that holds what its reader does not know is read all the same.
///
/// Scenario: an answer that holds nothing, one that holds a field that no reader knows, and three that hold `retire`, true, false and null, are each held to the definition of the answer that a call was taken, and read as it; and then as what `return` answers.
///
/// Expected behavior:
/// - the first two are admitted by both definitions, and read as taken by both types;
/// - none of the three that hold `retire` is admitted, or read, as the answer that a call was taken;
/// - as what `return` answers, the one that is true is admitted and reads as the answer to retire, and the other two are neither admitted nor read.
#[test]
fn an_answer_that_says_retire_is_never_taken_for_an_acknowledgement() {
    let [taken, returned] =
        ["Acknowledged", "ReturnAnswer"].map(|name| definition(&schema(POOL_RUNNER), name));
    let read = |value: &Value| serde_json::from_value::<Acknowledged>(value.clone()).ok();
    let read_returned = |value: &Value| serde_json::from_value::<ReturnAnswer>(value.clone()).ok();

    for value in [json!({}), json!({"later": 1})] {
        assert!(
            admits(&taken, &value) && admits(&returned, &value),
            "{value}"
        );
        assert_eq!(read(&value), Some(Acknowledged::default()), "{value}");
        assert_eq!(
            read_returned(&value),
            Some(ReturnAnswer::samples()[0]),
            "{value}"
        );
    }
    for retire in [json!(true), json!(false), json!(null)] {
        let value = json!({"retire": retire});
        let to_retire = (retire == json!(true)).then(|| ReturnAnswer::samples()[1]);

        assert!(!admits(&taken, &value), "{value}");
        assert_eq!(read(&value), None, "{value}");
        assert_eq!(admits(&returned, &value), to_retire.is_some(), "{value}");
        assert_eq!(read_returned(&value), to_retire, "{value}");
    }
}

/// A work order that its reader cannot read costs its own claim alone: the attempts to remove and the other claims of the same answer are read all the same.
///
/// Scenario: the answer that hands two claims, stops card 2's attempt and finds card 3's lapsed is read three times: with its first claim's work order at the shape 2, with a session that starts by `restore`, and as an object that holds nothing.
///
/// Expected behavior:
/// - each time, the definition admits the answer, and it reads;
/// - the first order does not read, and the second reads as the second sample work order;
/// - the stopped and the lapsed are card 2's and card 3's.
#[test]
fn an_order_that_cannot_be_read_costs_its_own_claim_alone() {
    let defined = definition(&schema(POOL_RUNNER), "ClaimAnswer");
    let answers = [
        ("shape 2", with_first_order(|order| order["v"] = json!(2))),
        (
            "restore",
            with_first_order(|order| order["session"]["start"] = json!("restore")),
        ),
        ("nothing", with_first_order(|order| *order = json!({}))),
    ];

    for (named, value) in answers {
        assert!(admits(&defined, &value), "{named}");
        let claims = handed(value);

        assert!(claims.claims[0].work_order.read().is_err(), "{named}");
        assert_eq!(
            claims.claims[1].work_order.read().unwrap(),
            WorkOrder::samples()[1],
            "{named}"
        );
        assert_eq!(claims.stopped, [first_of(2)], "{named}");
        assert_eq!(claims.lapsed, [first_of(3)], "{named}");
    }
}

/// A signed order whose signature is written as none is costs its own claim alone, and a claim that comes with no signed order is one of an order that nobody signed.
///
/// Scenario: the answer that hands two claims, the first signed and the second not, is read twice: with a signature that is no signature, and with an empty key's id.
///
/// Expected behavior:
/// - each time, the definition admits the answer, and it reads; the first claim's signed order names no key and no signature, and holds its text;
/// - the second claim has no signed order, its work order reads, and it is written with none.
#[test]
fn a_signature_that_cannot_be_read_costs_its_own_claim_alone() {
    let defined = definition(&schema(POOL_RUNNER), "ClaimAnswer");

    for (field, odd) in [("signature", "none of ours"), ("key", "")] {
        let mut value = serde_json::to_value(&ClaimAnswer::samples()[0]).unwrap();
        value["claims"][0]["signed_order"][field] = json!(odd);
        assert!(admits(&defined, &value), "{field}");
        assert_eq!(value["claims"][1].get("signed_order"), None, "{field}");

        let claims = handed(value).claims;

        let signed = claims[0].signed_order.as_ref().unwrap();
        assert_eq!(signed.signed_by(), None, "{field}");
        assert_eq!(
            serde_json::from_str::<WorkOrder>(&signed.text).unwrap(),
            WorkOrder::samples()[0],
            "{field}"
        );
        assert_eq!(claims[1].signed_order, None, "{field}");
        assert!(claims[1].work_order.read().is_ok(), "{field}");
    }
}

/// A return says why its attempt never started by a code, one that a newer runner (of a pool) says is kept as it came, and one that says none is read all the same.
///
/// Scenario: the return of an attempt that never started, whose last time had passed, is written; its reason is changed to one that no reader knows, and then is left out.
///
/// Expected behavior:
/// - the reason is written `too_late`;
/// - the definition admits each, and they read as that reason, as the unknown one, kept, and as none.
#[test]
fn a_return_says_why_its_attempt_never_started() {
    let defined = definition(&schema(POOL_RUNNER), "ReturnCall");
    let known = serde_json::to_value(&ReturnCall::samples()[0]).unwrap();
    let (mut newer, mut none) = (known.clone(), known.clone());
    newer["why"] = json!("no_room");
    none.as_object_mut().unwrap().remove("why");

    assert_eq!(known["why"], json!("too_late"));
    for (value, why) in [
        (known, Some(Open::Known(WhyNeverStarted::TooLate))),
        (newer, Some(Open::Unknown(json!("no_room")))),
        (none, None),
    ] {
        assert!(admits(&defined, &value), "{value}");
        let read: ReturnCall = serde_json::from_value(value).unwrap();
        assert_eq!(read.why, why);
    }
}

/// A work order is handed on as it came, with what its reader does not know.
///
/// Scenario: the first claim's work order gains a field that this program does not know, and the answer is read and its order written again.
///
/// Expected behavior:
/// - the order reads as the first sample work order, which has no such field;
/// - written again, it is the text that came, field for field and in the same order.
#[test]
fn an_order_is_handed_on_as_it_came_with_what_its_reader_does_not_know() {
    let value = with_first_order(|order| order["later"] = json!({"b": 1, "a": [2]}));
    let came = value["claims"][0]["work_order"].to_string();

    let claims = handed(value);
    let order = &claims.claims[0].work_order;

    assert_eq!(order.read().unwrap(), WorkOrder::samples()[0]);
    assert_eq!(serde_json::to_string(order).unwrap(), came);
    assert!(came.ends_with(r#","later":{"b":1,"a":[2]}}"#), "{came}");
}

/// Returns the definitions of `root`, and `root` itself where it is one, each with its name, that have a field `attempt`, and of `card`, `turn` and `attempt` those that each requires.
fn naming(root: &Value) -> Vec<(String, Vec<&'static str>)> {
    let own = [(root["title"].as_str().unwrap(), root)];
    let defined = root["$defs"].as_object().unwrap().iter();
    own.into_iter()
        .chain(defined.map(|(name, defined)| (name.as_str(), defined)))
        .filter(|(_, defined)| defined["properties"].get("attempt").is_some())
        .map(|(name, defined)| {
            let required = defined["required"].as_array().unwrap();
            let held = ["card", "turn", "attempt"]
                .into_iter()
                .filter(|field| required.contains(&json!(field)))
                .collect();
            (name.to_owned(), held)
        })
        .collect()
}

/// Returns where, at or below `node`, which stands at `path`, a schema refers to the definition `name`.
fn referring(node: &Value, name: &str, path: &str) -> Vec<String> {
    let below: Vec<String> = match node {
        Value::Object(fields) => fields
            .iter()
            .flat_map(|(field, inner)| referring(inner, name, &format!("{path}/{field}")))
            .collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .flat_map(|(at, inner)| referring(inner, name, &format!("{path}/{at}")))
            .collect(),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => Vec::new(),
    };
    (node["$ref"] == format!("#/$defs/{name}"))
        .then(|| path.to_owned())
        .into_iter()
        .chain(below)
        .collect()
}

/// Every message about an attempt names its card, its turn and its attempt, so that two cards whose turns bear the same numbers are never taken for one another.
///
/// Scenario: each definition of the pool's calls and of a work order that has a field `attempt` is asked which of `card`, `turn` and `attempt` it requires, and where each refers to an earlier attempt, which names no card; then the first attempts of two cards' first turns are written.
///
/// Expected behavior:
/// - an attempt's reference, a claim handed out, a return and a work order each require all three; an earlier attempt requires its turn and its attempt alone, and no other definition has the field;
/// - an earlier attempt is referred to only by a work order's session, whose card is the order's, and by nothing of the pool's calls;
/// - the two attempts are written as two values.
#[test]
fn every_message_about_an_attempt_names_its_card_its_turn_and_its_attempt() {
    let (calls, order) = (schema(POOL_RUNNER), schema(WORK_ORDER));
    let all = vec!["card", "turn", "attempt"];
    let written = [first_of(1), first_of(2)].map(|attempt| serde_json::to_value(attempt).unwrap());

    assert_eq!(
        naming(&calls),
        [
            ("AttemptRef".to_owned(), all.clone()),
            ("HandedClaim".to_owned(), all.clone()),
            ("ReturnCall".to_owned(), all.clone()),
        ]
    );
    assert_eq!(
        naming(&order),
        [
            ("WorkOrder".to_owned(), all),
            ("EarlierAttempt".to_owned(), vec!["turn", "attempt"]),
        ]
    );
    assert_eq!(
        referring(&calls, "EarlierAttempt", ""),
        Vec::<String>::new()
    );
    assert_eq!(
        referring(&order, "EarlierAttempt", ""),
        ["/$defs/OrderSession/properties/from"]
    );
    assert_ne!(written[0], written[1]);
}

/// The answer that tells a runner (of a pool) to retire says true alone.
///
/// Scenario: an answer whose `retire` is true, false and `"yes"`, and one that holds nothing, are each read and held to the definition.
///
/// Expected behavior:
/// - true is admitted, and reads as the answer to retire;
/// - each other is admitted by neither the definition nor the type.
#[test]
fn the_answer_to_retire_says_true_alone() {
    let defined = definition(&schema(POOL_RUNNER), "ClaimAnswer");
    let retire = json!({"retire": true});

    assert!(admits(&defined, &retire));
    assert_eq!(
        serde_json::from_value::<ClaimAnswer>(retire).unwrap(),
        ClaimAnswer::samples()[2]
    );
    for value in [
        json!({"retire": false}),
        json!({"retire": "yes"}),
        json!({}),
    ] {
        assert!(!admits(&defined, &value), "{value}");
        assert!(
            serde_json::from_value::<ClaimAnswer>(value.clone()).is_err(),
            "{value}"
        );
    }
}

/// An attempt token is any text but the empty one, and is never printed.
///
/// Scenario: the empty text and `a-secret` are each held to the definition and read as an attempt token; the one that reads is printed for a debugger.
///
/// Expected behavior:
/// - the empty text is admitted by neither the definition nor the type;
/// - `a-secret` is admitted by both, and is printed without its text.
#[test]
fn an_attempt_token_is_never_empty_and_never_printed() {
    let defined = definition(&schema(POOL_RUNNER), "AttemptToken");

    assert!(!admits(&defined, &json!("")));
    assert!(serde_json::from_value::<AttemptToken>(json!("")).is_err());
    assert!(admits(&defined, &json!("a-secret")));
    let token = serde_json::from_value::<AttemptToken>(json!("a-secret")).unwrap();
    assert_eq!(format!("{token:?}"), "AttemptToken(…)");
}
