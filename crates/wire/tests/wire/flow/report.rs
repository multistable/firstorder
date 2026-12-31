// SPDX-License-Identifier: Apache-2.0
//! What a turn host says of its attempt against `contracts/turn-host.json`: each shape goes through its definition and back as it was, each answer through the definition of its whole answer, and what is no report or no end is neither admitted nor read.

use firstorder_wire::board::GREATEST_EXACT;
use firstorder_wire::flow::{
    Acknowledged, Doing, EndCall, Ending, ReportAnswer, ReportCall, ToldEnding,
};
use serde_json::{Value, json};

use super::pool::{enveloped_of, through_of};
use crate::contracts::{TURN_HOST, admits, definition, schema};

/// What a turn host says and is answered goes through its definition and back as it was, and each answer through that of its endpoint's whole answer.
///
/// Scenario: each sample of a report, of its answer and of an end is written, held to the definition of its type, and read back; each sample of an answer is held to its endpoint's whole answer, in the envelope that the endpoint writes and bare; and the ends are asked how they say that their attempt ended.
///
/// Expected behavior:
/// - each definition admits each of its samples, and each reads back as it was: a report that says nothing of what the turn does, and one that does; an answer that has the attempt go on, one that gives it a token anew and one that stops it; and an end for each of six endings;
/// - each whole answer is admitted in its envelope, and none bare;
/// - the six are written `completed`, `stopped`, `failed`, `out_of_steps`, `out_of_money` and `over_deadline`, and each is the ending of a turn that is written so.
#[test]
fn what_a_turn_host_says_and_is_answered_goes_through_its_definition_and_back() {
    let (both, whole) = ((true, true), (true, false));

    assert_eq!(through_of::<ReportCall>(TURN_HOST, "ReportCall"), [both; 2]);
    assert_eq!(
        through_of::<ReportAnswer>(TURN_HOST, "ReportAnswer"),
        [both; 3]
    );
    assert_eq!(through_of::<EndCall>(TURN_HOST, "EndCall"), [both; 6]);
    assert_eq!(
        enveloped_of::<ReportAnswer>(TURN_HOST, "ReportAnswered"),
        [whole; 3]
    );
    assert_eq!(
        enveloped_of::<Acknowledged>(TURN_HOST, "EndAnswered"),
        [whole]
    );
    let words = [
        "completed",
        "stopped",
        "failed",
        "out_of_steps",
        "out_of_money",
        "over_deadline",
    ];
    assert_eq!(json!(ToldEnding::ALL), json!(words));
    assert_eq!(json!(ToldEnding::ALL.map(Ending::from)), json!(words));
}

/// Returns whether the definition of a report admits `value`, and whether it reads as one.
fn a_report(value: &Value) -> (bool, bool) {
    let defined = definition(&schema(TURN_HOST), "ReportCall");
    let read = serde_json::from_value::<ReportCall>(value.clone());
    (admits(&defined, value), read.is_ok())
}

/// Returns whether the definition of an end admits `value`, and whether it reads as one.
fn an_end(value: &Value) -> (bool, bool) {
    let defined = definition(&schema(TURN_HOST), "EndCall");
    let read = serde_json::from_value::<EndCall>(value.clone());
    (admits(&defined, value), read.is_ok())
}

/// What a turn does now is a text of 1 to 200 characters, however many bytes they are; what was spent is an amount; and an end says one of the endings that a turn host knows, and never that its turn is lost, which is the program's word alone. The definition and the type say so alike.
///
/// Scenario: reports whose `doing` holds 200 letters of two bytes each, none and 201; a report that says no spend, one that spent less than nothing, one that spent one past the greatest amount, and one that says a field that no reader knows; and ends that say `lost`, `newer` and nothing of how the attempt ended, and that read through the line 0.
///
/// Expected behavior:
/// - the text of 200 characters and the field that no reader knows are admitted and read;
/// - each other is neither admitted nor read.
#[test]
fn what_is_no_report_or_no_end_is_neither_admitted_nor_read() {
    let (taken, refused) = ((true, true), (false, false));
    let spend = json!({ "usd_micros": 1 });
    let doing = |many| json!({ "doing": "é".repeat(many), "spend": spend });
    let of_amount = |n: Value| json!({ "spend": { "usd_micros": n } });

    assert_eq!(a_report(&doing(Doing::MOST)), taken);
    assert_eq!(a_report(&json!({ "spend": spend, "later": 1 })), taken);
    for value in [
        doing(0),
        doing(Doing::MOST + 1),
        json!({ "doing": "Running the tests." }),
        of_amount(json!(-1)),
        of_amount(json!(GREATEST_EXACT + 1)),
    ] {
        assert_eq!(a_report(&value), refused, "{value}");
    }
    let end = |how: &str| json!({ "how": how, "spend": spend });
    assert_eq!(an_end(&end("completed")), taken);
    for value in [
        end("lost"),
        end("newer"),
        json!({ "spend": spend }),
        json!({ "how": "completed", "spend": spend, "read_through": 0 }),
    ] {
        assert_eq!(an_end(&value), refused, "{value}");
    }
}
