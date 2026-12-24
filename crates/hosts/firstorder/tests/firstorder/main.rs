// SPDX-License-Identifier: Apache-2.0
//! The built program, run as a caller runs it; and in `cards::http`, the client's transport against a listener of the test's own.

#[cfg(test)]
mod calls;
#[cfg(test)]
mod cards;
#[cfg(test)]
mod cases;
#[cfg(test)]
mod database;
mod doctor;
#[cfg(test)]
mod endpoints;
#[cfg(test)]
mod first_token;
#[cfg(test)]
mod killed;
#[cfg(test)]
mod policy;
#[cfg(test)]
mod quiet;
#[cfg(test)]
mod read;
#[cfg(test)]
mod refusals;
#[cfg(test)]
mod running;
#[cfg(test)]
mod serve;
#[cfg(test)]
mod served_engine;

use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

use crate::running::Running;

/// The schema of `describe`, as the repository holds it.
const SCHEMA: &str = include_str!("../../../../../contracts/describe.json");

/// The contract of a refusal, which each contract that holds a refusal refers to, as the repository holds it.
const REFUSAL: &str = include_str!("../../../../../contracts/refusal.json");

/// Returns the validator of `schema`, which reads [`REFUSAL`] where `schema` refers to it, or none where either is no schema.
fn validator(schema: &Value) -> Option<jsonschema::Validator> {
    let shared = jsonschema::Resource::from_contents(serde_json::from_str(REFUSAL).ok()?);
    let registry = jsonschema::Registry::new()
        .add("json-schema:///refusal.json", shared)
        .ok()?
        .prepare()
        .ok()?;
    jsonschema::options()
        .with_registry(&registry)
        .build(schema)
        .ok()
}

/// Runs the program with `words` to its end, within the wait of [`running`].
fn run(words: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_firstorder"));
    command
        .args(words)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    Running::spawn(&mut command).output()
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
    Some(crate::validator(&schema)?.is_valid(answer))
}

/// Returns `answer` with `field` set to `value` in the object that `place` points to, or none where nothing stands there.
fn with(answer: &Value, place: &str, field: &str, value: &Value) -> Option<Value> {
    let mut planted = answer.clone();
    let object = planted.pointer_mut(place)?.as_object_mut()?;
    object.insert(field.to_owned(), value.clone());
    Some(planted)
}

/// `describe` answers what the program is.
///
/// Scenario: the program is run with the one word `describe`.
///
/// Expected behavior:
/// - it exits 0 with one line, which the committed schema admits;
/// - the line names the program, its version, the top row, the top context and the top layer.
#[test]
fn describe_says_what_the_program_is() {
    let output = run(&["describe"]);
    let answer = line(&output).unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert!(admitted(&answer).unwrap());
    assert_eq!(answer["ok"], json!(true));
    assert_eq!(answer["command"], json!("firstorder describe"));
    assert_eq!(answer["result"]["name"], json!("firstorder"));
    assert_eq!(
        answer["result"]["version"],
        json!(env!("CARGO_PKG_VERSION"))
    );
    assert_eq!(answer["result"]["rows"][0], json!("hosts"));
    assert_eq!(answer["result"]["contexts"][0], json!("lake"));
    assert_eq!(answer["result"]["layers"][0], json!("api"));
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
        let output = run(words);
        let answer = line(&output).unwrap();

        assert_eq!(output.status.code(), Some(2), "{words:?}");
        assert!(admitted(&answer).unwrap(), "{words:?}");
        assert_eq!(answer["error"]["code"], json!("usage"));
        let next = answer["next_actions"][0]["command"].as_str().unwrap();
        let next: Vec<_> = next.split(' ').skip(1).collect();
        assert_eq!(run(&next).status.code(), Some(0), "{words:?}");
    }
}

