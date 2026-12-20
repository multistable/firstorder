// SPDX-License-Identifier: Apache-2.0
//! `policy check`: a policy read from the files of its folder, with judgements that stand in for the contexts'.

use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;

use firstorder_cli::{Judgements, Ruled, Rules, run};
use serde_json::{Value, json};
use wire::policy::{Location, Policy, Problem};

/// Rules that `policy check` never asks.
struct NoRules;

impl Rules for NoRules {
    fn answer(&self, _: &str, _: &Value) -> Ruled {
        Ruled::NoSuchRule
    }
}

/// Judgements that stand in for the contexts': each answers the problems that the test gave it, and keeps the id of each board of each policy that it is asked to judge.
struct StandIn {
    /// What it answers.
    problems: Vec<Problem>,
    /// The boards' ids of the policies that it was asked to judge, in their order.
    asked: RefCell<Vec<String>>,
}

impl StandIn {
    /// Returns judgements that answer `problems`.
    fn answering(problems: Vec<Problem>) -> Self {
        Self {
            problems,
            asked: RefCell::new(Vec::new()),
        }
    }
}

impl Judgements for StandIn {
    fn judge(&self, policy: &Policy) -> Vec<Problem> {
        let ids = policy.boards.board.iter().map(|board| board.id.to_string());
        self.asked.borrow_mut().extend(ids);
        self.problems.clone()
    }
}

/// A policy's `board.toml`: the board `fo`.
const BOARD: &str = r#"
[[board]]
id = "fo"
prefix = "FO"
columns = [{ name = "Inbox", role = "intake" }]
reopen_within_days = 14
types = { bug = { gated = true } }
"#;

/// A policy's `people.toml`: an owner alone, so no engineer.
const PEOPLE: &str = r#"
[[person]]
email = "grace@example.com"
name = "Grace"
role = "owner"

[working]
days = ["monday", "tuesday", "wednesday", "thursday", "friday"]
zone = "Europe/London"

[reminders]
remind_after_working_days = 1
lead_after_working_days = 2
someone_else_after_working_days = 3
unseen_after_hours = 24
"#;

/// A policy's `tags.toml`: one tag of no effect.
const TAGS: &str = r#"
[tag.good-first]
means = "A small change for a newcomer."
"#;

/// Returns a folder of the tests' own, named `name`, made empty, and holding each of `files`, its bytes under its name.
fn folder(name: &str, files: &[(&str, &[u8])]) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("policy-check")
        .join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    fs::create_dir_all(&folder).unwrap();
    for (file, bytes) in files {
        fs::write(folder.join(file), bytes).unwrap();
    }
    folder
}

/// The three files of a policy that holds.
const HOLDS: [(&str, &[u8]); 3] = [
    ("board.toml", BOARD.as_bytes()),
    ("people.toml", PEOPLE.as_bytes()),
    ("tags.toml", TAGS.as_bytes()),
];

/// Runs the words of `line`, parted by a space, then `after`, if any, as one word, with `judgements`; and returns the exit status and the one line printed, parsed.
fn answered(line: &str, after: Option<&str>, judgements: &StandIn) -> (u8, Value) {
    let mut words: Vec<_> = line.split(' ').map(Into::into).collect();
    words.extend(after.map(Into::into));
    let mut output = Vec::new();
    let exit = run(
        &words,
        "1.2.3",
        &NoRules,
        judgements,
        std::io::empty(),
        &mut output,
    )
    .unwrap();
    let text = String::from_utf8(output).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    (exit, serde_json::from_str(&text).unwrap())
}

