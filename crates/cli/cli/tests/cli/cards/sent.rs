// SPDX-License-Identifier: Apache-2.0
//! What a command to one card carries to the server, prints of its line and offers to run again, whichever leaf sends it, and what each command that changes a card declares.

use firstorder_cli::testing::shell_words;
use firstorder_cli::{COMMANDS, Command, takes};
use serde_json::{Value, json};
use wire::{Effect, Level};

use super::asks::no_options;
use super::evidence::no_entries;
use super::split::no_pieces;
use super::{
    ANOTHER_KEY, NO_KEY, RefusedLine, answered, assert_refused_before_any_call, assert_sends,
    first, nothing_answered, recording,
};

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

/// A list that a line gives as JSON is refused for each field that the program does not know, by its name, whichever flag gives the list: none is dropped in silence, and the line is not sent as less than its caller wrote. A name that is not written as a field is may be a card's words, and is not said back.
///
/// Scenario: of the card `ABC-1`, `card ask` is run with two options that each hold a `recommended` beside their key and their text; `card split` with a piece that holds `card`, the id that the run makes; and `card proof` with two entries, one whose run says beside its end that a part was skipped, and one whose reason stands beside a commit with its name misspelt, `comit`. Then `card split` is run with a piece whose other field is named `Secret words`. Each holds `Secret`, and the server answers nothing.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, by a sentence that names the flag and the fields alone, each once, by its path in its object, with the same under `fields`, and with the fix of a value that is no such list;
/// - the last is refused as a value that is no list of pieces is;
/// - none holds `Secret`, and no call is made.
#[test]
fn a_field_that_no_list_holds_is_refused_by_its_name_whichever_flag_gives_it() {
    let commit = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
    let option = json!({"key": "keep", "text": "Secret", "recommended": true});
    let piece = json!({"title": "Secret", "card": "0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f"});
    let ran =
        json!({"commit": commit, "command": "Secret", "ended": "passed", "skipped": ["Secret"]});
    let not_run = json!({"reason": "Secret", "comit": commit});
    let entries = json!([
        {"repository": "example/widgets", "said": {"ran": ran}},
        {"repository": "example/site", "said": {"not_run": not_run}},
    ]);
    let ask = "card ask ABC-1 --kind question --to reporter --need findable --question Why";
    let asked = json!({"card": "ABC-1", "kind": "question", "to": "reporter", "need": "findable"});
    let holding = |refused: RefusedLine, flag: &str, message: &str, fields: Value| RefusedLine {
        message: message.to_owned(),
        details: json!({"argument": flag, "fields": fields}),
        ..refused
    };

    assert_refused_before_any_call([
        (
            format!("{ask} --options '{}'", json!([option, option])),
            holding(
                no_options().printing(asked),
                "--options",
                "This line gives `--options` what the options of an ask do not hold: `recommended`.",
                json!(["recommended"]),
            ),
        ),
        (
            format!("card split ABC-1 --pieces '{}'", json!([piece])),
            holding(
                no_pieces(),
                "--pieces",
                "This line gives `--pieces` what the pieces of a split do not hold: `card`.",
                json!(["card"]),
            ),
        ),
        (
            format!("card proof ABC-1 --entries '{entries}'"),
            holding(
                no_entries(),
                "--entries",
                "This line gives `--entries` what the entries of a proof do not hold: `said.not_run.comit`, `said.ran.skipped`.",
                json!(["said.not_run.comit", "said.ran.skipped"]),
            ),
        ),
        (
            r#"card split ABC-1 --pieces '[{"title":"Read","Secret words":1}]'"#.to_owned(),
            no_pieces(),
        ),
    ]);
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

    assert_sends(lines);
}

/// A command to one card is refused first for an id or a revision that does not read, whichever its line gives first, as a wrong line that prints none of its arguments; then for its key, and then for its own words, printing each argument of its line as it was typed; all before any call.
///
/// Scenario: a move whose comment and whose revision do not read, each first, and a link whose card and whose revision do not, are each given a key that is none; then a link of an empty kind is given such a key, and then none; run against a server that answers nothing. Each id and each revision that does not read is `s3cret`.
///
/// Expected behavior:
/// - each of the first three is `usage`, exit 2, naming the flag that its line gives first and how its value is written, and prints no argument;
/// - the link of an empty kind is `bad_key` and then `bad_ref`, exit 6, and prints its card, its kind and its target, and the key where its line gives it, as they were typed; and no key and no link that the run would have made;
/// - each offers `describe` alone, no part of any answer holds `s3cret`, and no call is made.
#[test]
fn a_command_to_a_card_is_refused_by_its_ids_and_its_revision_then_its_key_then_its_words() {
    let target = json!({"form": "address", "locator": "example/widgets#12"});

    assert_refused_before_any_call([
        (
            "card move ABC-1 done --key é --cites s3cret --expect s3cret",
            RefusedLine::unwritten(
                "card move",
                "--cites",
                "a UUID",
                ", as `card show` of the card gives it under `comments`",
            ),
        ),
        (
            "card move ABC-1 done --key é --expect s3cret --cites s3cret",
            RefusedLine::unwritten(
                "card move",
                "--expect",
                "a whole number from 1",
                ", as `card show` of the card gives it under `revision`",
            ),
        ),
        (
            "card link ABC-1 --key é --kind duplicate --card s3cret --expect s3cret",
            RefusedLine::unwritten(
                "card link",
                "--card",
                "a UUID",
                ", as `card show` of the card to link to gives it under `id`",
            ),
        ),
        (
            "card link ABC-1 --address example/widgets#12 --kind '' --key é",
            RefusedLine::new((6, "bad_key"), NO_KEY, ANOTHER_KEY)
                .printing(json!({"card": "ABC-1", "kind": "", "target": target, "key": "é"})),
        ),
        (
            "card link ABC-1 --address example/widgets#12 --kind ''",
            RefusedLine::new(
                (6, "bad_ref"),
                "A link's kind is never empty.",
                "Give `--kind` a kind of link, as `pull` or `duplicate`.",
            )
            .printing(json!({"card": "ABC-1", "kind": "", "target": target})),
        ),
    ]);
}

