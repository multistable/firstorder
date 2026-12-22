// SPDX-License-Identifier: Apache-2.0
//! The refusal `drifted`, and the answer that it stands beside, `Replayed`, each written as the contract of `doctor --replay` says.

use firstorder_wire::board::{CardId, Drifted, GREATEST_EXACT, Replayed, drifted};
use firstorder_wire::{Envelope, NextAction, Sample};
use serde_json::{Value, json};

use crate::contracts::{DOCTOR_REPLAY, admits, schema};

/// Returns the card whose id is `n`, written as a UUID.
fn card(n: u8) -> CardId {
    serde_json::from_value(json!(format!("00000000-0000-0000-0000-{n:012}"))).unwrap()
}

/// A replay that found no card that drifted refuses nothing, and one that did names each card by its id, beside its counts.
///
/// Scenario: the refusal is asked of a replay that folded 3 cards of 12 lines and left 1 unfolded, with no card that drifted, with one, and with two.
///
/// Expected behavior:
/// - no card gives no refusal;
/// - one card gives `drifted`, of the class `invalid`, not to be tried again, whose message says that one card differs, and whose `details` are the three counts under the answer's names and the card's id;
/// - two cards give a message that says how many, and `details` that name both, in the order given.
#[test]
fn a_replay_that_drifted_is_refused_with_each_card_by_its_id() {
    let replayed = Replayed::new(3, 12, 1).unwrap();

    let one = serde_json::to_value(drifted(replayed, &[card(1)]).unwrap()).unwrap();
    let two = serde_json::to_value(drifted(replayed, &[card(1), card(2)]).unwrap()).unwrap();

    assert_eq!(drifted(replayed, &[]), None);
    assert_eq!(
        one,
        json!({
            "code": "drifted",
            "class": "invalid",
            "message": "1 card as kept differs from the fold of its lines; `details` names it by its id, beside the replay's counts.",
            "retryable": false,
            "details": {
                "cards": 3,
                "lines": 12,
                "newer": 1,
                "drifted": ["00000000-0000-0000-0000-000000000001"],
            },
        })
    );
    assert_eq!(
        two["message"],
        "2 cards as kept differ from the fold of their lines; `details` names each by its id, beside the replay's counts."
    );
    assert_eq!(
        two["details"]["drifted"],
        json!([
            "00000000-0000-0000-0000-000000000001",
            "00000000-0000-0000-0000-000000000002"
        ])
    );
}

/// A count is at most 2^53 − 1, as a line's number is, so that every reader of JSON holds it exactly.
///
/// Scenario: a replay is made with each count at 2^53 − 1, and then with each in turn one past it.
///
/// Expected behavior:
/// - the first is a replay;
/// - each of the others is none.
#[test]
fn a_count_past_the_greatest_exact_number_is_no_replay() {
    let most = GREATEST_EXACT;
    let past = GREATEST_EXACT + 1;

    assert!(Replayed::new(most, most, most).is_some());
    for (cards, lines, newer) in [(past, 0, 0), (0, past, 0), (0, 0, past)] {
        assert_eq!(
            Replayed::new(cards, lines, newer),
            None,
            "{cards} {lines} {newer}"
        );
    }
}

/// What `doctor --replay` answers, and its refusal `drifted`, are written as its contract says, which states the refusal's `details` and takes a newer field beside them.
///
/// Scenario: the sample answer is written in an envelope, and so is the refusal of a replay that found two cards that drifted; then the answer is planted with a count missing and with one past 2^53 − 1, and the refusal with no `details`, with its list of cards empty, with a count missing and with a card that is no id; then each is given a field that no program knows.
///
/// Expected behavior:
/// - the answer and the refusal are admitted, and the refusal's `details` are the sample of `Drifted`, written;
/// - each planted value is refused;
/// - each newer value is admitted.
#[test]
fn the_answer_and_the_refusal_of_a_replay_are_written_as_its_contract_says() {
    let contract = schema(DOCTOR_REPLAY);
    let command = "firstorder doctor --replay";
    let replayed = Replayed::samples().remove(0);
    let answer = serde_json::to_value(Envelope::answered(command, replayed, Vec::new())).unwrap();
    let describe = vec![NextAction::literal(
        "firstorder describe",
        "Say what the program is.",
    )];
    let refusal = drifted(replayed, &[card(1), card(2)]).unwrap();
    let refused = serde_json::to_value(Envelope::<Replayed>::refused(
        command,
        refusal,
        "Stop acting on the cards named.",
        describe,
    ))
    .unwrap();
    let changed = |value: &Value, pointer: &str, by: Value| {
        let mut changed = value.clone();
        *changed.pointer_mut(pointer).unwrap() = by;
        changed
    };
    let without = |value: &Value, pointer: &str| {
        let mut without = value.clone();
        let (parent, field) = pointer.rsplit_once('/').unwrap();
        without
            .pointer_mut(parent)
            .unwrap()
            .as_object_mut()
            .unwrap()
            .remove(field);
        without
    };
    let beside = |value: &Value, pointer: &str, field: &str, by: Value| {
        let mut beside = value.clone();
        beside
            .pointer_mut(pointer)
            .unwrap()
            .as_object_mut()
            .unwrap()
            .insert(field.to_owned(), by);
        beside
    };

    assert!(admits(&contract, &answer), "{answer}");
    assert!(admits(&contract, &refused), "{refused}");
    assert_eq!(
        refused["error"]["details"],
        serde_json::to_value(Drifted::samples().remove(0)).unwrap()
    );
    for planting in [
        without(&answer, "/result/lines"),
        changed(&answer, "/result/cards", json!(GREATEST_EXACT + 1)),
        without(&refused, "/error/details"),
        changed(&refused, "/error/details/drifted", json!([])),
        without(&refused, "/error/details/newer"),
        changed(&refused, "/error/details/drifted/0", json!("no id")),
    ] {
        assert!(!admits(&contract, &planting), "{planting}");
    }
    for newer in [
        beside(&answer, "/result", "folded_twice", json!(0)),
        beside(&refused, "/error/details", "differs", json!({})),
    ] {
        assert!(admits(&contract, &newer), "{newer}");
    }
}
