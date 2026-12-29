// SPDX-License-Identifier: Apache-2.0
//! What a command to one card carries to the server and prints of its line, whichever leaf sends it.

use std::ffi::OsString;

use firstorder_cli::testing::{answered_json, program, shell_words};
use firstorder_cli::{COMMANDS, Program, takes};
use serde_json::{Value, json};
use wire::board::Committed;
use wire::{Effect, Sample};

use super::{answered, answering, first, recording};

/// Each card command that sends a command to a card takes the revision that its caller expects the card at, and the command's key; `card create`, whose card is not there yet, takes the key alone.
///
/// Scenario: each example of each command of the group `card` that writes is given `--expect 3`, and then `--key k7`, each at its end, where it holds none.
///
/// Expected behavior:
/// - the program takes each line with a key;
/// - it takes each line with a revision, but for `card create`'s.
#[test]
fn each_command_to_a_card_takes_the_revision_and_the_key() {
    let writes = COMMANDS
        .iter()
        .filter(|command| command.words.starts_with("card ") && command.effect != Effect::Reads);
    let given = |line: &str, flag: &str, value: &str| {
        let held = line.split(' ').any(|word| word == flag);
        held || takes(&shell_words(&format!("{line} {flag} {value}")).unwrap())
    };
    let mut sent = Vec::new();

    for command in writes {
        for line in command.examples {
            let creates = command.words == "card create";
            assert!(given(line, "--key", "k7"), "{line}");
            assert_eq!(given(line, "--expect", "3"), !creates, "{line}");
        }
        sent.push(command.words);
    }
    assert!(sent.contains(&"card move") && sent.contains(&"card link"));
}

/// `card move` and `card link` each send, by one call, the command that their line says, to the card as it is named, under the run's key and at the revision that the line expects, and print what was sent.
///
/// Scenario: a move with its card and its role alone; a move citing a comment, expecting the revision 3, under the key `k5`; a link to a pull, expecting the revision 4; and a link to a card, under the key `k2`, run against a server that answers each with what a command committed. A line that gives no key makes `k1`.
///
/// Expected behavior:
/// - each makes one call: its card, its command with each argument that its line gives, its key, and the revision expected, or none;
/// - a link carries the id that its key makes, and prints it;
/// - each prints its card, its arguments, the comment that a move cites and the target of a link among them, the revision where the line expects one, and its key, exits 0, and offers `card show` of its card first.
#[test]
fn a_command_to_a_card_carries_and_prints_what_its_line_says() {
    let comment = "00000000-0000-0000-0000-000000000007";
    let other = "0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f";
    let first_link = "b1c23745-e8a7-898e-9b3f-adf88f6f88d7";
    let second_link = "ad1998c5-e0b2-8daf-9199-ab53246b60bf";
    let lines = [
        (
            "card move ABC-1 working".to_owned(),
            json!({"command": "move", "args": {"to": "working"}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "to": "working", "key": "k1"}),
        ),
        (
            format!("card move --key k5 --expect 3 ABC-1 done --cites {comment}"),
            json!({"command": "move", "args": {"to": "done", "cites": comment}}),
            ("k5", Value::from(3)),
            json!({"card": "ABC-1", "to": "done", "cites": comment, "expect": 3, "key": "k5"}),
        ),
        (
            "card link ABC-1 --kind pull --address example/widgets#12 --expect 4".to_owned(),
            json!({"command": "link", "args": {
                "link": first_link,
                "kind": "pull",
                "target": {"form": "address", "locator": "example/widgets#12"},
            }}),
            ("k1", Value::from(4)),
            json!({
                "card": "ABC-1",
                "kind": "pull",
                "target": {"form": "address", "locator": "example/widgets#12"},
                "link": first_link,
                "expect": 4,
                "key": "k1",
            }),
        ),
        (
            format!("card link --card {other} --kind duplicate --key k2 ABC-1"),
            json!({"command": "link", "args": {
                "link": second_link,
                "kind": "duplicate",
                "target": {"form": "card", "locator": other},
            }}),
            ("k2", Value::Null),
            json!({
                "card": "ABC-1",
                "kind": "duplicate",
                "target": {"form": "card", "locator": other},
                "link": second_link,
                "key": "k2",
            }),
        ),
    ];

    for (line, command, (key, expect), args) in lines {
        let server = recording(vec![Ok(answering(Committed::sample()))]);

        let (exit, said) = answered(&line, &server);

        let call = json!({"card": "ABC-1", "command": command, "key": key, "expect": expect});
        assert_eq!(server.calls(), [call], "{line}");
        assert_eq!((exit, &said["args"]), (0, &args), "{line}");
        assert_eq!(first(&said), "firstorder card show ABC-1", "{line}");
    }
}

