// SPDX-License-Identifier: Apache-2.0
//! `policy check`, run by the built program on a made-up policy's folder: the program's own judgements, against the contract.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use serde_json::{Value, json};

/// The schema of `policy check`, as the repository holds it.
const SCHEMA: &str = include_str!("../../../../../contracts/policy-check.json");

/// A made-up policy's `board.toml`: the board `fo`, then `ops`, whose prefix is `prefix`.
fn board(prefix: &str) -> String {
    format!(
        r#"
[[board]]
id = "fo"
prefix = "FO"
columns = [{{ name = "Inbox", role = "intake" }}]
reopen_within_days = 14
types = {{ bug = {{ gated = true }} }}

[[board]]
id = "ops"
prefix = "{prefix}"
columns = [{{ name = "Inbox", role = "intake" }}]
reopen_within_days = 14
types = {{ bug = {{ gated = true }} }}
"#
    )
}

/// A made-up policy's `people.toml`: an owner and a reporter, and no engineer.
const PEOPLE: &str = r#"
[[person]]
email = "grace@example.com"
name = "Grace"
role = "owner"

[[person]]
email = "alan@example.com"
name = "Alan"
role = "reporter"

[working]
days = ["monday", "tuesday", "wednesday", "thursday", "friday"]
zone = "Europe/London"

[reminders]
remind_after_working_days = 1
lead_after_working_days = 2
someone_else_after_working_days = 3
unseen_after_hours = 24
"#;

/// A made-up policy's `tags.toml`: `channel:night`, which leads to `lead` and lets the extension `night` set it and accept by creating.
fn tags(lead: &str) -> String {
    format!(
        r#"
[tag."channel:night"]
means = "Brought by last night's run."
group = "channel"
set_by = ["actor:night"]
route = {{ lead = "{lead}", cap_per_day = 5 }}
accept = {{ by = "creator", actors = ["night"] }}
"#
    )
}

/// Returns a folder of the test's own, named `name`, holding a made-up policy whose second board has `prefix` and whose tag leads to `lead`.
fn folder(name: &str, prefix: &str, lead: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("firstorder-policy-check")
        .join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("board.toml"), board(prefix)).unwrap();
    fs::write(folder.join("people.toml"), PEOPLE).unwrap();
    fs::write(folder.join("tags.toml"), tags(lead)).unwrap();
    folder
}

