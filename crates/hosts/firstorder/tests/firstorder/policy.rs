// SPDX-License-Identifier: Apache-2.0
//! `policy check`, run by the built program on a made-up policy's folder: the program's own judgements, against the contract.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use serde_json::{Value, json};

use crate::running::{ended, program};
use crate::schema::admitted;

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
"#;

/// A made-up policy's `tags.toml`: `channel-night`, which leads to `lead` and lets the extension `night` set it and accept by creating; and `paused` and `quarantined`, each of which holds turns.
fn tags(lead: &str) -> String {
    format!(
        r#"
[tag.paused]
means = "Paused by a person."
hold = {{ what = "turns" }}

[tag.quarantined]
means = "Put aside until an engineer has looked."
hold = {{ what = "turns" }}

[tag.channel-night]
means = "Brought by last night's run."
group = "channel"
set_by = ["actor:night"]
route = {{ lead = "{lead}", cap_per_day = 5 }}
accept = {{ by = "creator", actors = ["night"] }}
"#
    )
}

/// Returns a folder of the test's own, named `name`, holding the made-up policy that the built program's tests make an organisation with, whose second board has `prefix` and whose tag leads to `lead`. The engine's tests take the other, in `tests/shared/policy.rs`.
pub(crate) fn folder(name: &str, prefix: &str, lead: &str) -> PathBuf {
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

/// A made-up policy's `repositories.toml`, in the order in which a change lands: `acme/Web.site`, whose entry gives each key and the id `site`; and `acme/core`, whose entry gives its name alone.
const REPOSITORIES: &str = r#"
[[repository]]
id = "site"
forge_id = 870214563
name = "acme/Web.site"
required = ["ci-ok"]
merge = "queue"
applied_by = "apply/"

[[repository]]
name = "acme/core"
"#;

/// Returns the folder `name` of the policy that most tests take of [`folder`], which lists the repositories `site` and `core` besides.
pub(crate) fn with_repositories(name: &str) -> PathBuf {
    let policy = folder(name, "OPS", "grace@example.com");
    fs::write(policy.join("repositories.toml"), REPOSITORIES).unwrap();
    policy
}

/// Runs `policy check` of `folder` to its end, within the wait of [`crate::running`], and returns its exit status and the one line that it printed, parsed, with nothing on standard error.
fn checked(folder: &PathBuf) -> (Option<i32>, Value) {
    ended(program(&["policy", "check"]).arg(folder))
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
/// - the line names the folder as its argument, holds the three files read, and not `repositories.toml`, which the folder does not hold, and no card, and offers nothing to run next.
#[test]
fn a_made_up_policy_that_holds_is_answered_as_its_contract_says() {
    let folder = folder("holds", "OPS", "grace@example.com");

    let (exit, answer) = checked(&folder);

    assert_eq!(exit, Some(0), "{answer}");
    assert!(admitted(SCHEMA, &answer), "{answer}");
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
    assert!(admitted(SCHEMA, &answer), "{answer}");
    assert_eq!(answer["error"]["code"], json!("bad_policy"));
    assert_eq!(answer["args"], json!({"folder": path}));
    assert_eq!(
        at(&answer),
        [
            (&json!("board.toml"), &json!("/board/1/prefix")),
            (&json!("tags.toml"), &json!("/tag/channel-night/route/lead")),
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

/// The program refuses a policy with what landing refuses in it after the board's problems, and lists `repositories.toml` among the files read where the folder holds it.
///
/// Scenario: the program checks a folder whose second board repeats the first's prefix `FO`, and whose `repositories.toml` names `multistable/firstorder` twice; then the same folder with the second board's prefix `OPS` and a `repositories.toml` that names the repository once.
///
/// Expected behavior:
/// - the first exits 6, and its problems are the second board's prefix and then the second entry's name, each at its pointer;
/// - the second exits 0, and lists the four files read, `repositories.toml` last.
#[test]
fn what_landing_refuses_follows_the_boards_and_its_file_is_read_where_it_is() {
    let entry = "[[repository]]\nname = \"multistable/firstorder\"\nrequired = [\"ci-ok\"]\nmerge = \"queue\"\n";
    let refused = folder("landing refused", "FO", "grace@example.com");
    fs::write(refused.join("repositories.toml"), entry.repeat(2)).unwrap();
    let holds = folder("landing holds", "OPS", "grace@example.com");
    fs::write(holds.join("repositories.toml"), entry).unwrap();

    let (refused_exit, refused) = checked(&refused);
    let (holds_exit, holds) = checked(&holds);

    assert_eq!(refused_exit, Some(6), "{refused}");
    assert_eq!(
        at(&refused),
        [
            (&json!("board.toml"), &json!("/board/1/prefix")),
            (&json!("repositories.toml"), &json!("/repository/1/name")),
        ]
    );
    assert_eq!(holds_exit, Some(0), "{holds}");
    assert!(admitted(SCHEMA, &holds), "{holds}");
    assert_eq!(
        holds["result"]["read"],
        json!([
            "board.toml",
            "people.toml",
            "tags.toml",
            "repositories.toml"
        ])
    );
}

/// The line that a refusal offers again quotes a folder that holds an apostrophe so that a shell reads it back as that folder.
///
/// Scenario: the program checks a folder named `it's here`, whose second board repeats the first's prefix `FO`; the folder of the line that it offers is then read back by `sh`.
///
/// Expected behavior:
/// - the line offered is `policy check` of the folder between single quotes, its apostrophe written as `'\''`;
/// - `sh` reads that folder back as the folder checked.
#[test]
fn a_folder_with_an_apostrophe_is_offered_again_as_a_shell_reads_it_back() {
    let folder = folder("it's here", "FO", "grace@example.com");
    let path = folder.to_str().unwrap();
    let above = folder.parent().unwrap().to_str().unwrap();

    let (_, answer) = checked(&folder);

    let offered = answer["next_actions"][0]["command"].as_str().unwrap();
    assert_eq!(
        offered,
        format!("firstorder policy check '{above}/it'\\''s here'")
    );
    let quoted = offered.strip_prefix("firstorder policy check ").unwrap();
    let read_back = Command::new("sh")
        .args(["-c", &format!("printf %s {quoted}")])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8(read_back.stdout).unwrap(), path);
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
    assert!(admitted(SCHEMA, &answer), "{answer}");
    assert_eq!(answer["error"]["code"], json!("bad_policy"));
    assert_eq!(
        at(&answer),
        [
            (&json!("tags.toml"), &Value::Null),
            (&json!("notes.txt"), &Value::Null),
        ]
    );
}

/// The two tables that `people.toml` held in its older shape, which required both: each one's text, and what the program says of it, which is where what it said is written now.
const OLDER_TABLES: [(&str, &str); 2] = [
    (
        "[working]\ndays = [\"monday\", \"thursday\"]\nzone = \"Europe/London\"\n",
        "The table `[working]` is not read here: write its `days` in `settings.toml` as `working_days`, and its `zone` there as `zone`.",
    ),
    (
        "[reminders]\nunseen_after_hours = 6\n",
        "The table `[reminders]` is not read here: `settings.toml` has `unseen_ask_after_hours` in the place of its `unseen_after_hours`, and counts other hours by it, those after which an ask that nobody was shown passes to its card's engineer.",
    ),
];

/// A `people.toml` of the older shape is refused one of its two tables at a check, at that table's line, and told where to write what the table said, so that whoever follows the refusal loses no setting.
///
/// Scenario: the program checks a policy that holds but for its `people.toml`, written whole in the older shape: after its people, `[working]` sets the days and the zone, and `[reminders]` sets `unseen_after_hours`. The table that it names is then taken out and the policy checked again, until none is left; and last with a `settings.toml` that says what the two sentences ask for.
///
/// Expected behavior:
/// - each of the first two checks exits 6 with the refusal `bad_policy`, which the committed schema admits;
/// - its one problem is at `people.toml`, at the line of one of the two tables, and says which keys of `settings.toml` take the place of that table's. Which of the two comes first is the order in which the TOML reader takes a file's keys, by name or as written, and not the program's to say;
/// - the last check exits 0, with `settings.toml` among the files that it read.
#[test]
fn a_people_file_of_the_older_shape_is_refused_one_table_at_a_check() {
    let folder = folder("older-people", "OPS", "grace@example.com");
    let mut left = OLDER_TABLES.to_vec();

    while !left.is_empty() {
        let tables: Vec<&str> = left.iter().map(|(table, _)| *table).collect();
        let older = format!("{PEOPLE}\n{}", tables.join("\n"));
        fs::write(folder.join("people.toml"), &older).unwrap();

        let (exit, answer) = checked(&folder);

        let problems = &answer["error"]["details"]["problems"];
        let told = left
            .iter()
            .position(|(_, said)| problems[0]["message"] == *said);
        let (table, said) = left.remove(told.unwrap_or_else(|| panic!("{answer}")));
        let before = older.split_once(table).unwrap().0;
        assert_eq!(exit, Some(6), "{answer}");
        assert!(admitted(SCHEMA, &answer), "{answer}");
        assert_eq!(answer["error"]["code"], json!("bad_policy"));
        assert_eq!(
            problems,
            &json!([{
                "file": "people.toml",
                "location": "text",
                "line": before.lines().count() + 1,
                "column": 2,
                "message": said,
            }])
        );
    }

    fs::write(folder.join("people.toml"), PEOPLE).unwrap();
    fs::write(
        folder.join("settings.toml"),
        "working_days = [\"monday\", \"thursday\"]\nzone = \"Europe/London\"\nunseen_ask_after_hours = 6\n",
    )
    .unwrap();
    let (exit, answer) = checked(&folder);
    assert_eq!(exit, Some(0), "{answer}");
    let read = answer["result"]["read"].as_array().unwrap();
    assert!(read.contains(&json!("settings.toml")), "{answer}");
}

/// The policy's reading's sentence of a name that is none of the policy's files.
const NONE_OF_THEM: &str = "No file of the policy has this name: its files are `board.toml`, `people.toml`, `tags.toml`, `repositories.toml`, `limits.toml`, `settings.toml` and `kinds.toml`.";

/// An entry whose name is none of the policy's files is told by its name, whatever it holds, and a name that begins with a dot is one such name.
///
/// Scenario: the program checks a folder of a policy that holds, beside `.hidden`, whose bytes 0xE9 0x00 are no UTF-8, a folder `drafts`, and `notes.txt`.
///
/// Expected behavior:
/// - it exits 6 with the refusal `bad_policy`, which the committed schema admits;
/// - its problems are `.hidden`, `drafts` and `notes.txt`, in the byte order of their names, each as a whole, each saying that no file of the policy has its name.
#[test]
fn an_entry_that_is_none_of_the_policy_files_is_told_by_its_name() {
    let folder = folder("beside", "OPS", "grace@example.com");
    fs::write(folder.join(".hidden"), [0xE9, 0x00]).unwrap();
    fs::create_dir(folder.join("drafts")).unwrap();
    fs::write(folder.join("notes.txt"), "Ask grace first.\n").unwrap();

    let (exit, answer) = checked(&folder);

    let none = |name: &str| json!({"file": name, "location": "whole", "message": NONE_OF_THEM});
    assert_eq!(exit, Some(6), "{answer}");
    assert!(admitted(SCHEMA, &answer), "{answer}");
    assert_eq!(
        answer["error"]["details"]["problems"],
        json!([none(".hidden"), none("drafts"), none("notes.txt")])
    );
}

/// An entry that is none of the policy's files, and holds no text, is told in the same run as a policy file that does not parse.
///
/// Scenario: the program checks a folder whose `board.toml` stops in its first table's name, beside `.hidden`, whose bytes are no UTF-8.
///
/// Expected behavior:
/// - it exits 6 with the refusal `bad_policy`, which the committed schema admits;
/// - its problems are `board.toml`, at the line and the column where its reading stopped, and then `.hidden`, as a whole, whose name is none of the policy's.
#[test]
fn a_stray_entry_is_told_beside_a_policy_file_that_does_not_parse() {
    let folder = folder("stray-and-broken", "OPS", "grace@example.com");
    fs::write(folder.join("board.toml"), "[[board]\n").unwrap();
    fs::write(folder.join(".hidden"), [0xE9, 0x00]).unwrap();

    let (exit, answer) = checked(&folder);

    let problems = &answer["error"]["details"]["problems"];
    assert_eq!(exit, Some(6), "{answer}");
    assert!(admitted(SCHEMA, &answer), "{answer}");
    assert_eq!(
        (&problems[0]["file"], &problems[0]["location"]),
        (&json!("board.toml"), &json!("text"))
    );
    assert_eq!(
        (&problems[1]["file"], &problems[1]["message"]),
        (&json!(".hidden"), &json!(NONE_OF_THEM))
    );
    assert_eq!(problems.as_array().unwrap().len(), 2, "{answer}");
}

/// A policy file that cannot be read as a file of UTF-8 text is told as that, each at its name, in the order of the policy files.
///
/// Scenario: the program checks a folder whose `people.toml` is the byte 0xE9, no UTF-8, and whose `tags.toml` is a folder.
///
/// Expected behavior:
/// - it exits 6 with the refusal `bad_policy`, which the committed schema admits, and two problems, each of its file as a whole;
/// - the first says that `people.toml` is no UTF-8 text, and the second that `tags.toml` cannot be read.
#[test]
fn a_policy_file_that_is_no_text_is_told_as_that() {
    let folder = folder("no-text", "OPS", "grace@example.com");
    fs::write(folder.join("people.toml"), [0xE9]).unwrap();
    fs::remove_file(folder.join("tags.toml")).unwrap();
    fs::create_dir(folder.join("tags.toml")).unwrap();

    let (exit, answer) = checked(&folder);

    let problems = answer["error"]["details"]["problems"].as_array().unwrap();
    let said: Vec<(&Value, &Value)> = problems
        .iter()
        .map(|problem| (&problem["file"], &problem["location"]))
        .collect();
    assert_eq!(exit, Some(6), "{answer}");
    assert!(admitted(SCHEMA, &answer), "{answer}");
    assert_eq!(
        said,
        [
            (&json!("people.toml"), &json!("whole")),
            (&json!("tags.toml"), &json!("whole")),
        ]
    );
    assert_eq!(
        problems[0]["message"],
        json!("The file is no UTF-8 text, and a policy file is TOML, which is.")
    );
    let second = problems[1]["message"].as_str().unwrap();
    assert!(second.starts_with("The file cannot be read: "), "{second}");
}

/// None of the files of a folder that cannot be read can be read, and each problem says that the folder itself could not be, and never that a file is missing.
///
/// Scenario: the program checks a folder that is not there.
///
/// Expected behavior:
/// - it exits 6 with the refusal `bad_policy`, which the committed schema admits;
/// - its problems are `board.toml`, `people.toml`, `tags.toml`, `repositories.toml`, `limits.toml`, `settings.toml` and `kinds.toml`, each as a whole, in that order, the four that may be absent too;
/// - each says that the file cannot be read since that folder cannot be read, and so does the refusal's message, of the first.
#[test]
fn a_folder_that_cannot_be_read_says_so_in_each_problem() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("firstorder-policy-check")
        .join("not-there");
    let path = folder.to_str().unwrap();

    let (exit, answer) = checked(&folder);

    let since = format!("The file cannot be read, since the folder `{path}` cannot be read: ");
    let problems = answer["error"]["details"]["problems"].as_array().unwrap();
    let files: Vec<&Value> = problems.iter().map(|problem| &problem["file"]).collect();
    assert_eq!(exit, Some(6), "{answer}");
    assert!(admitted(SCHEMA, &answer), "{answer}");
    assert_eq!(
        files,
        [
            "board.toml",
            "people.toml",
            "tags.toml",
            "repositories.toml",
            "limits.toml",
            "settings.toml",
            "kinds.toml"
        ]
    );
    assert!(
        problems.iter().all(|problem| problem["location"] == "whole"
            && problem["message"].as_str().unwrap().starts_with(&since)),
        "{answer}"
    );
    let message = answer["error"]["message"].as_str().unwrap();
    assert!(
        message.starts_with(&format!(
            "The policy has 7 problems, each in `details`; the first is at `board.toml`: {since}"
        )),
        "{message}"
    );
}
