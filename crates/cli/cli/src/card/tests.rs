// SPDX-License-Identifier: Apache-2.0
//! The line to run again of a command to one card that takes a card's words, a flag alone and a value that a shell would part, and what such a command prints: no command of the list takes all three, so no caller can show it.

use client::testing::Answering;
use client::{Read, Stop};
use serde_json::{Value, json};
use wire::board::{Committed, Note};
use wire::{Code, Envelope, Level};

use super::{Made, Sending};
use crate::answers::{Answer, Program};
use crate::commands::{Command, Effect};
use crate::testing::program;
use crate::words::{Flag, Form, Given, Need, Place, Places, Takes};

/// A command to one card that no list of the program holds: `card planted`, which takes a card, `--text` with a card's words, `--private` alone, `--to` with its value, `--expect` and `--key`.
const PLANTED: Command = Command {
    words: "card planted",
    says: "Plant words on a card.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::Three,
    examples: &["card planted ABC-1 --text Words"],
    given: "and one card with `--text`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            Flag::required("--text"),
            Flag {
                name: "--private",
                takes: Takes::Nothing,
                need: Need::Optional,
            },
            Flag::valued("--to"),
            Flag::valued("--expect"),
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&planted(program, given)),
};

/// Answers [`PLANTED`]: a note of its words, with an id made once its key is read.
fn planted(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let sending = Sending {
        entry: &PLANTED,
        given,
        card: given.places[0],
        args: vec![("private", Value::from(given.alone.contains("--private")))],
        words: &["--text"],
    };
    sending.sent(program, |key| {
        Ok(Made {
            command: wire::board::Command::Note(Note {
                text: given.value("--text").unwrap().to_owned(),
            }),
            ids: vec![("planted", Value::from(format!("made of {key}")))],
        })
    })
}

/// The line to run again holds each word that its caller typed, each one word of a shell, in the order of the command's form and then the run's key; but a card's words stand there as placeholders, and are printed nowhere, since no line that the program writes holds them.
///
/// Scenario: `card planted 'A 1' --text Secret --private --to "the reporter's" --expect 3` runs under a new key `k1`, against a server that nothing answered; its leaf says that `--text` holds a card's words, and makes the id `made of k1`.
///
/// Expected behavior:
/// - the one call holds the words, at the revision 3;
/// - it prints the card, what its leaf gives, the id, the revision and the key;
/// - it offers first the same line, `--text <text>` in its place, with what `text` takes;
/// - what it prints holds the words nowhere.
#[test]
fn the_line_to_run_again_holds_what_was_typed_and_no_words_of_a_card() {
    let away = Stop::new(Code::Away, "Nothing answered.", "Send it again.");
    let server = Answering::new(vec![Err(Box::new(away))]);
    let program = Program {
        transport: &server,
        ..program()
    };
    let given = Given {
        places: vec!["A 1"],
        named: [
            ("--text", "Secret"),
            ("--to", "the reporter's"),
            ("--expect", "3"),
        ]
        .into(),
        alone: ["--private"].into(),
    };

    let said = serde_json::to_value(planted(&program, &given)).unwrap();

    assert_eq!(server.calls()[0]["command"]["args"]["text"], "Secret");
    assert_eq!(server.calls()[0]["expect"], 3);
    let args =
        json!({"card": "A 1", "private": true, "planted": "made of k1", "expect": 3, "key": "k1"});
    assert_eq!(said["args"], args);
    let again = json!({
        "command": r"firstorder card planted 'A 1' --text <text> --private --to 'the reporter'\''s' --expect 3 --key k1",
        "description": "Plant words on a card.",
        "params": {"text": {"description": "The text that was given before."}},
    });
    assert_eq!(said["next_actions"][0], again);
    assert!(!said.to_string().contains("Secret"), "{said}");
}