/// Runs `policy check` of `folder`, and returns its exit status and the one line that it printed, parsed, with nothing on standard error.
fn checked(folder: &PathBuf) -> (Option<i32>, Value) {
    let output = Command::new(env!("CARGO_BIN_EXE_firstorder"))
        .args(["policy", "check"])
        .arg(folder)
        .output()
        .unwrap();
    assert!(output.stderr.is_empty(), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    (output.status.code(), serde_json::from_str(&text).unwrap())
}

/// Returns whether the committed schema of `policy check` admits `answer`.
fn admitted(answer: &Value) -> bool {
    let schema: Value = serde_json::from_str(SCHEMA).unwrap();
    jsonschema::validator_for(&schema).unwrap().is_valid(answer)
}

/// The problems of a refusal, each as its file and its pointer, or `null` where it has none.
fn at(answer: &Value) -> Vec<(&Value, &Value)> {
    answer["error"]["details"]["problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|problem| (&problem["file"], &problem["pointer"]))
        .collect()
}

/// A made-up policy that holds is answered as the contract of `policy check` says, though its install has no engineer.
///
/// Scenario: the program checks a folder whose two boards are named apart, whose tag leads to grace, a person of the policy, and whose people are an owner and a reporter.
///
/// Expected behavior:
/// - it exits 0 with one line, which the committed schema admits;
/// - the line names the folder as its argument, holds the three files read and no card, and offers nothing to run next.
#[test]
fn a_made_up_policy_that_holds_is_answered_as_its_contract_says() {
    let folder = folder("holds", "OPS", "grace@example.com");

    let (exit, answer) = checked(&folder);

    assert_eq!(exit, Some(0), "{answer}");
    assert!(admitted(&answer), "{answer}");
    assert_eq!(
        answer,
        json!({
            "ok": true,
            "command": "firstorder policy check",
            "args": {"folder": folder.to_str().unwrap()},
            "result": {"read": ["board.toml", "people.toml", "tags.toml"], "disagreeing": []},
            "next_actions": [],
        })
    );
}

/// The program refuses a policy with what the board refuses in it, the boards' problems and then a lead whom no person of the policy has, and offers the same line again, its folder quoted.
///
/// Scenario: the program checks a folder named with a space, whose second board repeats the first's prefix `FO`, and whose tag leads to nobody@example.com.
///
/// Expected behavior:
/// - it exits 6 with one line, the refusal `bad_policy`, which the committed schema admits, with the folder as its argument;
/// - its problems are the second board's prefix, at its pointer, and then the tag's lead, at its pointer;
/// - its fix says to mend them, and it offers `policy check` of the same folder, between single quotes.
#[test]
fn what_the_board_refuses_in_a_made_up_policy_refuses_it() {
    let folder = folder("the refused", "FO", "nobody@example.com");
    let path = folder.to_str().unwrap();

    let (exit, answer) = checked(&folder);

    assert_eq!(exit, Some(6), "{answer}");
    assert!(admitted(&answer), "{answer}");
    assert_eq!(answer["error"]["code"], json!("bad_policy"));
    assert_eq!(answer["args"], json!({"folder": path}));
    assert_eq!(
        at(&answer),
        [
            (&json!("board.toml"), &json!("/board/1/prefix")),
            (&json!("tags.toml"), &json!("/tag/channel:night/route/lead")),
        ]
    );
    assert_eq!(
        answer["fix"],
        json!("Mend each problem in `details`, then check the policy again.")
    );
    assert_eq!(
        answer["next_actions"][0]["command"],
        json!(format!("firstorder policy check '{path}'"))
    );
}

/// A policy that does not read is refused by its reading alone: what the board would refuse in it is never said.
///
/// Scenario: the program checks a folder whose `board.toml` repeats the prefix `FO`, with `people.toml`, `notes.txt`, and no `tags.toml`.
///
/// Expected behavior:
/// - it exits 6 with the refusal `bad_policy`, which the committed schema admits;
/// - its problems are `tags.toml`, missing, and then `notes.txt`, none of the policy's files, and no board's prefix.
#[test]
fn a_policy_that_does_not_read_is_refused_by_its_reading_alone() {
    let folder = folder("does-not-read", "FO", "nobody@example.com");
    fs::remove_file(folder.join("tags.toml")).unwrap();
    fs::write(folder.join("notes.txt"), "Ask grace first.\n").unwrap();

    let (exit, answer) = checked(&folder);

    assert_eq!(exit, Some(6), "{answer}");
    assert!(admitted(&answer), "{answer}");
    assert_eq!(answer["error"]["code"], json!("bad_policy"));
    assert_eq!(
        at(&answer),
        [
            (&json!("tags.toml"), &Value::Null),
            (&json!("notes.txt"), &Value::Null),
        ]
    );
}

/// An entry of the folder that is no file of UTF-8 text is refused before the policy is read, each at its name.
///
/// Scenario: the program checks a folder of the three files, whose `board.toml` repeats the prefix `FO`, with a folder `drafts` and `notes.bin`, whose one byte 0xE9 is no UTF-8.
///
/// Expected behavior:
/// - it exits 6 with the refusal `bad_policy`, which the committed schema admits, and two problems, each of an entry as a whole;
/// - the first says that `drafts` cannot be read as a file, and the second that `notes.bin` is no UTF-8 text; no board's prefix is said.
#[test]
fn an_entry_that_is_no_file_of_text_is_refused_before_the_policy_is_read() {
    let folder = folder("no-text", "FO", "nobody@example.com");
    fs::create_dir(folder.join("drafts")).unwrap();
    fs::write(folder.join("notes.bin"), [0xE9]).unwrap();

    let (exit, answer) = checked(&folder);

    let problems = answer["error"]["details"]["problems"].as_array().unwrap();
    let said: Vec<(&Value, &Value)> = problems
        .iter()
        .map(|problem| (&problem["file"], &problem["location"]))
        .collect();
    assert_eq!(exit, Some(6), "{answer}");
    assert!(admitted(&answer), "{answer}");
    assert_eq!(
        said,
        [
            (&json!("drafts"), &json!("whole")),
            (&json!("notes.bin"), &json!("whole")),
        ]
    );
    let first = problems[0]["message"].as_str().unwrap();
    assert!(
        first.starts_with("The entry cannot be read as a file: "),
        "{first}"
    );
    assert_eq!(
        problems[1]["message"],
        json!("The file is no UTF-8 text, and a policy file is TOML, which is.")
    );
}

/// A folder that cannot be read holds none of the policy's files, and each problem says that the folder itself could not be read.
///
/// Scenario: the program checks a folder that is not there.
///
/// Expected behavior:
/// - it exits 6 with the refusal `bad_policy`, which the committed schema admits;
/// - its problems are `board.toml`, `people.toml` and `tags.toml`, each as a whole, in that order;
/// - each says that the file is missing since that folder cannot be read, and so does the refusal's message, of the first.
#[test]
fn a_folder_that_cannot_be_read_says_so_in_each_problem() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("firstorder-policy-check")
        .join("not-there");
    let path = folder.to_str().unwrap();

    let (exit, answer) = checked(&folder);

    let since = format!("The file is missing, since the folder `{path}` cannot be read: ");
    let problems = answer["error"]["details"]["problems"].as_array().unwrap();
    let files: Vec<&Value> = problems.iter().map(|problem| &problem["file"]).collect();
    assert_eq!(exit, Some(6), "{answer}");
    assert!(admitted(&answer), "{answer}");
    assert_eq!(files, ["board.toml", "people.toml", "tags.toml"]);
    assert!(
        problems.iter().all(|problem| problem["location"] == "whole"
            && problem["message"].as_str().unwrap().starts_with(&since)),
        "{answer}"
    );
    let message = answer["error"]["message"].as_str().unwrap();
    assert!(
        message.starts_with(&format!(
            "The policy has 3 problems, each in `details`; the first is at `board.toml`: {since}"
        )),
        "{message}"
    );
}
