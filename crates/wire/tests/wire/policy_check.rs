// SPDX-License-Identifier: Apache-2.0
//! The policy as `policy check` reads it and answers it: read whole from its files' texts, refused place by place, and the answer of a policy that holds, against its contract.

use std::collections::BTreeMap;

use firstorder_wire::policy::{Checked, Over, Place, Policy, PolicyFile, Where, refusal};
use firstorder_wire::{Envelope, Refusal, Sample};
use serde_json::{Value, json};

use crate::contracts::{POLICY_CHECK, admits, schema};
use crate::policy::{BOARDS, PEOPLE, TAGS};

/// Returns the three files of the sample policy, each text under its file's name, with each of `changed` in place of a file of that name, or beside them, and none of `left_out`.
fn files(changed: &[(&str, &str)], left_out: &[&str]) -> BTreeMap<String, String> {
    let mut files: BTreeMap<String, String> = [
        ("board.toml", BOARDS),
        ("people.toml", PEOPLE),
        ("tags.toml", TAGS),
    ]
    .into_iter()
    .chain(changed.iter().copied())
    .map(|(name, text)| (name.to_owned(), text.to_owned()))
    .collect();
    for name in left_out {
        files.remove(*name);
    }
    files
}

/// Returns the refusal written as JSON.
fn written(refusal: &Refusal) -> Value {
    serde_json::to_value(refusal).unwrap()
}

/// Returns the message of the policy's refusal, after asserting that its code is `bad_policy` and its class `invalid`, and the places that its details hold.
fn refused(files: &BTreeMap<String, String>) -> (String, Value) {
    let refusal = written(&Policy::read(files).unwrap_err());
    assert_eq!(
        (&refusal["code"], &refusal["class"]),
        (&json!("bad_policy"), &json!("invalid"))
    );
    (
        refusal["message"].as_str().unwrap().to_owned(),
        refusal["details"]["places"].clone(),
    )
}

/// The policy reads whole from the texts of its three files.
///
/// Scenario: the texts of the sample `board.toml`, `people.toml` and `tags.toml` are read as one policy.
///
/// Expected behavior:
/// - the policy is the sample of each file.
#[test]
fn the_policy_reads_whole_from_the_texts_of_its_three_files() {
    assert_eq!(
        Policy::read(&files(&[], &[])).unwrap(),
        Policy::samples()[0]
    );
}

/// A file that is missing and a name that is no file of the policy are each a place of the file as a whole.
///
/// Scenario: the sample policy is read with `tags.toml` left out, and with `README.md` and `kinds.toml` beside its files.
///
/// Expected behavior:
/// - it is refused with `bad_policy`, of the class `invalid`;
/// - the places are the missing file first, then each other name in the order of the names, each with no line and no pointer;
/// - the message counts the places and says the first.
#[test]
fn a_missing_file_and_a_name_of_no_file_are_each_a_place() {
    let other = "No file of the policy has this name: its files are `board.toml`, `people.toml` and `tags.toml`.";

    let (message, places) = refused(&files(
        &[("README.md", "# Read me"), ("kinds.toml", "")],
        &["tags.toml"],
    ));

    assert_eq!(
        places,
        json!([
            {"file": "tags.toml", "message": "The file is missing, and the policy needs it."},
            {"file": "README.md", "message": other},
            {"file": "kinds.toml", "message": other},
        ])
    );
    assert_eq!(
        message,
        "The policy does not hold in 3 places, each in `details`; the first is at `tags.toml`: The file is missing, and the policy needs it."
    );
}

