// SPDX-License-Identifier: Apache-2.0
//! The policy as read whole from its files' texts, and refused problem by problem where a file does not read.

use firstorder_wire::Sample;
use firstorder_wire::policy::{Policy, PolicyFile, Repositories, default_board};
use serde_json::{Value, json};

use crate::policy::{BOARDS, PEOPLE, REPOSITORIES, TAGS};

use super::{files, refused};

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

/// `repositories.toml` may be absent, and then names no repository; where it is there, it is read with the policy, and refused as the others are.
///
/// Scenario: the policy is read from its three required files alone; then with the sample `repositories.toml`; then with one whose first `merge` is `rebase`, on its fifth line.
///
/// Expected behavior:
/// - without the file, the policy's table names no repository;
/// - with it, the table is the file's three repositories;
/// - the third is refused, a problem of `repositories.toml` at line 5, column 9, where the value opens.
#[test]
fn the_repositories_file_may_be_absent_and_then_names_no_repository() {
    let without = Policy::read(&files(&[], &[])).unwrap();
    let with = Policy::read(&files(&[("repositories.toml", REPOSITORIES)], &[])).unwrap();
    let rebase = REPOSITORIES.replacen("merge = \"queue\"", "merge = \"rebase\"", 1);

    let (_, problems) = refused(&files(&[("repositories.toml", &rebase)], &[]));

    assert_eq!(without.repositories, Repositories::default());
    assert_eq!(with.repositories, Repositories::samples()[1]);
    assert_eq!(
        (
            &problems[0]["file"],
            &problems[0]["line"],
            &problems[0]["column"]
        ),
        (&json!("repositories.toml"), &json!(5), &json!(9))
    );
}

/// A file that is missing and a name that is no file of the policy are each a problem of the file as a whole.
///
/// Scenario: the sample policy is read with `tags.toml` left out, and with `README.md` and `notes.toml` beside its files.
///
/// Expected behavior:
/// - it is refused with `bad_policy`, of the class `invalid`;
/// - the problems are the missing file first, then each other name in the order of the names, each at the file as a whole;
/// - the message counts the problems and says the first.
#[test]
fn a_missing_file_and_a_name_of_no_file_are_each_a_problem() {
    let other = "No file of the policy has this name: its files are `board.toml`, `people.toml`, `tags.toml`, `repositories.toml`, `limits.toml`, `settings.toml` and `kinds.toml`.";

    let (message, problems) = refused(&files(
        &[("README.md", "# Read me"), ("notes.toml", "")],
        &["tags.toml"],
    ));

    assert_eq!(
        problems,
        json!([
            {"file": "tags.toml", "location": "whole", "message": "The file is missing, and the policy needs it."},
            {"file": "README.md", "location": "whole", "message": other},
            {"file": "notes.toml", "location": "whole", "message": other},
        ])
    );
    assert_eq!(
        message,
        "The policy has 3 problems, each in `details`; the first is at `tags.toml`: The file is missing, and the policy needs it."
    );
}

/// A text that is no TOML of its file's shape is a problem at the line and the column where its reading stopped, the column counted in characters.
///
/// Scenario: the board's prefix is written in small letters on the file's fourth line; a person's `slack` is misspelt `chat` on the people file's 12th line; and the tags file is one line whose tag's misspelt key stands after a character of two bytes.
///
/// Expected behavior:
/// - the board file's problem is the prefix's value, at line 4, column 10, with the sentence that says what a prefix is;
/// - the people file's problem is the misspelt key, at line 12, column 1, with the TOML reader's sentence, which names the key and the six that are known;
/// - the tags file's problem is the misspelt key, at line 1, column 24.
#[test]
fn a_text_of_another_shape_is_a_problem_at_its_line_and_column() {
    let boards = BOARDS.replace("prefix = \"FO\"", "prefix = \"fo\"");
    let people = PEOPLE.replace("slack", "chat");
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
            {"file": "people.toml", "location": "text", "line": 12, "column": 1, "message": "Unknown field `chat`, expected one of `email`, `name`, `role`, `github`, `slack`, `linear`."},
            {"file": "tags.toml", "location": "text", "line": 1, "column": 24, "message": "Unknown field `grop`, expected one of `means`, `group`, `set_by`, `route`, `type`, `accept`, `hold`, `runner`, `scope`, `require`."},
        ])
    );
}

