// SPDX-License-Identifier: Apache-2.0
//! The built program, run as a caller runs it; in `cards::http`, the client's transport against a listener of the test's own; in `attempts`, the program that stands in for this one in a runner's tests, held to flow's table of an attempt; and in `asked`, access's check of a permission, held to the board's table of what each command asks. In `launched`, the launcher for a machine, over processes of the tests' own, which this program supervises, and a runner's calls of a cluster, against a listener of the test's own.

#[cfg(test)]
mod asked;
#[cfg(test)]
mod attempts;
#[cfg(test)]
#[path = "../shared/by_hand.rs"]
mod by_hand;
#[cfg(test)]
mod calls;
#[cfg(test)]
#[path = "../../../../utils/pg/tests/shared/captured.rs"]
mod captured;
#[cfg(test)]
mod cards;
#[cfg(test)]
mod cases;
#[cfg(test)]
mod database;
#[cfg(test)]
mod doctor;
#[cfg(test)]
mod endpoints;
#[cfg(test)]
#[path = "../shared/handed.rs"]
mod handed;
#[cfg(test)]
mod killed;
#[cfg(test)]
mod launched;
#[cfg(test)]
mod logged;
#[cfg(test)]
#[path = "../shared/mounts.rs"]
mod mounts;
#[cfg(test)]
mod organisations;
#[cfg(test)]
mod policy;
#[cfg(test)]
mod quiet;
#[cfg(test)]
mod read;
#[cfg(test)]
mod refusals;
#[cfg(test)]
mod replay;
#[cfg(test)]
mod running;
#[cfg(test)]
#[path = "../shared/schema.rs"]
mod schema;
#[cfg(test)]
mod serve;
#[cfg(test)]
mod served_engine;
#[cfg(test)]
#[path = "../shared/shaped.rs"]
mod shaped;
#[cfg(test)]
#[path = "../shared/signed.rs"]
mod signed;
#[cfg(test)]
mod skill;
#[cfg(test)]
#[path = "../shared/unreached.rs"]
mod unreached;
#[cfg(test)]
mod up;

use std::process::Output;

use serde_json::{Value, json};

use crate::running::{Running, line, program};
use crate::schema::admitted;

/// The schema of `describe`, as the repository holds it.
const SCHEMA: &str = include_str!("../../../../../contracts/describe.json");

/// The schema of what the program run with no word, or with a group's words, answers, as the repository holds it.
const LISTING: &str = include_str!("../../../../../contracts/listing.json");