/// A text that is no TOML of its file's shape is a place at the line and the column where its reading stopped, the column counted in characters.
///
/// Scenario: the board's prefix is written in small letters on the file's fourth line; the working week's `zone` is misspelt `timezone` on the people file's 22nd line; and the tags file is one line whose tag's misspelt key stands after a character of two bytes.
///
/// Expected behavior:
/// - the board file's place is the prefix's value, at line 4, column 10, with the sentence that says what a prefix is;
/// - the people file's place is the misspelt key, at line 22, column 1, with the TOML reader's sentence, which names the key and the two that are known;
/// - the tags file's place is the misspelt key, at line 1, column 24.
#[test]
fn a_text_of_another_shape_is_a_place_at_its_line_and_column() {
    let boards = BOARDS.replace("prefix = \"FO\"", "prefix = \"fo\"");
    let people = PEOPLE.replace("zone", "timezone");
    let tags = "tag.t = { means = \"é\", grop = \"g\" }\n";

    let (_, places) = refused(&files(
        &[
            ("board.toml", &boards),
            ("people.toml", &people),
            ("tags.toml", tags),
        ],
        &[],
    ));

    assert_eq!(
        places,
        json!([
            {"file": "board.toml", "line": 4, "column": 10, "message": "A board's prefix is one or more capitals from A to Z."},
            {"file": "people.toml", "line": 22, "column": 1, "message": "Unknown field `timezone`, expected `days` or `zone`."},
            {"file": "tags.toml", "line": 1, "column": 24, "message": "Unknown field `grop`, expected one of `means`, `group`, `set_by`, `route`, `type`, `accept`, `hold`, `runner`, `scope`, `require`."},
        ])
    );
}

/// A name that a file gives twice where it names one thing is a place at the later entry's value, and a name given once in each of two outside places is none.
///
/// Scenario: a second board takes the first's id, and a third its prefix; a fourth person takes the second's email address and login on GitHub; and a fifth takes the second's member id in Slack and user id in Linear, with the second's member id in Slack as their login on GitHub.
///
/// Expected behavior:
/// - each board's place is the value that it gives twice, by its pointer, in the order of the boards;
/// - each person's place is the value that they give twice, by its pointer, in the order of the people and then of the keys in the file;
/// - a login on GitHub that is another's member id in Slack is no place.
#[test]
fn a_name_given_twice_is_a_place_at_the_later_entry() {
    let boards = format!(
        "{BOARDS}\n[[board]]\nid = \"main\"\nprefix = \"SD\"\nreopen_within_days = 1\ncolumns = []\ntypes = {{}}\n\n[[board]]\nid = \"side\"\nprefix = \"FO\"\nreopen_within_days = 1\ncolumns = []\ntypes = {{}}\n"
    );
    let people = format!(
        "{PEOPLE}\n[[person]]\nemail = \"ada@example.com\"\nname = \"Ada again\"\nrole = \"engineer\"\ngithub = \"ada-l\"\n\n[[person]]\nemail = \"bea@example.com\"\nname = \"Bea\"\nrole = \"guest\"\ngithub = \"U0ADA\"\nslack = \"U0ADA\"\nlinear = \"ada-in-linear\"\n"
    );

    let (message, places) = refused(&files(
        &[("board.toml", &boards), ("people.toml", &people)],
        &[],
    ));

    assert_eq!(
        places,
        json!([
            {"file": "board.toml", "pointer": "/board/1/id", "message": "Two boards have the id `main`, and a card names its board by its id."},
            {"file": "board.toml", "pointer": "/board/2/prefix", "message": "Two boards have the prefix `FO`, and a card's key opens with its board's prefix."},
            {"file": "people.toml", "pointer": "/person/3/email", "message": "Two people have the email address `ada@example.com`, which names one person."},
            {"file": "people.toml", "pointer": "/person/3/github", "message": "Two people have the login on GitHub `ada-l`, which names one person."},
            {"file": "people.toml", "pointer": "/person/4/slack", "message": "Two people have the member id in Slack `U0ADA`, which names one person."},
            {"file": "people.toml", "pointer": "/person/4/linear", "message": "Two people have the user id in Linear `ada-in-linear`, which names one person."},
        ])
    );
    assert_eq!(
        message,
        "The policy does not hold in 6 places, each in `details`; the first is at `board.toml`, `/board/1/id`: Two boards have the id `main`, and a card names its board by its id."
    );
}

/// A check that says no place refuses nothing, and one place is the refusal's whole message.
///
/// Scenario: the refusal is asked of no place, and of one place of a value, which a key with a slash leads to.
///
/// Expected behavior:
/// - no place gives no refusal;
/// - one place gives `bad_policy`, whose message says the place, and whose details hold it with its pointer, the slash escaped.
#[test]
fn a_check_that_says_no_place_refuses_nothing() {
    let place = Place::new(
        "tags.toml",
        Where::value(&["tag", "a/b", "route", "lead"]),
        "No person has this email address.",
    );

    let one = written(&refusal(std::slice::from_ref(&place)).unwrap());

    assert_eq!(refusal(&[]), None);
    assert_eq!(
        one,
        json!({
            "code": "bad_policy",
            "class": "invalid",
            "message": "The policy does not hold at `tags.toml`, `/tag/a~1b/route/lead`: No person has this email address.",
            "retryable": false,
            "details": {"places": [
                {"file": "tags.toml", "pointer": "/tag/a~1b/route/lead", "message": "No person has this email address."}
            ]},
        })
    );
}