/// The schema refuses an answer that the program never gives.
///
/// Scenario: the answer of `describe` and a refusal are each planted with one fault at a time: `ok` turned over, the result or the error taken out, and the one put in beside the other.
///
/// Expected behavior:
/// - the schema admits none of them.
#[test]
fn the_schema_refuses_a_planted_answer() {
    let answer = line(&run(&["describe"])).unwrap();
    let refusal = line(&run(&[])).unwrap();
    let mut emptied = answer.clone();
    emptied.as_object_mut().unwrap().remove("result");
    let mut errorless = refusal.clone();
    errorless.as_object_mut().unwrap().remove("error");

    for planted in [
        with(&answer, "", "ok", &json!(false)).unwrap(),
        with(&refusal, "", "ok", &json!(true)).unwrap(),
        emptied,
        errorless,
        with(&answer, "", "error", &refusal["error"]).unwrap(),
        with(&refusal, "", "result", &answer["result"]).unwrap(),
    ] {
        assert!(!admitted(&planted).unwrap(), "{planted}");
    }
}

/// A field that has nothing to say is absent, and never `null`.
///
/// Scenario: each field that may be absent is put in an answer twice: with a value that it takes, and with `null`.
///
/// Expected behavior:
/// - the schema admits the value;
/// - it refuses the `null`.
#[test]
fn the_schema_refuses_a_null() {
    let answer = line(&run(&["describe"])).unwrap();
    let refusal = line(&run(&[])).unwrap();
    let next = "/next_actions/0";
    let template = with(&refusal, next, "params", &json!({"n": {}})).unwrap();
    let param = "/next_actions/0/params/n";

    for (within, place, field, value) in [
        (&answer, "", "args", json!({"n": 1})),
        (&refusal, "", "args", json!({"n": 1})),
        (&refusal, "", "fix", json!("Do this.")),
        (&refusal, "/error", "reason", json!("finer")),
        (&refusal, "/error", "details", json!({"n": 1})),
        (&refusal, next, "params", json!({})),
        (&template, param, "value", json!(1)),
        (&template, param, "default", json!("all")),
        (&template, param, "enum", json!(["all"])),
        (&template, param, "description", json!("How many.")),
    ] {
        let filled = with(within, place, field, &value).unwrap();
        let nulled = with(within, place, field, &Value::Null).unwrap();

        assert!(admitted(&filled).unwrap(), "{place} {field}");
        assert!(!admitted(&nulled).unwrap(), "{place} {field}");
    }
}

/// The schema admits what a newer program may say.
///
/// Scenario: a refusal is given a code that this program does not know, `describe` a row, a context and a layer that it does not know, and each answer a field that it does not know.
///
/// Expected behavior:
/// - the schema admits each.
#[test]
fn the_schema_admits_what_a_newer_program_may_say() {
    let answer = line(&run(&["describe"])).unwrap();
    let refusal = line(&run(&[])).unwrap();

    for newer in [
        with(&refusal, "/error", "code", &json!("not_thought_of_yet")).unwrap(),
        with(&answer, "/result", "rows", &json!(["attic"])).unwrap(),
        with(&answer, "/result", "contexts", &json!(["weather"])).unwrap(),
        with(&answer, "/result", "layers", &json!(["cellar"])).unwrap(),
        with(&answer, "", "took", &json!(3)).unwrap(),
        with(&refusal, "", "took", &json!(3)).unwrap(),
    ] {
        assert!(admitted(&newer).unwrap(), "{newer}");
    }
}

/// A caller that closes the output early is no fault.
///
/// Scenario: the program is run with an output whose reader is closed already, once with `describe` and once with no word.
///
/// Expected behavior:
/// - it exits 0 and 2, as it does when its line is read;
/// - standard error holds nothing.
#[test]
fn a_closed_output_ends_the_program_quietly() {
    for (words, exit) in [(&["describe"][..], 0), (&[], 2)] {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let mut command = Command::new(env!("CARGO_BIN_EXE_firstorder"));
        command
            .args(words)
            .stdin(Stdio::null())
            .stdout(writer)
            .stderr(Stdio::piped());
        let output = Running::spawn(&mut command).output();

        assert_eq!(output.status.code(), Some(exit), "{words:?}");
        assert_eq!(output.stderr, b"", "{words:?}");
    }
}