/// A policy that reads, and that the contexts refuse nothing in, is answered with the files read, and lists no card.
///
/// Scenario: a folder holds a policy's three files, whose people have no engineer; the contexts refuse nothing.
///
/// Expected behavior:
/// - the answer names the command and the folder as its argument, and holds the three files in their order and no card that disagrees;
/// - nothing is offered to run next, and the exit is 0;
/// - the contexts were asked to judge the policy of the board `fo`, once.
#[test]
fn a_policy_that_holds_is_answered_with_the_files_read() {
    let folder = folder("holds", &HOLDS);
    let path = folder.to_str().unwrap();
    let judgements = StandIn::answering(Vec::new());

    let (exit, said) = answered("policy check", Some(path), &judgements);

    assert_eq!(
        said,
        json!({
            "ok": true,
            "command": "firstorder policy check",
            "args": {"folder": path},
            "result": {"read": ["board.toml", "people.toml", "tags.toml"], "disagreeing": []},
            "next_actions": [],
        })
    );
    assert_eq!(exit, 0);
    assert_eq!(*judgements.asked.borrow(), ["fo"]);
}

/// What the contexts refuse in a policy that reads refuses it, with their problems in their order, and offers the same line again, its folder quoted where a shell would part it.
///
/// Scenario: the policy that holds stands in a folder whose name holds a space; the contexts refuse two things in it.
///
/// Expected behavior:
/// - the answer is the refusal `bad_policy`, with the folder as its argument, and the two problems in their order in its details;
/// - its fix says to mend them, and what it offers to run next is `policy check` of the same folder, between single quotes;
/// - the exit is 6.
#[test]
fn what_the_contexts_refuse_refuses_the_policy() {
    let folder = folder("the policy", &HOLDS);
    let path = folder.to_str().unwrap();
    let problems = vec![
        Problem::new(
            "board.toml",
            Location::value(&["board", "0", "id"]),
            "Two boards have the id.",
        ),
        Problem::new("tags.toml", Location::Whole, "A lead is no person."),
    ];
    let judgements = StandIn::answering(problems);

    let (exit, said) = answered("policy check", Some(path), &judgements);

    assert_eq!(said["error"]["code"], "bad_policy");
    assert_eq!(said["args"], json!({"folder": path}));
    assert_eq!(
        said["error"]["details"]["problems"],
        json!([
            {"file": "board.toml", "location": "value", "pointer": "/board/0/id", "message": "Two boards have the id."},
            {"file": "tags.toml", "location": "whole", "message": "A lead is no person."},
        ])
    );
    assert_eq!(
        said["fix"],
        "Mend each problem in `details`, then check the policy again."
    );
    assert_eq!(
        said["next_actions"][0]["command"],
        format!("firstorder policy check '{path}'")
    );
    assert_eq!(exit, 6);
}

/// A policy that does not read is refused by its reading, and the contexts never judge it.
///
/// Scenario: a folder holds `board.toml` and `people.toml` of the policy that holds, `notes.txt`, and no `tags.toml`.
///
/// Expected behavior:
/// - the refusal `bad_policy` says that `tags.toml` is missing, and that `notes.txt` is none of the policy's files, in that order;
/// - the exit is 6, and the contexts were asked nothing.
#[test]
fn a_policy_that_does_not_read_is_refused_and_never_judged() {
    let [board, people, _] = HOLDS;
    let folder = folder(
        "does-not-read",
        &[board, people, ("notes.txt", b"Ask grace first.\n")],
    );
    let judgements = StandIn::answering(Vec::new());

    let (exit, said) = answered("policy check", folder.to_str(), &judgements);

    let problems = &said["error"]["details"]["problems"];
    assert_eq!(said["error"]["code"], "bad_policy");
    assert_eq!(problems[0]["file"], "tags.toml");
    assert_eq!(problems[1]["file"], "notes.txt");
    assert_eq!(problems.as_array().unwrap().len(), 2);
    assert_eq!(exit, 6);
    assert!(judgements.asked.borrow().is_empty());
}