/// A command to one card is refused first for an id or a revision that does not read, whichever its line gives first, as a wrong line that prints none of its arguments; then for its key, and then for its own words, printing each argument of its line as it was typed; all before any call.
///
/// Scenario: a move whose comment and whose revision do not read, each first, and a link whose card and whose revision do not, are each given a key that is none; then a link of an empty kind is given such a key, and then none; run against a server that answers nothing. Each id and each revision that does not read is `s3cret`.
///
/// Expected behavior:
/// - each of the first three is `usage`, naming the flag that its line gives first and how its value is written, and prints no argument;
/// - the link of an empty kind is `bad_key` and then `bad_ref`, and prints its card, its kind and its target, and the key where its line gives it, as they were typed; and no key and no link that the run would have made;
/// - no part of any answer holds `s3cret`, and no call is made.
#[test]
fn a_command_to_a_card_is_refused_by_its_ids_and_its_revision_then_its_key_then_its_words() {
    let server = recording(Vec::new());
    let comment = "This line gives `--cites` a value that is not written `a UUID`.";
    let card = "This line gives `--card` a value that is not written `a UUID`.";
    let revision =
        "This line gives `--expect` a value that is not written `a whole number from 1`.";
    let key = "A command's key is 1 to 255 characters";
    let kind = "A link's kind is never empty.";
    let moving = ["card", "move", "ABC-1", "done", "--key", "é"];
    let linking = ["card", "link", "ABC-1", "--key", "é", "--kind", "duplicate"];
    let cited = ["--cites", "s3cret"];
    let expected = ["--expect", "s3cret"];
    let other = ["--card", "s3cret"];
    let unkind = "card link ABC-1 --address example/widgets#12 --kind".split(' ');
    let unkind: Vec<&str> = unkind.chain([""]).collect();
    let target = json!({"form": "address", "locator": "example/widgets#12"});
    let lines = [
        (
            [&moving[..], &cited, &expected].concat(),
            ("usage", comment),
            Value::Null,
        ),
        (
            [&moving[..], &expected, &cited].concat(),
            ("usage", revision),
            Value::Null,
        ),
        (
            [&linking[..], &other, &expected].concat(),
            ("usage", card),
            Value::Null,
        ),
        (
            [&unkind[..], &["--key", "é"]].concat(),
            ("bad_key", key),
            json!({"card": "ABC-1", "kind": "", "target": target, "key": "é"}),
        ),
        (
            unkind,
            ("bad_ref", kind),
            json!({"card": "ABC-1", "kind": "", "target": target}),
        ),
    ];

    for (line, (code, sentence), args) in lines {
        let program = Program {
            transport: &server,
            ..program()
        };
        let words: Vec<OsString> = line.iter().map(OsString::from).collect();
        let (_, said) = answered_json(&program, &words, std::io::empty()).unwrap();

        assert_eq!(said["error"]["code"], code, "{line:?}");
        let message = said["error"]["message"].as_str().unwrap_or_default();
        assert!(message.starts_with(sentence), "{line:?}: {message}");
        assert_eq!(said["args"], args, "{line:?}");
        assert!(!said.to_string().contains("s3cret"), "{line:?}: {said}");
    }
    assert_eq!(server.calls(), Vec::<Value>::new());
}
