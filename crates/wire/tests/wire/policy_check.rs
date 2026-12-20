// SPDX-License-Identifier: Apache-2.0
//! The policy as `policy check` reads it and answers it: read whole from its files' texts, refused problem by problem, and the answer of a policy that holds, against its contract.

use std::collections::{BTreeMap, BTreeSet};

use firstorder_wire::policy::{
    Checked, Location, Over, Policy, PolicyFile, Problem, Problems, refusal,
};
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

/// Returns the message of the policy's refusal, after asserting that its code is `bad_policy` and its class `invalid`, and the problems that its details hold.
fn refused(files: &BTreeMap<String, String>) -> (String, Value) {
    let refusal = written(&Policy::read(files).unwrap_err());
    assert_eq!(
        (&refusal["code"], &refusal["class"]),
        (&json!("bad_policy"), &json!("invalid"))
    );
    (
        refusal["message"].as_str().unwrap().to_owned(),
        refusal["details"]["problems"].clone(),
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

/// A file that is missing and a name that is no file of the policy are each a problem of the file as a whole.
///
/// Scenario: the sample policy is read with `tags.toml` left out, and with `README.md` and `kinds.toml` beside its files.
///
/// Expected behavior:
/// - it is refused with `bad_policy`, of the class `invalid`;
/// - the problems are the missing file first, then each other name in the order of the names, each at the file as a whole;
/// - the message counts the problems and says the first.
#[test]
fn a_missing_file_and_a_name_of_no_file_are_each_a_problem() {
    let other = "No file of the policy has this name: its files are `board.toml`, `people.toml` and `tags.toml`.";

    let (message, problems) = refused(&files(
        &[("README.md", "# Read me"), ("kinds.toml", "")],
        &["tags.toml"],
    ));

    assert_eq!(
        problems,
        json!([
            {"file": "tags.toml", "location": "whole", "message": "The file is missing, and the policy needs it."},
            {"file": "README.md", "location": "whole", "message": other},
            {"file": "kinds.toml", "location": "whole", "message": other},
        ])
    );
    assert_eq!(
        message,
        "The policy has 3 problems, each in `details`; the first is at `tags.toml`: The file is missing, and the policy needs it."
    );
}

/// A text that is no TOML of its file's shape is a problem at the line and the column where its reading stopped, the column counted in characters.
///
/// Scenario: the board's prefix is written in small letters on the file's fourth line; the working week's `zone` is misspelt `timezone` on the people file's 22nd line; and the tags file is one line whose tag's misspelt key stands after a character of two bytes.
///
/// Expected behavior:
/// - the board file's problem is the prefix's value, at line 4, column 10, with the sentence that says what a prefix is;
/// - the people file's problem is the misspelt key, at line 22, column 1, with the TOML reader's sentence, which names the key and the two that are known;
/// - the tags file's problem is the misspelt key, at line 1, column 24.
#[test]
fn a_text_of_another_shape_is_a_problem_at_its_line_and_column() {
    let boards = BOARDS.replace("prefix = \"FO\"", "prefix = \"fo\"");
    let people = PEOPLE.replace("zone", "timezone");
    let tags = "tag.t = { means = \"é\", grop = \"g\" }\n";

    let (_, problems) = refused(&files(
        &[
            ("board.toml", &boards),
            ("people.toml", &people),
            ("tags.toml", tags),
        ],
        &[],
    ));

    assert_eq!(
        problems,
        json!([
            {"file": "board.toml", "location": "text", "line": 4, "column": 10, "message": "A board's prefix is one or more capitals from A to Z."},
            {"file": "people.toml", "location": "text", "line": 22, "column": 1, "message": "Unknown field `timezone`, expected `days` or `zone`."},
            {"file": "tags.toml", "location": "text", "line": 1, "column": 24, "message": "Unknown field `grop`, expected one of `means`, `group`, `set_by`, `route`, `type`, `accept`, `hold`, `runner`, `scope`, `require`."},
        ])
    );
}

/// Each name that is no file of the policy is a problem beside three files that read, so that a file left in the folder is never passed over.
///
/// Scenario: the three sample files are read with `README.md` and `kinds.toml` beside them.
///
/// Expected behavior:
/// - it is refused with `bad_policy`, whose problems are `README.md` and `kinds.toml`, each as a whole, in the order of the names;
/// - the message counts the two problems and says the first.
#[test]
fn each_name_of_no_file_beside_three_that_read_is_a_problem() {
    let other = "No file of the policy has this name: its files are `board.toml`, `people.toml` and `tags.toml`.";

    let (message, problems) = refused(&files(
        &[("README.md", "# Read me"), ("kinds.toml", "")],
        &[],
    ));

    assert_eq!(
        problems,
        json!([
            {"file": "README.md", "location": "whole", "message": other},
            {"file": "kinds.toml", "location": "whole", "message": other},
        ])
    );
    assert_eq!(
        message,
        format!(
            "The policy has 2 problems, each in `details`; the first is at `README.md`: {other}"
        )
    );
}

/// Each file that is wrong is said, whichever file reads.
///
/// Scenario: the board file reads, the people file's `zone` is misspelt `timezone`, and the tags file's tag has a key that no tag has.
///
/// Expected behavior:
/// - the problems are the people file's and then the tags file's, each at its line and column.
#[test]
fn each_wrong_file_is_said_whichever_file_reads() {
    let people = PEOPLE.replace("zone", "timezone");
    let tags = "[tag.t]\nmeans = \"m\"\ngrop = \"g\"\n";

    let (_, problems) = refused(&files(
        &[("people.toml", &people), ("tags.toml", tags)],
        &[],
    ));

    assert_eq!(
        problems,
        json!([
            {"file": "people.toml", "location": "text", "line": 22, "column": 1, "message": "Unknown field `timezone`, expected `days` or `zone`."},
            {"file": "tags.toml", "location": "text", "line": 3, "column": 1, "message": "Unknown field `grop`, expected one of `means`, `group`, `set_by`, `route`, `type`, `accept`, `hold`, `runner`, `scope`, `require`."},
        ])
    );
}

/// A byte-order mark that opens a file is no column, so a problem on the first line stands where an editor shows it; a mark that opens a later line is text of that line, and a column.
///
/// Scenario: the tags file opens with a byte-order mark, and its one line holds a misspelt key after a character of two bytes; then a second tags file's third line opens with a mark, inside a string of several lines, and ends in a key with no value.
///
/// Expected behavior:
/// - the first file's problem is at line 1, column 24, as it is without the mark;
/// - the second file's problem is at line 3, column 7, the mark counted among the six characters before it.
#[test]
fn a_byte_order_mark_is_no_column() {
    let opening = "\u{feff}tag.t = { means = \"é\", grop = \"g\" }\n";
    let later = "[tag.t]\nmeans = \"\"\"\n\u{feff}m\"\"\" grop\n";

    let (_, opened) = refused(&files(&[("tags.toml", opening)], &[]));
    let (_, inside) = refused(&files(&[("tags.toml", later)], &[]));

    assert_eq!(
        (&opened[0]["line"], &opened[0]["column"]),
        (&json!(1), &json!(24))
    );
    assert_eq!(
        (&inside[0]["line"], &inside[0]["column"]),
        (&json!(3), &json!(7))
    );
}

/// The reading judges nothing across the entries of a file: whether two boards or two people are one is their owner's to say.
///
/// Scenario: a second board takes the first's id and prefix; a fourth person takes the second's email address and login on GitHub, written in capitals.
///
/// Expected behavior:
/// - the policy reads, with both boards and all four people as written.
#[test]
fn the_reading_judges_nothing_across_entries() {
    let boards = format!(
        "{BOARDS}\n[[board]]\nid = \"main\"\nprefix = \"FO\"\nreopen_within_days = 1\ncolumns = []\ntypes = {{}}\n"
    );
    let people = format!(
        "{PEOPLE}\n[[person]]\nemail = \"ADA@example.com\"\nname = \"Ada again\"\nrole = \"engineer\"\ngithub = \"ADA-L\"\n"
    );

    let read = Policy::read(&files(
        &[("board.toml", &boards), ("people.toml", &people)],
        &[],
    ))
    .unwrap();

    assert_eq!(
        read.boards
            .board
            .iter()
            .map(|board| (board.id.as_str(), board.prefix.as_str()))
            .collect::<Vec<_>>(),
        [("main", "FO"), ("main", "FO")]
    );
    assert_eq!(
        read.people
            .person
            .iter()
            .map(|person| (
                person.email.as_str(),
                person
                    .github
                    .as_ref()
                    .map(firstorder_wire::policy::Identity::as_str)
            ))
            .collect::<Vec<_>>(),
        [
            ("grace@example.com", None),
            ("ada@example.com", Some("ada-l")),
            ("alan@example.com", None),
            ("ADA@example.com", Some("ADA-L")),
        ]
    );
}

/// A check that says no problem refuses nothing, and one problem is the refusal's whole message.
///
/// Scenario: the refusal is asked of no problem, and of one problem of a value, which a key with a tilde and a slash leads to.
///
/// Expected behavior:
/// - no problem gives no refusal;
/// - one problem gives `bad_policy`, whose message says the problem, and whose details hold it as a value, with its pointer, the tilde and the slash escaped.
#[test]
fn a_check_that_says_no_problem_refuses_nothing() {
    let problem = Problem::new(
        "tags.toml",
        Location::value(&["tag", "a~b/c", "route", "lead"]),
        "No person has this email address.",
    );

    let one = written(&refusal(std::slice::from_ref(&problem)).unwrap());

    assert_eq!(refusal(&[]), None);
    assert_eq!(
        one,
        json!({
            "code": "bad_policy",
            "class": "invalid",
            "message": "The policy has a problem at `tags.toml`, `/tag/a~0b~1c/route/lead`: No person has this email address.",
            "retryable": false,
            "details": {"problems": [
                {"file": "tags.toml", "location": "value", "pointer": "/tag/a~0b~1c/route/lead", "message": "No person has this email address."}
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
/// Scenario: the sample answer is written in an envelope; then one entry is planted with three tags, without the keys that its tags disagree over, with none, with one key twice, and with its card null; then the files read and a key of one entry are each given a value that no program knows.
///
/// Expected behavior:
/// - the answer is admitted, its files read are the three in their order, and its first entry is a card, two tags in the order of their names, and the two keys that they disagree over, `group` and `accept`, in the file's order;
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
        json!({"card": "00000000-0000-0000-0000-000000000001", "tags": ["channel:manual", "channel:night"], "over": ["group", "accept"]})
    );
    for over in all {
        let (written, expected) = written_over(over);
        assert_eq!(written, expected);
        assert!(
            answer["result"]["disagreeing"]
                .as_array()
                .unwrap()
                .iter()
                .any(|entry| entry["over"].as_array().unwrap().contains(&expected)),
            "{expected}"
        );
    }
    for planting in [
        planted("/result/disagreeing/0/tags", json!(["a", "b", "c"])),
        without_over,
        planted("/result/disagreeing/0/over", json!([])),
        planted("/result/disagreeing/0/over", json!(["group", "group"])),
        planted("/result/disagreeing/0/card", Value::Null),
    ] {
        assert!(!admits(&contract, &planting), "{planting}");
    }
    for newer in [
        planted("/result/read/0", json!("kinds.toml")),
        planted("/result/disagreeing/0/over/1", json!("scope")),
    ] {
        assert!(admits(&contract, &newer), "{newer}");
    }
}

/// The keys of one pair stand once each, in the order of the keys in `tags.toml`, whatever order and however often a caller gives them.
///
/// Scenario: an entry's keys are filled from the reverse order of the file, with `group` given twice.
///
/// Expected behavior:
/// - they are written as `group`, `route`, `type`, `accept`, `runner`, each once.
#[test]
fn the_keys_stand_once_each_in_the_order_of_the_file() {
    let keys = [
        Over::Runner,
        Over::Group,
        Over::Accept,
        Over::Type,
        Over::Route,
        Over::Group,
    ];

    let over: BTreeSet<Over> = keys.into_iter().collect();

    assert_eq!(
        serde_json::to_value(over).unwrap(),
        json!(["group", "route", "type", "accept", "runner"])
    );
}

/// A problem says its case of location by `location`, and the contract of `policy check` states the details of `bad_policy` as the problems that the type writes.
///
/// Scenario: the refusal of the sample problems, one in each case of location, is written in an envelope of `policy check`; then planted without a problem's message, without its location, with no problem, and without its details; then given a location that no program knows, and a refusal of another code with details of any shape.
///
/// Expected behavior:
/// - the refusal is admitted, and its details are the three problems, each with its case as `location` beside what the case says;
/// - each planting is refused;
/// - the newer location and the other code's details are admitted.
#[test]
fn a_problem_says_its_location_and_the_contract_states_it() {
    let contract = schema(POLICY_CHECK);
    let problems = Problems::samples().remove(0).problems;
    let envelope = |refusal: Refusal| {
        serde_json::to_value(Envelope::<Checked>::refused(
            "firstorder policy check",
            refusal,
            "Mend each problem, and check the policy again.",
            Vec::new(),
        ))
        .unwrap()
    };
    let refused = envelope(refusal(&problems).unwrap());
    let planted = |change: &dyn Fn(&mut Value)| {
        let mut planted = refused.clone();
        change(&mut planted);
        planted
    };
    let other = Refusal::new(firstorder_wire::Code::BadRef, "Refused.").with_details(
        [("anything".to_owned(), json!([1, 2]))]
            .into_iter()
            .collect(),
    );

    assert!(admits(&contract, &refused), "{refused}");
    assert_eq!(
        refused["error"]["details"],
        json!({"problems": [
            {"file": "kinds.toml", "location": "whole", "message": "No file of the policy has this name: its files are `board.toml`, `people.toml` and `tags.toml`."},
            {"file": "board.toml", "location": "text", "line": 4, "column": 10, "message": "A board's prefix is one or more capitals from A to Z."},
            {"file": "tags.toml", "location": "value", "pointer": "/tag/channel:night/route/lead", "message": "No person has this email address."},
        ]})
    );
    for planting in [
        planted(&|value| {
            value["error"]["details"]["problems"][0]
                .as_object_mut()
                .unwrap()
                .remove("message");
        }),
        planted(&|value| {
            value["error"]["details"]["problems"][1]
                .as_object_mut()
                .unwrap()
                .remove("location");
        }),
        planted(&|value| value["error"]["details"]["problems"] = json!([])),
        planted(&|value| {
            value["error"].as_object_mut().unwrap().remove("details");
        }),
    ] {
        assert!(!admits(&contract, &planting), "{planting}");
    }
    for newer in [
        planted(&|value| value["error"]["details"]["problems"][0]["location"] = json!("span")),
        envelope(other),
    ] {
        assert!(admits(&contract, &newer), "{newer}");
    }
}
