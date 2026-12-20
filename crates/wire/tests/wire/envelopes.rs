// SPDX-License-Identifier: Apache-2.0
//! The envelope as it is written.

use std::collections::BTreeMap;

use firstorder_wire::{Code, Envelope, NextAction, Param, Refusal, Scalar};
use serde_json::{Map, json, to_string};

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
    let refused = Envelope::<u8>::refused("firstorder check", error, "Mend it.", Vec::new())
        .with_args(args);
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
