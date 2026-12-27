// SPDX-License-Identifier: Apache-2.0
//! What a command to one card carries to the server and prints of its line, whichever leaf sends it.

use firstorder_cli::testing::words;
use firstorder_cli::{COMMANDS, takes};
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
        held || takes(&words(&format!("{line} {flag} {value}")))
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

/// A command to one card whose line does not read is refused by its key first, then by its own words, and then by the revision that it expects, printing each argument of its line as it was typed but an id or a revision that does not read, whichever it was refused for, before any call.
///
/// Scenario: a move and a link are each given a key that is none, a word of their own that does not read, a comment's id or a card's id, and a revision that is none; then the same with no key; then with no key and their own words mended; run against a server that answers nothing. Each id and each revision that does not read is `s3cret`.
///
/// Expected behavior:
/// - each is refused `bad_key`, then `bad_ref`, then `usage`, and the last two name the flag whose value does not read, and what such a value is;
/// - each prints the card, the role or the kind, a target that is an address, and the key where its line gives it, as they were typed; and no key and no link that the run would have made;
/// - no part of any answer holds `s3cret`, and no call is made.
#[test]
fn a_command_to_a_card_is_refused_by_its_key_then_its_words_then_its_revision() {
    let server = recording(Vec::new());
    let moved = json!({"card": "ABC-1", "to": "done"});
    let linked = json!({"card": "ABC-1", "kind": "duplicate"});
    let given = |args: &Value, name: &str, value: Value| {
        let mut args = args.clone();
        args[name] = value;
        args
    };
    let to_pull = json!({"form": "address", "locator": "example/widgets#12"});
    let key = "A command's key is 1 to 255 characters";
    let cites = "The value of `--cites` is no comment's id: an id is a UUID.";
    let card = "The value of `--card` is no card's id: an id is a UUID.";
    let expect = "The value of `--expect` is no revision: a revision is a whole number from 1.";
    let link = "card link ABC-1 --kind duplicate --expect s3cret";
    let lines = [
        (
            "card move ABC-1 done --expect s3cret --cites s3cret --key é".to_owned(),
            ("bad_key", key),
            given(&moved, "key", json!("é")),
        ),
        (
            "card move ABC-1 done --expect s3cret --cites s3cret".to_owned(),
            ("bad_ref", cites),
            moved.clone(),
        ),
        (
            "card move ABC-1 done --expect s3cret".to_owned(),
            ("usage", expect),
            moved.clone(),
        ),
        (
            format!("{link} --card s3cret --key é"),
            ("bad_key", key),
            given(&linked, "key", json!("é")),
        ),
        (
            format!("{link} --card s3cret"),
            ("bad_ref", card),
            linked.clone(),
        ),
        (
            format!("{link} --address example/widgets#12"),
            ("usage", expect),
            given(&linked, "target", to_pull),
        ),
    ];

    for (line, (code, sentence), args) in lines {
        let (_, said) = answered(&line, &server);

        assert_eq!(said["error"]["code"], code, "{line}");
        let message = said["error"]["message"].as_str().unwrap_or_default();
        assert!(message.starts_with(sentence), "{line}: {message}");
        assert_eq!(said["args"], args, "{line}");
        assert!(!said.to_string().contains("s3cret"), "{line}: {said}");
    }
    assert_eq!(server.calls(), Vec::<Value>::new());
}