/// Each file of the policy is read under its own name, which is how an answer writes it.
///
/// Scenario: each file that the policy reads is asked its name, and is written.
///
/// Expected behavior:
/// - the files are `board.toml`, `people.toml` and `tags.toml`, in that order, and each is written as its name.
#[test]
fn each_file_of_the_policy_is_read_under_its_name() {
    let named: Vec<(&str, Value)> = PolicyFile::ALL
        .into_iter()
        .map(|file| {
            let expected = match file {
                PolicyFile::Board => "board.toml",
                PolicyFile::People => "people.toml",
                PolicyFile::Tags => "tags.toml",
            };
            assert_eq!(file.name(), expected);
            (expected, serde_json::to_value(file).unwrap())
        })
        .collect();

    assert_eq!(
        named,
        [
            ("board.toml", json!("board.toml")),
            ("people.toml", json!("people.toml")),
            ("tags.toml", json!("tags.toml")),
        ]
    );
}

/// What `policy check` answers of a policy that holds is written as its contract says, which takes a newer file and a newer key and refuses a malformed entry.
///
/// Scenario: the sample answer is written in an envelope; then one entry is planted with three tags, without what its tags disagree over, and with its card null; then the files read and what one entry disagrees over are each given a value that no program knows.
///
/// Expected behavior:
/// - the answer is admitted, its files read are the three in their order, and its first entry is a card, two tags in the order of their names, and `group`;
/// - each key that two tags may disagree over is written as `tags.toml` writes it, and the sample lists each;
/// - each planted entry is refused;
/// - each newer value is admitted.
#[test]
fn the_answer_of_a_policy_that_holds_is_written_as_its_contract_says() {
    let contract = schema(POLICY_CHECK);
    let answer = serde_json::to_value(Envelope::answered(
        "firstorder policy check",
        Checked::samples().remove(0),
        Vec::new(),
    ))
    .unwrap();
    let planted = |pointer: &str, value: Value| {
        let mut planted = answer.clone();
        *planted.pointer_mut(pointer).unwrap() = value;
        planted
    };
    let mut without_over = answer.clone();
    without_over["result"]["disagreeing"][0]
        .as_object_mut()
        .unwrap()
        .remove("over");
    let written_over = |over: Over| {
        let expected = match over {
            Over::Group => "group",
            Over::Route => "route",
            Over::Type => "type",
            Over::Accept => "accept",
            Over::Runner => "runner",
        };
        (serde_json::to_value(over).unwrap(), json!(expected))
    };
    let all = [
        Over::Group,
        Over::Route,
        Over::Type,
        Over::Accept,
        Over::Runner,
    ];

    assert!(admits(&contract, &answer), "{answer}");
    assert_eq!(
        answer["result"]["read"],
        json!(["board.toml", "people.toml", "tags.toml"])
    );
    assert_eq!(
        answer["result"]["disagreeing"][0],
        json!({"card": "00000000-0000-0000-0000-000000000001", "tags": ["channel:manual", "channel:night"], "over": "group"})
    );
    for over in all {
        let (written, expected) = written_over(over);
        assert_eq!(written, expected);
        assert!(
            answer["result"]["disagreeing"]
                .as_array()
                .unwrap()
                .iter()
                .any(|entry| entry["over"] == expected),
            "{expected}"
        );
    }
    for planting in [
        planted("/result/disagreeing/0/tags", json!(["a", "b", "c"])),
        without_over,
        planted("/result/disagreeing/0/card", Value::Null),
    ] {
        assert!(!admits(&contract, &planting), "{planting}");
    }
    for newer in [
        planted("/result/read/0", json!("kinds.toml")),
        planted("/result/disagreeing/0/over", json!("scope")),
    ] {
        assert!(admits(&contract, &newer), "{newer}");
    }
}