/// A text that is no email address is refused where the policy writes it, as a person's own and as a tag's lead; and an address whose place has no dot is one.
///
/// Scenario: Ada's address, on the people file's 8th line, and the lead of a tag's route, on the tags file's 6th, are both written with no `@`; with two; with nothing before it; with nothing after it; with a space in the name; with a no-break space after the place; with a NUL in the name; with the delete character before it; and as nothing; and then both as `ada@localhost`.
///
/// Expected behavior:
/// - each of the nine is refused with two problems, where each value opens: line 8, column 9 of the people file, and line 6, column 18 of the tags file;
/// - each problem says what an email address is, and does not say the text again;
/// - the last reads, with Ada's address as it is written.
#[test]
fn a_text_that_is_no_address_is_refused_where_the_policy_writes_it() {
    let written = |address: &str| {
        let people = PEOPLE.replace("ada@example.com", address);
        let tags = TAGS.replace("ada@example.com", address);
        files(&[("people.toml", &people), ("tags.toml", &tags)], &[])
    };
    let message = "A person's email address is a name, one `@` and a place, with no white space and no control character, as `name@example.com`.";

    for text in [
        "ada",
        "ada@example@com",
        "@example.com",
        "ada@",
        "ada lovelace@example.com",
        "ada@example.com\u{a0}",
        "ad\\u0000a@example.com",
        "\\u007fada@example.com",
        "",
    ] {
        let files = written(text);
        assert!(Policy::read(&files).is_err(), "{text:?} is read");
        let (_, problems) = refused(&files);
        assert_eq!(
            problems,
            json!([
                {"file": "people.toml", "location": "text", "line": 8, "column": 9, "message": message},
                {"file": "tags.toml", "location": "text", "line": 6, "column": 18, "message": message},
            ]),
            "{text:?}"
        );
    }
    let read = Policy::read(&written("ada@localhost")).unwrap();
    assert_eq!(read.people.person[1].email.as_str(), "ada@localhost");
}

/// A tag whose id is no slug is refused where `tags.toml` declares it, by the sentence of every id that is a slug, so that no such tag comes to hold on a card.
///
/// Scenario: the sample policy's tag `good-first`, whose table opens on the tags file's 26th line, is declared under a key with a colon in it, with a space, with a capital, with an underscore, with a digit first, with a hyphen last, with 64 letters, and with nothing; and then under one of 63 letters.
///
/// Expected behavior:
/// - each of the eight is refused with one problem, at line 26, column 6, where the key opens, which says the key, that it is no tag's id, and what an id is;
/// - the last reads, and the policy declares the tag under it.
#[test]
fn a_tag_whose_id_is_no_slug_is_refused_where_it_stands() {
    let declared = |key: &str| {
        let tags = TAGS.replace("[tag.good-first]", &format!("[tag.\"{key}\"]"));
        files(&[("tags.toml", &tags)], &[])
    };
    let longer = "a".repeat(64);
    let longest = "a".repeat(63);

    for key in [
        "channel:night",
        "good first",
        "Good-first",
        "good_first",
        "1st-good",
        "good-",
        &longer,
        "",
    ] {
        let files = declared(key);
        assert!(Policy::read(&files).is_err(), "{key:?} is read");
        let (_, problems) = refused(&files);
        assert_eq!(
            problems,
            json!([{
                "file": "tags.toml",
                "location": "text",
                "line": 26,
                "column": 6,
                "message": format!("`{key}` is no tag's id: an id is a lower-case letter, then lower-case letters, digits and hyphens, the last a letter or a digit, 63 characters at most."),
            }]),
            "{key:?}"
        );
    }
    let read = Policy::read(&declared(&longest)).unwrap();
    assert!(read.tags.tag.keys().any(|id| id.as_str() == longest));
}

