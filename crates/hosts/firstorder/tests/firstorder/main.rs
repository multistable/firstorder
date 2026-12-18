// SPDX-License-Identifier: Apache-2.0
//! The built program, run as a caller runs it.

use std::process::{Command, Output};

use serde_json::{Value, json};

/// The schema of `describe`, as the repository holds it.
const SCHEMA: &str = include_str!("../../../../../schemas/describe.json");

/// Runs the program with `words`.
fn run(words: &[&str]) -> std::io::Result<Output> {
    Command::new(env!("CARGO_BIN_EXE_firstorder"))
        .args(words)
        .output()
}

/// Returns the JSON that `output` holds, or none where it is not one line, or where standard error holds anything.
fn line(output: &Output) -> Option<Value> {
    let text = std::str::from_utf8(&output.stdout).ok()?;
    let one = text.strip_suffix('\n')?;
    if one.contains('\n') || !output.stderr.is_empty() {
        return None;
    }
    serde_json::from_str(one).ok()
}

/// Returns whether the committed schema admits `answer`, or none where the schema is not one.
fn admitted(answer: &Value) -> Option<bool> {
    let schema: Value = serde_json::from_str(SCHEMA).ok()?;
    Some(jsonschema::validator_for(&schema).ok()?.is_valid(answer))
}

/// `describe` answers what the program is.
///
/// Scenario: the program is run with the one word `describe`.
///
/// Expected behavior:
/// - it exits 0 with one line, which the committed schema admits;
/// - the line names the program, its version, the top row and the top context.
#[test]
fn describe_says_what_the_program_is() {
    let output = run(&["describe"]).unwrap();
    let answer = line(&output).unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert!(admitted(&answer).unwrap());
    assert_eq!(answer["ok"], json!(true));
    assert_eq!(answer["command"], json!("firstorder describe"));
    assert_eq!(answer["result"]["name"], json!("firstorder"));
    assert_eq!(answer["result"]["version"], json!("0.1.0-alpha.0"));
    assert_eq!(answer["result"]["rows"][0], json!("hosts"));
    assert_eq!(answer["result"]["contexts"][0], json!("flow"));
}

/// A line that is no command is refused, and the refusal holds the command to run.
///
/// Scenario: the program is run with no word, with a word that is no command, and with a word too many.
///
/// Expected behavior:
/// - each exits 2 with one line, which the committed schema admits;
/// - the command that it offers next exits 0.
#[test]
fn another_line_is_refused_with_what_to_run() {
    for words in [&[][..], &["descibe"], &["describe", "more"]] {
        let output = run(words).unwrap();
        let answer = line(&output).unwrap();

        assert_eq!(output.status.code(), Some(2), "{words:?}");
        assert!(admitted(&answer).unwrap(), "{words:?}");
        assert_eq!(answer["error"]["code"], json!("usage"));
        let next = answer["next_actions"][0]["command"].as_str().unwrap();
        let next: Vec<_> = next.split(' ').skip(1).collect();
        assert_eq!(run(&next).unwrap().status.code(), Some(0), "{words:?}");
    }
}

/// The schema refuses an answer that is neither a result nor an error.
///
/// Scenario: the answer of `describe` is planted with one fault at a time: `ok` turned to false, and the result taken out.
///
/// Expected behavior:
/// - the schema admits neither.
#[test]
fn the_schema_refuses_a_planted_answer() {
    let answer = line(&run(&["describe"]).unwrap()).unwrap();
    let mut turned = answer.clone();
    turned["ok"] = json!(false);
    let mut emptied = answer;
    emptied.as_object_mut().unwrap().remove("result");

    assert!(!admitted(&turned).unwrap());
    assert!(!admitted(&emptied).unwrap());
}
