// SPDX-License-Identifier: Apache-2.0
//! The commands of the words on a card, `card comment`, `card edit-comment` and `card withdraw-comment`: what each sends, and what each refuses before any call.

use firstorder_cli::takes;
use firstorder_cli::testing::words;
use serde_json::{Value, json};

use super::itself::published;
use super::{
    RefusedLine, answered, assert_refused_before_any_call, assert_sends, first, nothing_answered,
    recording,
};

/// The id of a comment on the card.
const COMMENT: &str = "0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f";

/// The id that the key `k1` makes a comment, as Python's `hashlib` and `uuid` made it of the name `comment k1`.
const OF_K1: &str = "77d8b4f0-7644-8177-822d-39129ae8a917";

/// The id that the key `k2` makes a comment, as they made it of the name `comment k2`.
const OF_K2: &str = "13fb9a2f-747d-80e7-8bfb-d17981cedf11";

/// Each command of the words on a card sends, by one call, the board's command that its line says, with each argument that the line gives, and prints the line but for the words; and a comment's id is the one that its key makes.
///
/// Scenario: a comment with every flag, under the key `k2` and at the revision 3; a comment with its words alone; one for everyone, said; an edit of a comment, at the revision 3; and a withdrawal, each of the card `ABC-1`, run against a server that answers each with what a command committed. Each comment's words hold `Secret`. A line that gives no key makes `k1`.
///
/// Expected behavior:
/// - each makes one call: its card, the board's command with the arguments of its line and no other, its key, and the revision expected, or none; a comment has the id that its key makes, and says whom it is for and that it is private only where its line does;
/// - each prints its card, its arguments, the id that it made and its key, exits 0, and offers `card show` of its card first;
/// - no answer holds `Secret`.
#[test]
fn a_command_of_the_words_on_a_card_sends_what_its_line_says() {
    let lines = [
        (
            format!(
                "card comment ABC-1 --body Secret1 --to reporter --private --reply-to {COMMENT} --expect 3 --key k2"
            ),
            json!({"command": "comment", "args": {"comment": OF_K2, "body": "Secret1", "to": "reporter", "private": true, "reply_to": COMMENT}}),
            ("k2", json!(3)),
            json!({"card": "ABC-1", "to": "reporter", "private": true, "reply_to": COMMENT, "comment": OF_K2, "expect": 3, "key": "k2"}),
        ),
        (
            "card comment --body Secret2 ABC-1".to_owned(),
            json!({"command": "comment", "args": {"comment": OF_K1, "body": "Secret2"}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "comment": OF_K1, "key": "k1"}),
        ),
        (
            "card comment ABC-1 --body Secret3 --to everyone".to_owned(),
            json!({"command": "comment", "args": {"comment": OF_K1, "body": "Secret3", "to": "everyone"}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "to": "everyone", "comment": OF_K1, "key": "k1"}),
        ),
        (
            format!("card edit-comment ABC-1 --comment {COMMENT} --body Secret4 --expect 3"),
            json!({"command": "edit-comment", "args": {"comment": COMMENT, "body": "Secret4"}}),
            ("k1", json!(3)),
            json!({"card": "ABC-1", "comment": COMMENT, "expect": 3, "key": "k1"}),
        ),
        (
            format!("card withdraw-comment ABC-1 --comment {COMMENT}"),
            json!({"command": "withdraw-comment", "args": {"comment": COMMENT}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "comment": COMMENT, "key": "k1"}),
        ),
    ];

    assert_sends(lines);
}

/// A comment that nothing answered is offered again as it was typed, `--private` among it, so that no repeat shows everyone what its writer hid; but its words stand there as a placeholder.
///
/// Scenario: `card comment ABC-1 --body Secret --to engineer --private` runs with no key, against a server that nothing answered; the run makes the key `k1`.
///
/// Expected behavior:
/// - it is `away`, exit 7, and its first next action is the same line with `--body <body>`, `--private` and `--key k1`;
/// - what it prints holds `Secret` nowhere.
#[test]
fn a_private_comment_that_nothing_answered_is_offered_again_as_private() {
    let server = recording(vec![Err(Box::new(nothing_answered()))]);

    let (exit, said) = answered(
        "card comment ABC-1 --body Secret --to engineer --private",
        &server,
    );

    assert_eq!((exit, &said["error"]["code"]), (7, &json!("away")));
    assert_eq!(
        first(&said),
        "firstorder card comment ABC-1 --body <body> --to engineer --private --key k1"
    );
    assert!(!said.to_string().contains("Secret"), "{said}");
}

