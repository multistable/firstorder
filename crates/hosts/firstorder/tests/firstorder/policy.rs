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

/// A made-up policy that holds is answered as the contract of `policy check` says, though its install has no engineer.
///
/// Scenario: the program checks a folder whose two boards are named apart, whose tag leads to grace, a person of the policy, and whose people are an owner and a reporter.
///
/// Expected behavior:
/// - it exits 0 with one line, which the committed schema admits;
/// - the line names the folder as its argument, and holds the three files read and no card.
#[test]
fn a_made_up_policy_that_holds_is_answered_as_its_contract_says() {
    let folder = folder("holds", "OPS", "grace@example.com");

    let (exit, answer) = checked(&folder);

    assert_eq!(exit, Some(0), "{answer}");
    assert!(admitted(&answer), "{answer}");
    assert_eq!(answer["args"], json!({"folder": folder.to_str().unwrap()}));
    assert_eq!(
        answer["result"],
        json!({"read": ["board.toml", "people.toml", "tags.toml"], "disagreeing": []})
    );
}

/// The program refuses a policy with what the board refuses in it: the boards' problems, and then a lead whom no person of the policy has.
///
/// Scenario: the program checks a folder whose second board repeats the first's prefix `FO`, and whose tag leads to nobody@example.com.
///
/// Expected behavior:
/// - it exits 6 with one line, the refusal `bad_policy`, which the committed schema admits;
/// - its problems are the second board's prefix, at its pointer, and then the tag's lead, at its pointer.
#[test]
fn what_the_board_refuses_in_a_made_up_policy_refuses_it() {
    let folder = folder("refused", "FO", "nobody@example.com");

    let (exit, answer) = checked(&folder);

    let at: Vec<(&Value, &Value)> = answer["error"]["details"]["problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|problem| (&problem["file"], &problem["pointer"]))
        .collect();
    assert_eq!(exit, Some(6), "{answer}");
    assert!(admitted(&answer), "{answer}");
    assert_eq!(answer["error"]["code"], json!("bad_policy"));
    assert_eq!(
        at,
        [
            (&json!("board.toml"), &json!("/board/1/prefix")),
            (&json!("tags.toml"), &json!("/tag/channel:night/route/lead")),
        ]
    );
}