/// An entry of the folder that is no file of UTF-8 text is refused before the policy is read, each at its name.
///
/// Scenario: a folder holds the policy that holds, a folder `drafts`, and `notes.bin`, whose one byte 0xE9 is no UTF-8.
///
/// Expected behavior:
/// - the refusal `bad_policy` says `drafts`, which cannot be read as a file, and then `notes.bin`, which is no UTF-8 text, each of it whole;
/// - the exit is 6, and the contexts were asked nothing.
#[test]
fn an_entry_that_is_no_file_of_text_is_refused_before_the_policy_is_read() {
    let [board, people, tags] = HOLDS;
    let folder = folder("no-text", &[board, people, tags, ("notes.bin", &[0xE9])]);
    fs::create_dir(folder.join("drafts")).unwrap();
    let judgements = StandIn::answering(Vec::new());

    let (exit, said) = answered("policy check", folder.to_str(), &judgements);

    let problems = said["error"]["details"]["problems"].as_array().unwrap();
    let message = |at: usize| problems[at]["message"].as_str().unwrap();
    assert_eq!(said["error"]["code"], "bad_policy");
    assert_eq!(problems.len(), 2);
    assert_eq!(
        (&problems[0]["file"], &problems[0]["location"]),
        (&json!("drafts"), &json!("whole"))
    );
    assert!(
        message(0).starts_with("The entry cannot be read as a file: "),
        "{}",
        message(0)
    );
    assert_eq!(
        (&problems[1]["file"], message(1)),
        (
            &json!("notes.bin"),
            "The file is no UTF-8 text, and a policy file is TOML, which is."
        )
    );
    assert_eq!(exit, 6);
    assert!(judgements.asked.borrow().is_empty());
}

/// A folder that cannot be read holds none of the policy's files, and each problem says that the folder itself could not be read.
///
/// Scenario: `policy check` is given a folder that is not there.
///
/// Expected behavior:
/// - the refusal `bad_policy` says each of `board.toml`, `people.toml` and `tags.toml`, as a whole, in that order;
/// - each problem, and the refusal's message, say that the file is missing since that folder cannot be read;
/// - what it offers to run next is the same line, its folder unquoted, and the exit is 6.
#[test]
fn a_folder_that_cannot_be_read_says_so_in_each_problem() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("policy-check")
        .join("not-there");
    let path = folder.to_str().unwrap();
    let judgements = StandIn::answering(Vec::new());

    let (exit, said) = answered("policy check", Some(path), &judgements);

    let problems = said["error"]["details"]["problems"].as_array().unwrap();
    let since = format!("The file is missing, since the folder `{path}` cannot be read: ");
    let files: Vec<&Value> = problems.iter().map(|problem| &problem["file"]).collect();
    assert_eq!(files, ["board.toml", "people.toml", "tags.toml"]);
    assert!(
        problems.iter().all(|problem| problem["location"] == "whole"
            && problem["message"].as_str().unwrap().starts_with(&since)),
        "{problems:?}"
    );
    let first = format!(
        "The policy has 3 problems, each in `details`; the first is at `board.toml`: {since}"
    );
    assert!(
        said["error"]["message"]
            .as_str()
            .unwrap()
            .starts_with(&first),
        "{said}"
    );
    assert_eq!(
        said["next_actions"][0]["command"],
        format!("firstorder policy check {path}")
    );
    assert_eq!(exit, 6);
}

/// A line that gives `policy check` no folder, or more than one, is refused as a wrong command line, before anything is read.
///
/// Scenario: `policy check` is given no word, and then two folders that both hold the policy that holds.
///
/// Expected behavior:
/// - each is refused `usage`, naming `policy check` as the command, with no argument;
/// - what each offers to run next is `describe`, and each exits 2;
/// - the contexts were asked nothing.
#[test]
fn a_line_that_names_no_one_folder_is_refused_before_anything_is_read() {
    let one = folder("first", &HOLDS);
    let two = folder("second", &HOLDS);
    let both = format!("{} {}", one.to_str().unwrap(), two.to_str().unwrap());
    let judgements = StandIn::answering(Vec::new());

    let met = [
        answered("policy check", None, &judgements),
        answered(&format!("policy check {both}"), None, &judgements),
    ];

    for (exit, said) in met {
        assert_eq!(said["error"]["code"], "usage", "{said}");
        assert_eq!(said["command"], "firstorder policy check");
        assert!(said.get("args").is_none(), "{said}");
        assert_eq!(said["next_actions"][0]["command"], "firstorder describe");
        assert_eq!(exit, 2);
    }
    assert!(judgements.asked.borrow().is_empty());
}