/// Each name that is no file of the policy is a problem beside three files that read, so that a file left in the folder is never passed over.
///
/// Scenario: the three sample files are read with `README.md` and `notes.toml` beside them.
///
/// Expected behavior:
/// - it is refused with `bad_policy`, whose problems are `README.md` and `notes.toml`, each as a whole, in the byte order of the names;
/// - the message counts the two problems and says the first.
#[test]
fn each_name_of_no_file_beside_three_that_read_is_a_problem() {
    let other = "No file of the policy has this name: its files are `board.toml`, `people.toml`, `tags.toml`, `repositories.toml`, `limits.toml`, `settings.toml` and `kinds.toml`.";

    let (message, problems) = refused(&files(
        &[("README.md", "# Read me"), ("notes.toml", "")],
        &[],
    ));

    assert_eq!(
        problems,
        json!([
            {"file": "README.md", "location": "whole", "message": other},
            {"file": "notes.toml", "location": "whole", "message": other},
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
/// Scenario: the board file reads, a person's `slack` in the people file is misspelt `chat`, and the tags file's tag has a key that no tag has.
///
/// Expected behavior:
/// - the problems are the people file's and then the tags file's, each at its line and column.
#[test]
fn each_wrong_file_is_said_whichever_file_reads() {
    let people = PEOPLE.replace("slack", "chat");
    let tags = "[tag.t]\nmeans = \"m\"\ngrop = \"g\"\n";

    let (_, problems) = refused(&files(
        &[("people.toml", &people), ("tags.toml", tags)],
        &[],
    ));

    assert_eq!(
        problems,
        json!([
            {"file": "people.toml", "location": "text", "line": 12, "column": 1, "message": "Unknown field `chat`, expected one of `email`, `name`, `role`, `github`, `slack`, `linear`."},
            {"file": "tags.toml", "location": "text", "line": 3, "column": 1, "message": "Unknown field `grop`, expected one of `means`, `group`, `set_by`, `route`, `type`, `accept`, `hold`, `runner`, `scope`, `require`."},
        ])
    );
}

/// The reading's problems come in the order of the policy files, and then each name that is no policy file, in the order of the names, whatever the names.
///
/// Scenario: the board's prefix is written in small letters, the tags file's tag has a key that no tag has, the repositories file's `merge` is `rebase`, the limits file writes the least that a turn may start with as nothing, the settings file gives no working day, and the kinds file lets a build read restricted data, with `a.toml` and `README.md` beside them, whose names come before the policy files'.
///
/// Expected behavior:
/// - the problems are the board file's, the tags file's, the repositories file's, the limits file's, the settings file's, the kinds file's, `README.md` and `a.toml`, in that order.
#[test]
fn the_problems_come_in_the_order_of_the_files_and_then_of_the_other_names() {
    let boards = BOARDS.replace("prefix = \"FO\"", "prefix = \"fo\"");
    let tags = "[tag.t]\nmeans = \"m\"\ngrop = \"g\"\n";
    let repositories = REPOSITORIES.replacen("merge = \"queue\"", "merge = \"rebase\"", 1);

    let (_, problems) = refused(&files(
        &[
            ("board.toml", &boards),
            ("tags.toml", tags),
            ("repositories.toml", &repositories),
            ("limits.toml", "[turn]\nleast_dollars = 0\n"),
            ("settings.toml", "working_days = []\n"),
            ("kinds.toml", "[kind.build]\nmay_read = \"restricted\"\n"),
            ("a.toml", ""),
            ("README.md", "# Read me"),
        ],
        &[],
    ));

    assert_eq!(
        problems
            .as_array()
            .unwrap()
            .iter()
            .map(|problem| problem["file"].as_str().unwrap())
            .collect::<Vec<_>>(),
        [
            "board.toml",
            "tags.toml",
            "repositories.toml",
            "limits.toml",
            "settings.toml",
            "kinds.toml",
            "README.md",
            "a.toml"
        ]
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

/// A person whom an earlier entry lists, by the same address in any case of its letters `A` to `Z`, is refused at the later entry, since the policy gives a person one role.
///
/// Scenario: Ada is listed again in a fourth entry, by her address as it was; then with capitals in its name; then with capitals in its place, with Ada a third time and Grace a second after it, while the tags file has a key that no tag has.
///
/// Expected behavior:
/// - each of the first two is refused with one problem, at the pointer of the fourth entry's `email`, which says that address as the entry writes it;
/// - the third with that problem, of the first entry that lists a person again, and then the tags file's, and with none of the two entries after it.
#[test]
fn a_person_listed_twice_is_refused_at_the_later_entry() {
    let again = |address: &str| {
        format!("[[person]]\nemail = \"{address}\"\nname = \"Again\"\nrole = \"guest\"\n")
    };
    let problem = |address: &str| {
        json!({
            "file": "people.toml",
            "location": "value",
            "pointer": "/person/3/email",
            "message": format!("An earlier entry has the email address `{address}`, in this case of its letters or another, and the policy lists a person once."),
        })
    };

    for address in ["ada@example.com", "ADA@example.com"] {
        let people = format!("{PEOPLE}\n{}", again(address));
        let files = files(&[("people.toml", &people)], &[]);
        assert!(Policy::read(&files).is_err(), "{address} is read twice");
        let (_, problems) = refused(&files);
        assert_eq!(problems, json!([problem(address)]));
    }
    let people = [
        PEOPLE,
        &again("ada@Example.COM"),
        &again("ada@example.com"),
        &again("grace@example.com"),
    ]
    .join("\n");
    let tags = "[tag.t]\nmeans = \"m\"\ngrop = \"g\"\n";
    let (_, problems) = refused(&files(
        &[("people.toml", &people), ("tags.toml", tags)],
        &[],
    ));
    assert_eq!(
        (&problems[0], &problems[1]["file"], &problems[2]),
        (
            &problem("ada@Example.COM"),
            &json!("tags.toml"),
            &Value::Null
        )
    );
}

/// Of two entries of a file, the reading judges a person's address alone: whether two boards are one, or two people have one login, is their owner's to say; and two addresses that differ in the case of a letter outside ASCII are two.
///
/// Scenario: a second board takes the first's id and prefix; a fourth person takes the second's login on GitHub, written in capitals, under an address that opens with an `É`; and a fifth's address opens with an `é` in its place.
///
/// Expected behavior:
/// - the policy reads, with both boards and all five people as written.
#[test]
fn of_two_entries_the_reading_judges_a_persons_address_alone() {
    let boards = format!(
        "{BOARDS}\n[[board]]\nid = \"main\"\nprefix = \"FO\"\nreopen_within_days = 1\ncolumns = []\ntypes = {{}}\n"
    );
    let people = format!(
        "{PEOPLE}\n[[person]]\nemail = \"\u{c9}da@example.com\"\nname = \"\u{c9}da\"\nrole = \"engineer\"\ngithub = \"ADA-L\"\n\n[[person]]\nemail = \"\u{e9}da@example.com\"\nname = \"\u{e9}da\"\nrole = \"guest\"\n"
    );

    let read = Policy::read(&files(
        &[("board.toml", &boards), ("people.toml", &people)],
        &[],
    ))
    .unwrap();

    assert_eq!(
        read.boards
            .in_force(default_board())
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
            ("\u{c9}da@example.com", Some("ADA-L")),
            ("\u{e9}da@example.com", None),
        ]
    );
}

/// Each file of the policy is read under its own name, which is how an answer writes it.
///
/// Scenario: each file that the policy reads is asked its name, and is written.
///
/// Expected behavior:
/// - the files are `board.toml`, `people.toml`, `tags.toml`, `repositories.toml`, `limits.toml`, `settings.toml` and `kinds.toml`, in that order, and each is written as its name.
#[test]
fn each_file_of_the_policy_is_read_under_its_name() {
    let named: Vec<(&str, Value)> = PolicyFile::ALL
        .iter()
        .copied()
        .map(|file| {
            let expected = match file {
                PolicyFile::Board => "board.toml",
                PolicyFile::People => "people.toml",
                PolicyFile::Tags => "tags.toml",
                PolicyFile::Repositories => "repositories.toml",
                PolicyFile::Limits => "limits.toml",
                PolicyFile::Settings => "settings.toml",
                PolicyFile::Kinds => "kinds.toml",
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
            ("repositories.toml", json!("repositories.toml")),
            ("limits.toml", json!("limits.toml")),
            ("settings.toml", json!("settings.toml")),
            ("kinds.toml", json!("kinds.toml")),
        ]
    );
}
