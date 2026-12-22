// SPDX-License-Identifier: Apache-2.0
//! The envelope as it is written, as the endpoints' contracts admit it, and as a caller of the server reads it back.

use std::collections::BTreeMap;

use firstorder_wire::board::{CardView, Committed};
use firstorder_wire::{Code, Envelope, NextAction, Param, Refusal, Sample, Scalar};
use serde_json::{Map, Value, json, to_string, to_value};

use crate::contracts::{CARD_VIEW, COMMITTED, admits, schema};

/// An answer says that it is one, and holds no error.
///
/// Scenario: a command answers the number 7, and offers one command to run next.
///
/// Expected behavior:
/// - the fields stand in the envelope's order, and those that are absent are not written;
/// - the program exits 0.
#[test]
fn an_answer_holds_its_result() {
    let next = vec![NextAction::literal("firstorder count", "Count again.")];
    let answered = Envelope::answered("firstorder count", 7, next);

    assert_eq!(
        to_string(&answered).unwrap(),
        r#"{"ok":true,"command":"firstorder count","result":7,"next_actions":[{"command":"firstorder count","description":"Count again."}]}"#
    );
    assert_eq!(answered.exit(), 0);
}

/// A refusal says what went wrong and what to do, and holds no result.
///
/// Scenario: a command line that names no command is refused.
///
/// Expected behavior:
/// - the error holds its code, its class, its message and whether to retry;
/// - the program exits 2.
#[test]
fn a_refusal_holds_its_error_and_its_fix() {
    let error = Refusal::new(Code::Usage, "No command has this name.");
    let refused = Envelope::<u8>::refused("firstorder", error, "Run another.", Vec::new());

    assert_eq!(
        to_string(&refused).unwrap(),
        r#"{"ok":false,"command":"firstorder","error":{"code":"usage","class":"usage","message":"No command has this name.","retryable":false},"fix":"Run another.","next_actions":[]}"#
    );
    assert_eq!(refused.exit(), 2);
}

/// An envelope says the arguments that its command ran with, and none where it took none.
///
/// Scenario: a command that took the folder `policy` answers, and is refused; then one is given no argument.
///
/// Expected behavior:
/// - the answer and the refusal each hold `args` after `command`, the folder under its name;
/// - the envelope given no argument holds no `args`.
#[test]
fn an_envelope_says_the_arguments_that_its_command_ran_with() {
    let args = Map::from_iter([("folder".to_owned(), json!("policy"))]);
    let answered = Envelope::answered("firstorder check", 7, Vec::new()).with_args(args.clone());
    let error = Refusal::new(Code::BadPolicy, "The policy has a problem.");
    let refused =
        Envelope::<u8>::refused("firstorder check", error, "Mend it.", Vec::new()).with_args(args);
    let none = Envelope::answered("firstorder check", 7, Vec::new()).with_args(Map::new());

    assert_eq!(
        to_string(&answered).unwrap(),
        r#"{"ok":true,"command":"firstorder check","args":{"folder":"policy"},"result":7,"next_actions":[]}"#
    );
    assert_eq!(
        to_string(&refused).unwrap(),
        r#"{"ok":false,"command":"firstorder check","args":{"folder":"policy"},"error":{"code":"bad_policy","class":"invalid","message":"The policy has a problem.","retryable":false},"fix":"Mend it.","next_actions":[]}"#
    );
    assert_eq!(
        to_string(&none).unwrap(),
        r#"{"ok":true,"command":"firstorder check","result":7,"next_actions":[]}"#
    );
}

/// A next action with placeholders says what each takes.
///
/// Scenario: a command's one placeholder is given a known value, a default and its choices.
///
/// Expected behavior:
/// - a number is written as a number and a text as a text;
/// - the choices are written as `enum`.
#[test]
fn a_template_says_what_each_placeholder_takes() {
    let param = Param {
        value: Some(Scalar::Number(3)),
        default: Some(Scalar::Text("all".to_owned())),
        choices: Some(vec!["3".to_owned(), "all".to_owned()]),
        description: None,
    };
    let next = NextAction {
        params: Some(BTreeMap::from([("n".to_owned(), param)])),
        ..NextAction::literal("firstorder count <n>", "Count to n.")
    };

    assert_eq!(
        to_string(&next).unwrap(),
        r#"{"command":"firstorder count <n>","description":"Count to n.","params":{"n":{"value":3,"default":"all","enum":["3","all"]}}}"#
    );
}

