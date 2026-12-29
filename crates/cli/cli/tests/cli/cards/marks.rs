// SPDX-License-Identifier: Apache-2.0
//! The commands of the marks on a card, `card tag`, `card untag` and `card unlink`: what each sends, what each refuses before any call, and what each declares.

use std::ffi::OsString;

use firstorder_cli::testing::{answered_json, next_lines, program};
use firstorder_cli::{COMMANDS, Program};
use serde_json::{Value, json};
use wire::Sample;
use wire::board::Committed;

use super::{answered, answering, first, nothing_answered, recording};

/// The id of a link on the card.
const LINK: &str = "0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f";

/// Each command of the marks on a card sends, by one call, the board's command that its line says, with each argument that the line gives, and prints the line but for a card's words.
///
/// Scenario: a tag and an untag of a name that holds a colon, the first under the key `k2` and at the revision 3; and an unlink for the reason `Secret`, at the revision 4, each of the card `ABC-1`, run against a server that answers each with what a command committed. A line that gives no key makes `k1`.
///
/// Expected behavior:
/// - each makes one call: its card, the board's command with the arguments of its line and no other, its key, and the revision expected, or none;
/// - each prints its card, its arguments and its key, exits 0, and offers `card show` of its card first;
/// - no answer holds `Secret`.
#[test]
fn a_command_of_the_marks_on_a_card_sends_what_its_line_says() {
    let lines = [
        (
            "card tag ABC-1 --name area:log --expect 3 --key k2".to_owned(),
            json!({"command": "tag", "args": {"name": "area:log"}}),
            ("k2", json!(3)),
            json!({"card": "ABC-1", "name": "area:log", "expect": 3, "key": "k2"}),
        ),
        (
            "card untag --name area:log ABC-1".to_owned(),
            json!({"command": "untag", "args": {"name": "area:log"}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "name": "area:log", "key": "k1"}),
        ),
        (
            format!("card unlink ABC-1 --link {LINK} --reason Secret --expect 4"),
            json!({"command": "unlink", "args": {"link": LINK, "reason": "Secret"}}),
            ("k1", json!(4)),
            json!({"card": "ABC-1", "link": LINK, "expect": 4, "key": "k1"}),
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

/// An unlink that nothing answered is offered again as it was typed, under the key that the run made, but for its reason, whose place a placeholder holds.
///
/// Scenario: `card unlink ABC-1` of a link, for the reason `Secret`, runs with no key, against a server that nothing answered; the run makes the key `k1`.
///
/// Expected behavior:
/// - it is `away`, exit 7, and its first next action is the same line with `--reason <reason>` and `--key k1`;
/// - what it prints holds `Secret` nowhere.
#[test]
fn an_unlink_that_nothing_answered_is_offered_again_without_its_reason() {
    let server = recording(vec![Err(Box::new(nothing_answered()))]);

    let (exit, said) = answered(
        &format!("card unlink ABC-1 --link {LINK} --reason Secret"),
        &server,
    );

    assert_eq!((exit, &said["error"]["code"]), (7, &json!("away")));
    assert_eq!(
        first(&said),
        format!("firstorder card unlink ABC-1 --link {LINK} --reason <reason> --key k1")
    );
    assert!(!said.to_string().contains("Secret"), "{said}");
}

/// A line whose link is no id, or whose tag has no name, is refused before any call, with what to give in its place.
///
/// Scenario: `card unlink ABC-1` of the link `s3cret`, which is no id; and `card tag ABC-1` and `card untag ABC-1` of an empty name, each run against a server that answers nothing.
///
/// Expected behavior:
/// - the link is a wrong line, `usage`, exit 2, with its flag and `a UUID` under `argument` and `written`, by a sentence that names the flag alone and a fix that says where the card's view gives such an id;
/// - each empty name is `bad_ref`, exit 6, by a fix that shows a tag's name;
/// - each offers `describe` alone, and holds no `s3cret`;
/// - no call is made.
#[test]
fn a_mark_that_a_line_does_not_name_is_refused_before_any_call() {
    let server = recording(Vec::new());
    let unnamed = "Give `--name` the name of a tag, as `needs-data`.";
    let lines: [(&[&str], _, _, _, _); 3] = [
        (
            &[
                "card", "unlink", "ABC-1", "--link", "s3cret", "--reason", "Moved",
            ],
            (2, "usage"),
            json!({"argument": "--link", "written": "a UUID"}),
            "This line gives `--link` a value that is not written `a UUID`.",
            "Give `card unlink` each `--link` written `a UUID`, as `card show` of the card gives it under `links`.",
        ),
        (
            &["card", "tag", "ABC-1", "--name", ""],
            (6, "bad_ref"),
            Value::Null,
            "A tag's name is never empty.",
            unnamed,
        ),
        (
            &["card", "untag", "ABC-1", "--name", ""],
            (6, "bad_ref"),
            Value::Null,
            "A tag's name is never empty.",
            unnamed,
        ),
    ];

    for (line, (status, code), details, message, fix) in lines {
        let program = Program {
            transport: &server,
            ..program()
        };
        let words: Vec<OsString> = line.iter().map(OsString::from).collect();
        let (exit, said) = answered_json(&program, &words, std::io::empty()).unwrap();

        let error = &said["error"];
        assert_eq!((exit, &error["code"]), (status, &json!(code)), "{line:?}");
        assert_eq!(error["details"], details, "{line:?}");
        assert_eq!(error["message"], message, "{line:?}");
        assert_eq!(said["fix"], fix, "{line:?}");
        assert_eq!(next_lines(&said), ["firstorder describe"], "{line:?}");
        assert!(!said.to_string().contains("s3cret"), "{line:?}: {said}");
    }
    assert_eq!(server.calls(), Vec::<Value>::new());
}

/// Each command of the marks on a card declares that it writes, since a later command can add again what it takes away, and that it cannot be undone: a tag may give its card a type, which an untag leaves; a tag that a card carried plain may, added again, take effects; and a link added again has another id. Each is met first by one person on a real repository.
///
/// Scenario: the three commands are found among every command.
///
/// Expected behavior:
/// - each declares that it writes, that what it does cannot be undone, that it reaches nothing outside, and the level 1.
#[test]
fn a_command_of_the_marks_on_a_card_declares_that_it_writes_and_is_not_undone() {
    let three = ["card tag", "card untag", "card unlink"];
    let declared = three.map(|words| {
        let command = COMMANDS.iter().find(|command| command.words == words);
        command.map(|command| {
            json!([
                command.effect,
                command.reversible,
                command.external,
                command.level
            ])
        })
    });

    assert_eq!(
        declared,
        [(); 3].map(|()| Some(json!(["writes", false, false, 1])))
    );
}
