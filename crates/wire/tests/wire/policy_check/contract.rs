// SPDX-License-Identifier: Apache-2.0
//! The refusal `bad_policy` and the answer of a policy that holds, each written as the contract of `policy check` says.

use firstorder_wire::policy::{Checked, Over, refusal};
use firstorder_wire::{Envelope, Location, Problem, Problems, Refusal, Sample};
use serde_json::{Value, json};
use std::collections::BTreeSet;

use crate::contracts::{POLICY_CHECK, admits, schema};

use super::written;

/// A check that says no problem refuses nothing, and one problem is the refusal's whole message.
///
/// Scenario: the refusal is asked of no problem, and of one problem of a value, which a key with a tilde and a slash leads to.
///
/// Expected behavior:
/// - no problem gives no refusal;
/// - one problem gives `bad_policy`, whose message says the problem, and whose details hold it as a value, with its pointer, the tilde and the slash escaped.
#[test]
fn a_check_that_says_no_problem_refuses_nothing() {
    let problem = Problem::new(
        "board.toml",
        Location::value(&["board", "0", "types", "a~b/c"]),
        "The type does not hold.",
    );

    let one = written(&refusal(std::slice::from_ref(&problem)).unwrap());

    assert_eq!(refusal(&[]), None);
    assert_eq!(
        one,
        json!({
            "code": "bad_policy",
            "class": "invalid",
            "message": "The policy has a problem at `board.toml`, `/board/0/types/a~0b~1c`: The type does not hold.",
            "retryable": false,
            "details": {"problems": [
                {"file": "board.toml", "location": "value", "pointer": "/board/0/types/a~0b~1c", "message": "The type does not hold."}
            ]},
        })
    );
}