/// What an endpoint answers is what its contract admits: each card view and each committed command in an answer, and a refusal in either.
///
/// Scenario: each sample card view is answered in an envelope, and each sample committed command; a `no_card` refusal is answered; the closed sample view is written with a field of its own taken away.
///
/// Expected behavior:
/// - the contract of the card view admits each view and the refusal, and the contract of a committed command each committed command and the refusal;
/// - neither admits the other's result, and the card view's contract refuses the view without its `key`;
/// - a view leaves out each field that it may leave out, as the open sample, and writes no `decision`.
#[test]
fn each_answer_of_an_endpoint_is_what_its_contract_admits() {
    let (views, commits) = (schema(CARD_VIEW), schema(COMMITTED));
    let answer = |result: serde_json::Value| {
        to_value(Envelope::answered("card", result, Vec::new())).unwrap()
    };
    let refused = to_value(Envelope::<()>::refused(
        "card",
        Refusal::new(Code::NoCard, "No card is named so."),
        "Name a card that the board holds.",
        Vec::new(),
    ))
    .unwrap();
    let written: Vec<_> = CardView::samples()
        .iter()
        .map(|view| to_value(view).unwrap())
        .collect();
    let committed: Vec<_> = Committed::samples()
        .iter()
        .map(|commit| to_value(commit).unwrap())
        .collect();
    let mut keyless = written[0].clone();
    keyless.as_object_mut().unwrap().remove("key");

    for view in &written {
        assert!(admits(&views, &answer(view.clone())), "{view}");
        assert!(!admits(&commits, &answer(view.clone())), "{view}");
        assert!(view.get("decision").is_none(), "{view}");
    }
    for commit in &committed {
        assert!(admits(&commits, &answer(commit.clone())), "{commit}");
        assert!(!admits(&views, &answer(commit.clone())), "{commit}");
    }
    assert!(admits(&views, &refused) && admits(&commits, &refused));
    assert!(!admits(&views, &answer(keyless)));
    assert_eq!(
        written[1]
            .as_object()
            .unwrap()
            .keys()
            .filter(|field| [
                "type",
                "engineer",
                "from",
                "gate",
                "closed",
                "brief",
                "change_signoff"
            ]
            .contains(&field.as_str()))
            .count(),
        0,
        "{}",
        written[1]
    );
}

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
    let args = Map::from_iter([
        ("card".to_owned(), json!("ABC-1")),
        ("limit".to_owned(), json!(3)),
    ]);
    let card = Envelope::answered(
        "firstorder card show",
        sample::<CardView>(),
        vec![next.clone()],
    )
    .with_args(args.clone());
    let committed = Envelope::answered("firstorder card move", sample::<Committed>(), Vec::new());
    let details = Map::from_iter([("status".to_owned(), json!(502))]);
    let refusal = Refusal::new(Code::Away, "Nothing answered.").with_details(details);
    let refused = Envelope::<CardView>::passed(
        "firstorder card show",
        Box::new(refusal),
        Some("Send it again.".to_owned()),
        vec![next],
    )
    .with_args(args);

    for written in [card, refused] {
        let read: Envelope<CardView> =
            serde_json::from_str(&serde_json::to_string(&written).unwrap()).unwrap();

        assert_eq!(read, written);
    }
    let read: Envelope<Committed> =
        serde_json::from_str(&serde_json::to_string(&committed).unwrap()).unwrap();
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
            refused.starts_with(
                "an envelope holds a result where `ok` is true and an error where it is false"
            ),
            "{ok} {result:?} {error:?}: {refused}"
        );
    }
    assert!(read(true, Some(&result), None).is_ok());
    assert!(read(false, None, Some(&error)).is_ok());
}

/// A refusal that a newer program wrote is read with what this one does not know, and written again as it came, its newer fields after its own; its exit status, its class unknown, is a bug's. A field that this program does not know never stands in for one that it knows, and a known field that is damaged fails the read.
///
/// Scenario: an envelope refusing with the code `not_thought_of_yet`, of the class `not_classed_yet`, with a field `hint` inside `error`, is read and written again; so is one refusing `no_card` with a field `since` inside `error`; then a refusal whose `retryable` is no boolean, and one with no `message` but a newer field, are read.
///
/// Expected behavior:
/// - the first is read, its exit status 1, and the second, its exit status 3;
/// - written again, each error is as it came, its newer field last;
/// - the last two do not read.
#[test]
fn a_refusal_of_a_newer_program_is_read_and_written_as_it_came() {
    let error = json!({"code": "not_thought_of_yet", "class": "not_classed_yet", "message": "A newer sentence.", "retryable": true, "hint": {"try": "later"}});
    let written = json!({"ok": false, "command": "firstorder card show", "error": error, "fix": "A newer fix.", "next_actions": []});
    let known = json!({"code": "no_card", "class": "not_found", "message": "No card.", "retryable": false, "since": 3});
    let known_written = json!({"ok": false, "command": "firstorder card show", "error": known, "fix": "A fix.", "next_actions": []});

    let read: Envelope<CardView> = serde_json::from_value(written.clone()).unwrap();
    let read_known: Envelope<CardView> = serde_json::from_value(known_written.clone()).unwrap();

    assert_eq!(read.exit(), 1);
    assert_eq!(serde_json::to_value(&read).unwrap(), written);
    assert_eq!(read_known.exit(), 3);
    assert_eq!(serde_json::to_value(&read_known).unwrap(), known_written);
    let text = serde_json::to_string(&read_known).unwrap();
    assert!(text.contains(r#""retryable":false,"since":3}"#), "{text}");
    for damaged in [
        json!({"code": "no_card", "class": "not_found", "message": "No card.", "retryable": "no", "since": 3}),
        json!({"code": "no_card", "class": "not_found", "words": "No card.", "retryable": false}),
    ] {
        assert!(
            serde_json::from_value::<Refusal>(damaged.clone()).is_err(),
            "{damaged}"
        );
    }
}