/// `card move` and `card link` send the revision of the card that `--expect` names, print it among their arguments, and offer it again in the line to run again.
///
/// Scenario: `card move ABC-1 working --expect 3 --key k5` and then `card link ABC-1 --kind pull --address example/widgets#12 --expect 3`, under a new key `k1`, run against a server that nothing answered.
///
/// Expected behavior:
/// - each call expects the revision 3, and each line prints `expect` 3 among its arguments;
/// - each is `away`, exit 7, and its first next action is the same line: the move's with `--expect 3 --key k5`, the link's with `--expect 3 --key k1`.
#[test]
fn move_and_link_send_the_revision_that_they_expect() {
    let away = || Box::new(nothing_answered());
    let server = recording(vec![Err(away()), Err(away())]);

    let moved = answered("card move ABC-1 working --expect 3 --key k5", &server);
    let linked = answered(
        "card link ABC-1 --kind pull --address example/widgets#12 --expect 3",
        &server,
    );

    let calls = server.calls();
    assert_eq!(calls.len(), 2);
    for call in &calls {
        assert_eq!(call["expect"], 3, "{call}");
    }
    assert_eq!(moved.0, 7);
    assert_eq!(moved.1["error"]["code"], "away");
    assert_eq!(moved.1["args"]["expect"], 3);
    assert_eq!(
        first(&moved.1),
        "firstorder card move ABC-1 working --expect 3 --key k5"
    );
    assert_eq!(linked.0, 7);
    assert_eq!(linked.1["error"]["code"], "away");
    assert_eq!(linked.1["args"]["expect"], 3);
    assert_eq!(
        first(&linked.1),
        "firstorder card link ABC-1 --kind pull --address example/widgets#12 --expect 3 --key k1"
    );
}

/// A `card link` run with no `--key` that nothing answered offers to run first the same line, its words as typed, under the key that the run made and printed.
///
/// Scenario: `card link ABC-1 --kind pull --address multistable/firstorder#12` runs with no key, against a server that nothing answered; the run makes the key `k1`.
///
/// Expected behavior:
/// - it is `away`, with `k1` printed under `args`;
/// - its first next action is `card link ABC-1 --kind pull --address multistable/firstorder#12 --key k1`.
#[test]
fn a_link_that_nothing_answered_is_run_again_under_the_key_that_it_made() {
    let server = recording(vec![Err(Box::new(nothing_answered()))]);

    let (exit, said) = answered(
        "card link ABC-1 --kind pull --address multistable/firstorder#12",
        &server,
    );

    assert_eq!(exit, 7);
    assert_eq!(said["args"]["key"], "k1");
    assert_eq!(
        first(&said),
        "firstorder card link ABC-1 --kind pull --address multistable/firstorder#12 --key k1"
    );
}

/// Each command that changes a card declares that it writes, and destroys nothing, since a later command can add again what it takes away; and that it reaches nothing outside the program's own. Those of the marks on a card, but `card link`, of its asks and of its pieces are met first by one person on a real repository.
///
/// Scenario: each command of the list whose words open with `card`, but `card show`, `card list` and `card why`, is read for what its entry declares.
///
/// Expected behavior:
/// - each declares that it writes, and that it reaches nothing outside;
/// - `card tag`, `card untag`, `card pause`, `card resume`, `card unlink`, `card ask`, `card withdraw-ask`, `card answer` and `card split` are among them, each of the level 1.
#[test]
fn a_command_that_changes_a_card_declares_that_it_writes_and_reaches_nothing_outside() {
    // A card command that reads joins this exclusion by its words, never by the effect that it declares, so that one that writes and says that it reads does not pass by.
    let changing: Vec<&Command> = COMMANDS
        .iter()
        .filter(|command| {
            command.words.starts_with("card ")
                && !["card show", "card list", "card why"].contains(&command.words)
        })
        .collect();

    for command in &changing {
        let declared = (command.effect, command.external);
        assert_eq!(
            declared,
            (Effect::Writes, false),
            "{}: a card command that reads joins the exclusion of `card show`, `card list` and `card why`, by its words",
            command.words
        );
    }
    for words in [
        "card tag",
        "card untag",
        "card pause",
        "card resume",
        "card unlink",
        "card ask",
        "card withdraw-ask",
        "card answer",
        "card split",
    ] {
        let command = changing.iter().find(|command| command.words == words);
        let level = command.map(|command| command.level);
        assert_eq!(level, Some(Level::One), "{words}");
    }
}
