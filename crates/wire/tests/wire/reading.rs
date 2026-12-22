// SPDX-License-Identifier: Apache-2.0
//! The published language read back, as a caller of the server reads it: the envelope, its next actions and the roles that a caller chooses among.

use std::collections::BTreeMap;

use firstorder_wire::board::{CardView, Committed, Role};
use firstorder_wire::{Code, Envelope, NextAction, Param, Refusal, Sample, Scalar};
use serde_json::{Map, Value, json};

/// Returns the first of the samples of `T`.
fn sample<T: Sample>() -> T {
    T::samples().remove(0)
}

/// An envelope reads back as it was written: an answer with its arguments and its next actions, and a refusal with its details, its fix and its next actions.
///
/// Scenario: the answer of the card view of the samples, with arguments and a next action whose part is a choice of two, and the answer of a commit; and a refusal with details, a fix and a next action, written and read back.
///
/// Expected behavior:
/// - each reads back equal to the envelope written.
#[test]
fn an_envelope_reads_back_as_it_was_written() {
    let role = Param {
        choices: Some(vec!["working".to_owned(), "done".to_owned()]),
        default: Some(Scalar::Text("working".to_owned())),
        ..Param::default()
    };
    let next = NextAction {
        params: Some(BTreeMap::from([("role".to_owned(), role)])),
        ..NextAction::literal("firstorder card move ABC-1 <role>", "Move the card.")
    };
    let args = Map::from_iter([("card".to_owned(), json!("ABC-1")), ("limit".to_owned(), json!(3))]);
    let card = Envelope::answered("firstorder card show", sample::<CardView>(), vec![next.clone()]).with_args(args.clone());
    let committed = Envelope::answered("firstorder card move", sample::<Committed>(), Vec::new());
    let details = Map::from_iter([("status".to_owned(), json!(502))]);
    let refusal = Refusal::new(Code::Away, "Nothing answered.").with_details(details);
    let refused = Envelope::<CardView>::passed("firstorder card show", Box::new(refusal), Some("Send it again.".to_owned()), vec![next])
        .with_args(args);

    for written in [card, refused] {
        let read: Envelope<CardView> = serde_json::from_str(&serde_json::to_string(&written).unwrap()).unwrap();

        assert_eq!(read, written);
    }
    let read: Envelope<Committed> = serde_json::from_str(&serde_json::to_string(&committed).unwrap()).unwrap();
    assert_eq!(read, committed);
}

/// An envelope holds a result where `ok` is true and an error where it is false: what holds both, neither, or the one that `ok` does not say, is no envelope.
///
/// Scenario: envelopes that hold both a result and an error, under either `ok`; neither; a result under a false `ok`; and an error under a true one, are read.
///
/// Expected behavior:
/// - none is read, and the reason says what an envelope holds.
#[test]
fn what_holds_both_neither_or_the_other_is_no_envelope() {
    let result = json!(7);
    let error = json!({"code": "away", "class": "transient", "message": "Nothing answered.", "retryable": true});
    let read = |ok: bool, result: Option<&Value>, error: Option<&Value>| {
        let mut written = json!({"ok": ok, "command": "firstorder count", "next_actions": []});
        if let Some(result) = result {
            written["result"] = result.clone();
        }
        if let Some(error) = error {
            written["error"] = error.clone();
        }
        serde_json::from_value::<Envelope<i64>>(written)
    };

    for (ok, result, error) in [
        (true, Some(&result), Some(&error)),
        (false, Some(&result), Some(&error)),
        (true, None, None),
        (false, None, None),
        (false, Some(&result), None),
        (true, None, Some(&error)),
    ] {
        let refused = read(ok, result, error).unwrap_err().to_string();

        assert!(
            refused.starts_with("an envelope holds a result where `ok` is true and an error where it is false"),
            "{ok} {result:?} {error:?}: {refused}"
        );
    }
    assert!(read(true, Some(&result), None).is_ok());
    assert!(read(false, None, Some(&error)).is_ok());
}

/// A refusal that a newer program wrote is read with what this one does not know, and written again as it came; its exit status, its class unknown, is a bug's.
///
/// Scenario: an envelope refusing with the code `not_thought_of_yet`, of the class `not_classed_yet`, is read and written again.
///
/// Expected behavior:
/// - it is read, its exit status 1;
/// - written again, its error is as it came.
#[test]
fn a_refusal_of_a_newer_program_is_read_and_written_as_it_came() {
    let error = json!({"code": "not_thought_of_yet", "class": "not_classed_yet", "message": "A newer sentence.", "retryable": true});
    let written = json!({"ok": false, "command": "firstorder card show", "error": error, "fix": "A newer fix.", "next_actions": []});

    let read: Envelope<CardView> = serde_json::from_value(written.clone()).unwrap();

    assert_eq!(read.exit(), 1);
    assert_eq!(serde_json::to_value(&read).unwrap(), written);
}

/// The roles that a caller chooses among are every role once, in the order of the board's columns, as the board's page names them: intake, waiting for a yes, waiting to start, working, needs a person, awaiting sign-off, landing, done and dropped.
///
/// Scenario: each role of `Role::ALL` is placed by a match over every role, and written.
///
/// Expected behavior:
/// - each stands at its column's place, and each is written in the published language's word for it.
#[test]
fn every_role_is_offered_once_in_the_order_of_the_columns() {
    let placed: Vec<usize> = Role::ALL
        .iter()
        .map(|role| match role {
            Role::Intake => 0,
            Role::WaitingForYes => 1,
            Role::WaitingToStart => 2,
            Role::Working => 3,
            Role::NeedsPerson => 4,
            Role::AwaitingSignoff => 5,
            Role::Landing => 6,
            Role::Done => 7,
            Role::Dropped => 8,
        })
        .collect();
    let written = serde_json::to_value(Role::ALL).unwrap();

    assert_eq!(placed, (0..9).collect::<Vec<_>>());
    assert_eq!(
        written,
        json!(["intake", "waiting_for_yes", "waiting_to_start", "working", "needs_person", "awaiting_signoff", "landing", "done", "dropped"])
    );
}