/// Runs the program with `words` to its end, within the wait of [`running`].
fn run(words: &[&str]) -> Output {
    Running::spawn(&mut program(words)).output()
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
    assert!(admitted(SCHEMA, &answer));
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

/// The program run with no word lists its groups and commands, the lowest level first, and says how many it leaves out, which it lists too where it is asked for each.
///
/// Scenario: the program is run with no word, with `--detail full` alone, and with the words of the first group that it lists.
///
/// Expected behavior:
/// - each exits 0 with one line, which the committed schema of a listing admits;
/// - the first lists `describe`, `search`, `up`, `doctor` and the groups `card` and `ask`, each of level 0, then the groups `repository` and `skill`, each of level 1, and `org`, `token` and `feed`, each of level 2, and says that eight more there are;
/// - the second lists those, and then what those who run the program meet, each of level 3, `serve`, `smoke` and the groups `policy` and `pool` among them, and says that there are no more;
/// - the group's lists `card create`, with its sentence.
#[test]
fn the_program_with_no_word_lists_its_groups() {
    let [short, full, card] = [&[][..], &["--detail", "full"], &["card"]].map(|words| {
        let output = run(words);
        let answer = line(&output).unwrap();
        assert_eq!(output.status.code(), Some(0), "{answer}");
        assert!(admitted(LISTING, &answer), "{answer}");
        answer
    });
    let said = |answer: &Value| {
        let entries = answer["result"]["listed"].as_array().unwrap().iter();
        let listed: Vec<Value> = entries
            .map(|entry| json!([entry["words"], entry["level"]]))
            .collect();
        (listed, answer["result"]["more"].clone())
    };

    assert_eq!(short["command"], json!("firstorder"));
    let first = [
        json!(["describe", 0]),
        json!(["search", 0]),
        json!(["up", 0]),
        json!(["doctor", 0]),
        json!(["card", 0]),
        json!(["ask", 0]),
        json!(["repository", 1]),
        json!(["skill", 1]),
        json!(["org", 2]),
        json!(["token", 2]),
        json!(["feed", 2]),
    ];
    let rest = [
        json!(["dev", 3]),
        json!(["migrate", 3]),
        json!(["automation", 3]),
        json!(["permission", 3]),
        json!(["policy", 3]),
        json!(["serve", 3]),
        json!(["pool", 3]),
        json!(["smoke", 3]),
    ];
    assert_eq!(said(&short), (first.to_vec(), json!(8)));
    assert_eq!(said(&full), ([&first[..], &rest].concat(), json!(0)));
    assert_eq!(card["result"]["listed"][0]["words"], json!("card create"));
    assert!(card["result"]["listed"][0]["says"].is_string());
}

/// A line that is no command is refused, and the refusal holds the command to run.
///
/// Scenario: the program is run with a word that is no command, and with a word too many.
///
/// Expected behavior:
/// - each exits 2 with one line, which the committed schema admits;
/// - the command that it offers next exits 0.
#[test]
fn another_line_is_refused_with_what_to_run() {
    for words in [&["descibe"][..], &["describe", "more"]] {
        let output = run(words);
        let answer = line(&output).unwrap();

        assert_eq!(output.status.code(), Some(2), "{words:?}");
        assert!(admitted(SCHEMA, &answer), "{words:?}");
        assert_eq!(answer["error"]["code"], json!("usage"));
        let next = answer["next_actions"][0]["command"].as_str().unwrap();
        let next: Vec<_> = next.split(' ').skip(1).collect();
        assert_eq!(run(&next).status.code(), Some(0), "{words:?}");
    }
}

/// The schema refuses an answer that the program never gives.
///
/// Scenario: the answer of `describe` and the refusal of a word that is no command are each planted with one fault at a time: `ok` turned over, the result or the error taken out, and the one put in beside the other.
///
/// Expected behavior:
/// - the schema admits none of them.
#[test]
fn the_schema_refuses_a_planted_answer() {
    let answer = line(&run(&["describe"])).unwrap();
    let refusal = line(&run(&["descibe"])).unwrap();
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
        assert!(!admitted(SCHEMA, &planted), "{planted}");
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
    let refusal = line(&run(&["descibe"])).unwrap();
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

        assert!(admitted(SCHEMA, &filled), "{place} {field}");
        assert!(!admitted(SCHEMA, &nulled), "{place} {field}");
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
    let refusal = line(&run(&["descibe"])).unwrap();

    for newer in [
        with(&refusal, "/error", "code", &json!("not_thought_of_yet")).unwrap(),
        with(&answer, "/result", "rows", &json!(["attic"])).unwrap(),
        with(&answer, "/result", "contexts", &json!(["weather"])).unwrap(),
        with(&answer, "/result", "layers", &json!(["cellar"])).unwrap(),
        with(&answer, "", "took", &json!(3)).unwrap(),
        with(&refusal, "", "took", &json!(3)).unwrap(),
    ] {
        assert!(admitted(SCHEMA, &newer), "{newer}");
    }
}

/// A caller that closes the output early is no fault.
///
/// Scenario: the program is run with an output whose reader is closed already, once with `describe` and once with a word that is no command.
///
/// Expected behavior:
/// - it exits 0 and 2, as it does when its line is read;
/// - standard error holds nothing.
#[test]
fn a_closed_output_ends_the_program_quietly() {
    for (words, exit) in [(&["describe"][..], 0), (&["descibe"], 2)] {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let mut command = program(words);
        command.stdout(writer);
        let output = Running::spawn(&mut command).output();

        assert_eq!(output.status.code(), Some(exit), "{words:?}");
        assert_eq!(output.stderr, b"", "{words:?}");
    }
}
