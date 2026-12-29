// SPDX-License-Identifier: Apache-2.0
//! The commands of the words on a card, `card comment`, `card edit-comment` and `card withdraw-comment`: what each sends, what each refuses before any call, and what each declares of its undoing.

use firstorder_cli::testing::{next_lines, words};
use firstorder_cli::{COMMANDS, takes};
use serde_json::{Value, json};
use wire::Sample;
use wire::board::Committed;

use super::itself::published;
use super::{answered, answering, first, nothing_answered, recording};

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

    for (line, command, (key, expect), args) in lines {
        let server = recording(vec![Ok(answering(Committed::sample()))]);

        let (exit, said) = answered(&line, &server);

        let call = json!({"card": "ABC-1", "command": command, "key": key, "expect": expect});
        assert_eq!(server.calls(), [call], "{line}");
        assert_eq!((exit, &said["args"]), (0, &args), "{line}");
        assert_eq!(first(&said), "firstorder card show ABC-1", "{line}");
        assert!(!said.to_string().contains("Secret"), "{line}: {said}");
    }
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
/// - `Secret` is refused `usage`, exit 2, naming the flag, with the contract's addressees and no other under `valid`, and is not said back;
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
    assert_eq!((exit, &error["code"]), (2, &json!("usage")), "{said}");
    assert_eq!(error["details"]["argument"], "--to", "{said}");
    assert_eq!(named(&error["details"]["valid"]), addressees, "{said}");
    assert!(!said.to_string().contains("Secret"), "{said}");
    assert_eq!(server.calls(), Vec::<Value>::new());
}

/// Words that would be private and for everyone on the card are refused before any call: the board shows private words to whom they are for, so a caller who meant to hide them would show them to every reader.
///
/// Scenario: `card comment ABC-1 --body Secret --private` with no `--to`, and with `--to everyone`; and then with `--to` each other addressee, run against a server that answers three times.
///
/// Expected behavior:
/// - the first two are refused `usage`, exit 2, with a fix that names the three whom private words may be for, `describe` alone to run next, and no `Secret`; no call is made of them;
/// - each other is sent as private.
#[test]
fn private_words_for_everyone_are_refused_before_any_call() {
    let server = recording((0..3).map(|_| Ok(answering(Committed::sample()))).collect());
    let line = "card comment ABC-1 --body Secret --private";

    for line in [line.to_owned(), format!("{line} --to everyone")] {
        let (exit, said) = answered(&line, &server);

        let error = &said["error"];
        assert_eq!((exit, &error["code"]), (2, &json!("usage")), "{line}");
        assert_eq!(
            error["message"],
            "The line gives `--private` to words that are for everyone on the card.",
            "{line}"
        );
        assert_eq!(
            said["fix"],
            "Give `card comment` `--to` with whom alone the words are for, `reporter`, `engineer` or `duplicate_reporters`, beside `--private`; or leave `--private` out.",
            "{line}"
        );
        assert_eq!(next_lines(&said), ["firstorder describe"], "{line}");
        assert!(!said.to_string().contains("Secret"), "{line}: {said}");
    }
    assert_eq!(server.calls(), Vec::<Value>::new());

    let someone = ["reporter", "engineer", "duplicate_reporters"];
    for to in someone {
        answered(&format!("{line} --to {to}"), &server);
    }
    let sent: Vec<Value> = server
        .calls()
        .iter()
        .map(|call| {
            let args = &call["command"]["args"];
            json!([args["to"], args["private"]])
        })
        .collect();
    assert_eq!(sent, someone.map(|to| json!([to, true])));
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
    let server = recording(Vec::new());
    let lines = [
        (
            "card comment ABC-1 --body Words --reply-to s3cret",
            "card comment",
            "--reply-to",
        ),
        (
            "card edit-comment ABC-1 --comment s3cret --body Words",
            "card edit-comment",
            "--comment",
        ),
        (
            "card withdraw-comment ABC-1 --comment s3cret",
            "card withdraw-comment",
            "--comment",
        ),
    ];

    for (line, command, flag) in lines {
        let (exit, said) = answered(line, &server);

        let error = &said["error"];
        assert_eq!((exit, &error["code"]), (2, &json!("usage")), "{line}");
        assert_eq!(
            error["message"],
            format!("This line gives `{flag}` a value that is not written `a UUID`."),
            "{line}"
        );
        let details = json!({"argument": flag, "written": "a UUID"});
        assert_eq!(error["details"], details, "{line}");
        assert_eq!(
            said["fix"],
            format!(
                "Give `{command}` each `{flag}` written `a UUID`, as `card show` of the card gives it under `comments`."
            ),
            "{line}"
        );
        assert_eq!(next_lines(&said), ["firstorder describe"], "{line}");
        assert!(!said.to_string().contains("s3cret"), "{line}: {said}");
    }
    assert_eq!(server.calls(), Vec::<Value>::new());
}

/// What a command of the words on a card writes is not put back whole by a later command, so each declares that it cannot be undone: a comment withdrawn stands on the card as withdrawn; an edit back to the first words leaves the comment at a later revision; and no command makes a withdrawn comment stand again. The program's test of a served card shows the three. A withdrawal destroys nothing, since the card keeps the words, so each declares that it writes.
///
/// Scenario: the three commands are found among every command.
///
/// Expected behavior:
/// - each declares that what it does cannot be undone, and that it writes.
#[test]
fn what_a_command_of_the_words_on_a_card_writes_is_not_put_back_whole() {
    let three = ["card comment", "card edit-comment", "card withdraw-comment"];
    let declared = three.map(|words| {
        let command = COMMANDS.iter().find(|command| command.words == words);
        command.map(|command| (command.reversible, json!(command.effect)))
    });

    assert_eq!(declared, [(); 3].map(|()| Some((false, json!("writes")))));
}
