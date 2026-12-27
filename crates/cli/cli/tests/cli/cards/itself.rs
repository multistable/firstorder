// SPDX-License-Identifier: Apache-2.0
//! The commands that change the card itself, `card edit`, `card take`, `card hand-back`, `card assign`, `card close` and `card reopen`: what each sends, what each refuses before any call, and what each declares of its undoing.

use std::ffi::OsString;

use firstorder_cli::testing::{next_lines, program, words};
use firstorder_cli::{COMMANDS, Program, run, takes};
use serde_json::{Value, json};
use wire::Sample;
use wire::board::Committed;

use super::{answered, answering, first, recording};

/// The contract of the board's commands, as the repository holds it.
const CONTRACT: &str = include_str!("../../../../../../contracts/commands.json");

/// Returns what [`CONTRACT`] says of the type `name`.
pub(super) fn published(name: &str) -> Value {
    let contract: Value = serde_json::from_str(CONTRACT).unwrap();
    contract["$defs"][name].clone()
}

/// An actor's id.
const ACTOR: &str = "0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f";

/// Each command that changes the card itself sends, by one call, the board's command that its line says, with each argument that the line gives, and prints the line but for a card's words.
///
/// Scenario: an edit of every field, under the key `k5` and at the revision 3, and one of the priority alone; a take; a hand back; an assignment to an engineer and one to an owner; a close with words and one without; and a reopen, each of the card `ABC-1`, run against a server that answers each with what a command committed. Each title, body, closing's words and reason holds `Secret`. A line that gives no key makes `k1`.
///
/// Expected behavior:
/// - each makes one call: its card, the board's command with the arguments of its line and no other, its key, and the revision expected, or none; the owner's is `set-owner`, and the priority a number;
/// - each prints its card, its arguments and its key, exits 0, and offers `card show` of its card first;
/// - no answer holds `Secret`.
#[test]
fn a_command_to_the_card_itself_sends_what_its_line_says() {
    let lines = [
        (
            "card edit ABC-1 --title Secret1 --body Secret2 --type bug --priority 1 --expect 3 --key k5".to_owned(),
            json!({"command": "edit", "args": {"title": "Secret1", "body": "Secret2", "type": "bug", "priority": 1}}),
            ("k5", json!(3)),
            json!({"card": "ABC-1", "type": "bug", "priority": "1", "expect": 3, "key": "k5"}),
        ),
        (
            "card edit --priority 0 ABC-1".to_owned(),
            json!({"command": "edit", "args": {"priority": 0}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "priority": "0", "key": "k1"}),
        ),
        (
            "card take ABC-1".to_owned(),
            json!({"command": "take", "args": {}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "key": "k1"}),
        ),
        (
            "card hand-back ABC-1".to_owned(),
            json!({"command": "hand-back", "args": {}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "key": "k1"}),
        ),
        (
            format!("card assign ABC-1 --engineer {ACTOR}"),
            json!({"command": "assign", "args": {"engineer": ACTOR}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "actor": {"form": "engineer", "locator": ACTOR}, "key": "k1"}),
        ),
        (
            format!("card assign ABC-1 --owner {ACTOR}"),
            json!({"command": "set-owner", "args": {"owner": ACTOR}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "actor": {"form": "owner", "locator": ACTOR}, "key": "k1"}),
        ),
        (
            "card close ABC-1 --how not_planned --words Secret3".to_owned(),
            json!({"command": "close", "args": {"how": "not_planned", "words": "Secret3"}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "how": "not_planned", "key": "k1"}),
        ),
        (
            "card close ABC-1 --how merged".to_owned(),
            json!({"command": "close", "args": {"how": "merged"}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "how": "merged", "key": "k1"}),
        ),
        (
            "card reopen ABC-1 --reason Secret4".to_owned(),
            json!({"command": "reopen", "args": {"reason": "Secret4"}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "key": "k1"}),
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

/// The ways to close a card and the priorities that the command line takes are those that the contract of the board's commands publishes: a way that the language gains, and that the command does not take, fails here.
///
/// Scenario: the contract is read for the known ways to close a card, and for the least and the greatest priority; `card close` is asked with each way and `card edit` with each priority; and then each is run with `Secret`, which is neither, against a server that answers nothing.
///
/// Expected behavior:
/// - the program takes each way and each priority of the contract;
/// - `Secret` is refused `usage`, exit 2, naming the flag, with the contract's values and no other under `valid`, in the contract's order, and is not said back;
/// - no call is made.
#[test]
fn the_ways_to_close_a_card_and_its_priorities_are_those_of_the_contract() {
    let hows = published("Closing")["examples"].clone();
    let priority = published("Priority");
    let least = priority["minimum"].as_u64().unwrap();
    let priorities: Vec<String> = (least..=priority["maximum"].as_u64().unwrap())
        .map(|number| number.to_string())
        .collect();
    let server = recording(Vec::new());
    let choices = [
        ("card close ABC-1 --how", "--how", hows),
        (
            "card edit ABC-1 --priority",
            "--priority",
            json!(priorities),
        ),
    ];

    for (line, flag, valid) in choices {
        let each = valid.as_array().unwrap();
        assert!(!each.is_empty(), "{flag}");
        for value in each {
            let line = format!("{line} {}", value.as_str().unwrap());
            assert!(takes(&words(&line)), "{line}");
        }
        let (exit, said) = answered(&format!("{line} Secret"), &server);

        let error = &said["error"];
        assert_eq!((exit, &error["code"]), (2, &json!("usage")), "{said}");
        assert_eq!(
            error["details"],
            json!({"argument": flag, "valid": valid}),
            "{said}"
        );
        assert!(!said.to_string().contains("Secret"), "{said}");
    }
    assert_eq!(server.calls(), Vec::<Value>::new());
}

/// A line whose own values the leaf does not read is refused before any call, with what to give in their place, and says none of them back.
///
/// Scenario: `card edit ABC-1` with no field to change, and with an empty type; and `card assign ABC-1` to the engineer and to the owner `s3cret`, which is no id, each run against a server that answers nothing.
///
/// Expected behavior:
/// - the edit of nothing is refused `usage`, exit 2, and its fix names the four flags; the empty type `bad_ref`, exit 6, and its fix names `--type`;
/// - each actor is refused `bad_ref`, exit 6, by a sentence that names the flag alone, and its fix names the flag and where a card view gives such an id;
/// - each prints its card, offers `describe` alone, and holds no `s3cret`;
/// - no call is made.
#[test]
fn a_value_that_a_command_to_the_card_itself_does_not_read_is_refused_before_any_call() {
    let server = recording(Vec::new());
    let lines: [(&[&str], _, _, _); 4] = [
        (
            &["card", "edit", "ABC-1"],
            (2, "usage"),
            "The line gives nothing to change.",
            "Give `card edit` one at least of `--title`, `--body`, `--type` and `--priority`, each with its new value.",
        ),
        (
            &["card", "edit", "ABC-1", "--type", ""],
            (6, "bad_ref"),
            "A card's type is never empty.",
            "Give `--type` the name of a type of card, as `bug`, or leave it out.",
        ),
        (
            &["card", "assign", "ABC-1", "--engineer", "s3cret"],
            (6, "bad_ref"),
            "The value of `--engineer` is no actor's id: an id is a UUID.",
            "Give `--engineer` the id of an engineer, as the view of a card that they answer for gives it under `engineer`.",
        ),
        (
            &["card", "assign", "ABC-1", "--owner", "s3cret"],
            (6, "bad_ref"),
            "The value of `--owner` is no actor's id: an id is a UUID.",
            "Give `--owner` the id of a person, as the view of a card that they own gives it under `owner`.",
        ),
    ];

    for (line, (status, code), message, fix) in lines {
        let program = Program {
            transport: &server,
            ..program()
        };
        let words: Vec<OsString> = line.iter().map(OsString::from).collect();
        let mut printed = Vec::new();
        let exit = run(&program, &words, std::io::empty(), &mut printed).unwrap();
        let said: Value = serde_json::from_slice(&printed).unwrap();

        let error = &said["error"];
        assert_eq!((exit, &error["code"]), (status, &json!(code)), "{line:?}");
        assert_eq!(error["message"], message, "{line:?}");
        assert_eq!(said["fix"], fix, "{line:?}");
        assert_eq!(said["args"]["card"], "ABC-1", "{line:?}");
        assert_eq!(next_lines(&said), ["firstorder describe"], "{line:?}");
        assert!(!said.to_string().contains("s3cret"), "{line:?}: {said}");
    }
    assert_eq!(server.calls(), Vec::<Value>::new());
}

/// What a command to the card itself changes is not always put back whole by a later command, so each declares that it cannot be undone: an edit may give a card its first type, and an assignment its first engineer, and no command takes either away; a hand back gives a card to the program alone, and a take to its caller alone, whoever held it before; a reopen takes a closed card to working or intake, whichever role it left, and a move back to its role puts it back, but may give an engineer to a card that had none; and a card closed again after a reopen is closed at a new time. The program's test of a served card shows the edit's, and where a reopen takes a closed card.
///
/// Scenario: the six commands are found among every command.
///
/// Expected behavior:
/// - each declares that what it does cannot be undone.
#[test]
fn what_a_command_to_the_card_itself_changes_is_not_put_back_whole() {
    let six = [
        "card edit",
        "card take",
        "card hand-back",
        "card assign",
        "card close",
        "card reopen",
    ];
    let undone = six.map(|words| {
        let command = COMMANDS.iter().find(|command| command.words == words);
        command.map(|command| command.reversible)
    });

    assert_eq!(undone, [Some(false); 6]);
}