/// Whom a comment may be for, on the command line, are the addressees that the contract of the board's commands publishes: one that the language gains, and that the command does not take, fails here.
///
/// Scenario: the contract is read for the known addressees; `card comment` is asked with each; and then it is run for `Secret`, which is none, against a server that answers nothing.
///
/// Expected behavior:
/// - the program takes each addressee of the contract;
/// - `Secret` is refused `usage`, exit 2, by a sentence and a fix that name the flag, with the contract's addressees and no other under `valid`, and is not said back;
/// - no call is made.
#[test]
fn whom_a_comment_may_be_for_are_the_addressees_of_the_contract() {
    let named = |values: &Value| {
        let values = values.as_array().unwrap().iter();
        let mut names: Vec<String> = values
            .map(|name| name.as_str().unwrap().to_owned())
            .collect();
        names.sort();
        names
    };
    let addressees = named(&published("Addressee")["examples"]);
    let server = recording(Vec::new());
    let line = "card comment ABC-1 --body Words --to";

    assert_ne!(addressees, Vec::<String>::new());
    for addressee in &addressees {
        assert!(takes(&words(&format!("{line} {addressee}"))), "{addressee}");
    }
    let (exit, said) = answered(&format!("{line} Secret"), &server);

    let error = &said["error"];
    let refused = RefusedLine::outside("card comment", "--to", &json!(addressees));
    assert_eq!((exit, &error["code"]), (2, &json!("usage")), "{said}");
    assert_eq!(error["message"], refused.message, "{said}");
    assert_eq!(said["fix"], refused.fix, "{said}");
    assert_eq!(error["details"]["argument"], "--to", "{said}");
    assert_eq!(named(&error["details"]["valid"]), addressees, "{said}");
    assert!(!said.to_string().contains("Secret"), "{said}");
    assert_eq!(server.calls(), Vec::<Value>::new());
}

/// Words that would be private and for everyone on the card are refused before any call: the board shows private words to whom they are for, so a caller who meant to hide them would show them to every reader.
///
/// Scenario: `card comment ABC-1 --body Secret --private` with no `--to`, and with `--to everyone`, each run against a server that answers nothing; and then with `--to` each other addressee, against one that answers what a command committed.
///
/// Expected behavior:
/// - the first two are refused `usage`, exit 2, with their arguments but the words, `describe` alone to run next, and no `Secret`; no call is made of them;
/// - their fix names the reporter and the engineer, and not the reporters of the card's duplicates, who are shown no private words for being so;
/// - each other is sent as private, by one call, and prints its arguments, but the words.
#[test]
fn private_words_for_everyone_are_refused_before_any_call() {
    let line = "card comment ABC-1 --body Secret --private";
    let refused = RefusedLine::new(
        (2, "usage"),
        "The line gives `--private` to words that are for everyone on the card.",
        "Give `card comment` `--to` with whom the words are for, `reporter` or `engineer`, beside `--private`; or leave `--private` out.",
    );
    let everyone = json!({"card": "ABC-1", "to": "everyone", "private": true});

    assert_refused_before_any_call([
        (
            line.to_owned(),
            refused
                .clone()
                .printing(json!({"card": "ABC-1", "private": true})),
        ),
        (format!("{line} --to everyone"), refused.printing(everyone)),
    ]);
    assert_sends(["reporter", "engineer", "duplicate_reporters"].map(|to| {
        (
            format!("{line} --to {to}"),
            json!({"command": "comment", "args": {"comment": OF_K1, "body": "Secret", "to": to, "private": true}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "to": to, "private": true, "comment": OF_K1, "key": "k1"}),
        )
    }));
}

/// A comment that a line names by no id is a wrong line, refused before any call, by the flag alone, whose fix sends the caller to the card's view, which lists its comments.
///
/// Scenario: `card comment` in reply to `s3cret`, `card edit-comment` of it and `card withdraw-comment` of it, which is no id, each of the card `ABC-1`, run against a server that answers nothing.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, by a sentence and a fix that name its flag, with the flag and `a UUID` under `argument` and `written`;
/// - each offers `describe` alone, and holds no `s3cret`;
/// - no call is made.
#[test]
fn a_comment_that_a_line_names_by_no_id_is_refused_before_any_call() {
    let unnamed = |command, flag| {
        let found = ", as `card show` of the card gives it under `comments`";
        RefusedLine::unwritten(command, flag, "a UUID", found)
    };

    assert_refused_before_any_call([
        (
            "card comment ABC-1 --body Words --reply-to s3cret",
            unnamed("card comment", "--reply-to"),
        ),
        (
            "card edit-comment ABC-1 --comment s3cret --body Words",
            unnamed("card edit-comment", "--comment"),
        ),
        (
            "card withdraw-comment ABC-1 --comment s3cret",
            unnamed("card withdraw-comment", "--comment"),
        ),
    ]);
}