/// Returns the keys that two tags may disagree over, as `contract` lists the known ones.
fn known_keys(contract: &Value) -> Vec<&str> {
    contract["$defs"]["Over"]["examples"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect()
}

/// What `policy check` answers of a policy that holds is written as its contract says, which takes a newer file and a newer key and refuses a malformed entry.
///
/// Scenario: the sample answer is written in an envelope; then one entry is planted with three tags, without the keys that its tags disagree over, with none, with one key twice, and with its card null; then the files read and a key of one entry are each given a value that no program knows.
///
/// Expected behavior:
/// - the answer is admitted, its files read are the seven in their order, and its first entry is a card, two tags in the order of their ids, and the two keys that they disagree over, `group` and `accept`, in the file's order;
/// - each key that two tags may disagree over is written, and named, as `tags.toml` writes it, and the sample lists each;
/// - the keys that the contract knows are every key of `Over::ALL`, in its order, which is the file's.
/// - each planted entry is refused;
/// - each newer value is admitted.
#[test]
fn the_answer_of_a_policy_that_holds_is_written_as_its_contract_says() {
    let contract = schema(POLICY_CHECK);
    let answer = serde_json::to_value(Envelope::answered(
        "firstorder policy check",
        Checked::samples().remove(0),
        Vec::new(),
    ))
    .unwrap();
    let planted = |pointer: &str, value: Value| {
        let mut planted = answer.clone();
        *planted.pointer_mut(pointer).unwrap() = value;
        planted
    };
    let mut without_over = answer.clone();
    without_over["result"]["disagreeing"][0]
        .as_object_mut()
        .unwrap()
        .remove("over");
    let written_over = |over: Over| {
        let expected = match over {
            Over::Group => "group",
            Over::Route => "route",
            Over::Type => "type",
            Over::Accept => "accept",
            Over::Runner => "runner",
        };
        assert_eq!(over.name(), expected);
        (serde_json::to_value(over).unwrap(), json!(expected))
    };
    let known = known_keys(&contract);

    assert!(admits(&contract, &answer), "{answer}");
    assert_eq!(
        answer["result"]["read"],
        json!([
            "board.toml",
            "people.toml",
            "tags.toml",
            "repositories.toml",
            "limits.toml",
            "settings.toml",
            "kinds.toml"
        ])
    );
    assert_eq!(
        answer["result"]["disagreeing"][0],
        json!({"card": "00000000-0000-0000-0000-000000000001", "tags": ["channel-manual", "channel-night"], "over": ["group", "accept"]})
    );
    assert_eq!(
        known,
        Over::ALL.iter().map(|over| over.name()).collect::<Vec<_>>()
    );
    assert_eq!(known, ["group", "route", "type", "accept", "runner"]);
    for &over in Over::ALL {
        let (written, expected) = written_over(over);
        assert_eq!(written, expected);
        assert!(
            answer["result"]["disagreeing"]
                .as_array()
                .unwrap()
                .iter()
                .any(|entry| entry["over"].as_array().unwrap().contains(&expected)),
            "{expected}"
        );
    }
    for planting in [
        planted("/result/disagreeing/0/tags", json!(["a", "b", "c"])),
        without_over,
        planted("/result/disagreeing/0/over", json!([])),
        planted("/result/disagreeing/0/over", json!(["group", "group"])),
        planted("/result/disagreeing/0/card", Value::Null),
    ] {
        assert!(!admits(&contract, &planting), "{planting}");
    }
    for newer in [
        planted("/result/read/0", json!("notes.toml")),
        planted("/result/disagreeing/0/over/1", json!("scope")),
    ] {
        assert!(admits(&contract, &newer), "{newer}");
    }
}

/// The keys of one pair stand once each, in the order of the keys in `tags.toml`, whatever order and however often a caller gives them.
///
/// Scenario: an entry's keys are filled from the reverse order of the file, with `group` given twice.
///
/// Expected behavior:
/// - they are written as `group`, `route`, `type`, `accept`, `runner`, each once.
#[test]
fn the_keys_stand_once_each_in_the_order_of_the_file() {
    let keys = [
        Over::Runner,
        Over::Group,
        Over::Accept,
        Over::Type,
        Over::Route,
        Over::Group,
    ];

    let over: BTreeSet<Over> = keys.into_iter().collect();

    assert_eq!(
        serde_json::to_value(over).unwrap(),
        json!(["group", "route", "type", "accept", "runner"])
    );
}

/// A problem says its case of location by `location`, and the contract of `policy check` states the details of `bad_policy` as the problems that the type writes.
///
/// Scenario: the refusal of the sample problems, in each case of location, two in no file and the last with its code, is written in an envelope of `policy check`; then planted without a problem's message, without its location, with no problem, without its details, and with a code of null; then given a location that no program knows, a code that no program knows, and a refusal of another code with details of any shape.
///
/// Expected behavior:
/// - the refusal is admitted, and its details are the five problems, each with its case as `location` beside what the case says, the last two without `file`, and only the last with `code`;
/// - each planting is refused;
/// - the newer location and the other code's details are admitted.
#[test]
fn a_problem_says_its_location_and_the_contract_states_it() {
    let contract = schema(POLICY_CHECK);
    let problems = Problems::samples().remove(0).problems;
    let envelope = |refusal: Refusal| {
        serde_json::to_value(Envelope::<Checked>::refused(
            "firstorder policy check",
            refusal,
            "Mend each problem, and check the policy again.",
            Vec::new(),
        ))
        .unwrap()
    };
    let refused = envelope(refusal(&problems).unwrap());
    let planted = |change: &dyn Fn(&mut Value)| {
        let mut planted = refused.clone();
        change(&mut planted);
        planted
    };
    let other = Refusal::new(firstorder_wire::Code::BadRef, "Refused.").with_details(
        [("anything".to_owned(), json!([1, 2]))]
            .into_iter()
            .collect(),
    );

    assert!(admits(&contract, &refused), "{refused}");
    assert_eq!(
        refused["error"]["details"],
        json!({"problems": [
            {"file": "notes.toml", "location": "whole", "message": "No file of the policy has this name: its files are `board.toml`, `people.toml`, `tags.toml`, `repositories.toml`, `limits.toml`, `settings.toml` and `kinds.toml`."},
            {"file": "board.toml", "location": "text", "line": 4, "column": 10, "message": "A board's prefix is one or more capitals from A to Z."},
            {"file": "tags.toml", "location": "value", "pointer": "/tag/channel-night/route/lead", "message": "No person has this email address."},
            {"location": "value", "pointer": "/spec/prefix", "message": "A board's prefix is one or more capitals from A to Z."},
            {"code": "piece_needs_unknown", "location": "value", "pointer": "/piece/0/needs/0", "message": "The piece `read` needs `ghost`, which is no piece and no milestone of the plan, nor a piece already cut or a milestone already passed: name one of those."},
        ]})
    );
    for planting in [
        planted(&|value| {
            value["error"]["details"]["problems"][0]
                .as_object_mut()
                .unwrap()
                .remove("message");
        }),
        planted(&|value| {
            value["error"]["details"]["problems"][1]
                .as_object_mut()
                .unwrap()
                .remove("location");
        }),
        planted(&|value| value["error"]["details"]["problems"] = json!([])),
        planted(&|value| {
            value["error"].as_object_mut().unwrap().remove("details");
        }),
        planted(&|value| value["error"]["details"]["problems"][4]["code"] = json!(null)),
    ] {
        assert!(!admits(&contract, &planting), "{planting}");
    }
    for newer in [
        planted(&|value| value["error"]["details"]["problems"][0]["location"] = json!("span")),
        planted(&|value| value["error"]["details"]["problems"][4]["code"] = json!("newer_code")),
        envelope(other),
    ] {
        assert!(admits(&contract, &newer), "{newer}");
    }
}
