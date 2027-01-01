// SPDX-License-Identifier: Apache-2.0
//! `card comment --pass`: an agent's held words sent on, as the card's view gives them or as a file has them; what the card does not show is not sent, and what the line says wrong is refused before any call. Who may pass words on the server judges.

use client::Stop;
use serde_json::{Value, json};
use wire::board::{CardView, Committed};
use wire::{Code, Sample};

use firstorder_cli::testing::next_lines;

use super::{
    RefusedLine, answered, answering, assert_refused_before_any_call, assert_sends, first,
    recording,
};

/// The comment of the sample card whose words are held, and shown to the caller.
const HELD: &str = "00000000-0000-0000-0000-000000000020";

/// Its words, as the card's view gives them.
const WORDS: &str = "The export is empty where a customer has no policy.";

/// The comment of the sample card whose words are not shown to the caller.
const UNSHOWN: &str = "00000000-0000-0000-0000-00000000001f";

/// A comment that the sample card does not have.
const NONE: &str = "0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f";

/// The id that the key `k1` makes a comment, as Python's `hashlib` and `uuid` made it of the name `comment k1`.
const OF_K1: &str = "77d8b4f0-7644-8177-822d-39129ae8a917";

/// The id that the key `k2` makes a comment, as they made it of the name `comment k2`.
const OF_K2: &str = "13fb9a2f-747d-80e7-8bfb-d17981cedf11";

/// The file of the tests' own package that stands for the words that an engineer changed.
const FILE: &str = include_str!("../../../Cargo.toml");

/// Returns the sample card whose comments are of each sort.
fn commented() -> CardView {
    CardView::samples().remove(1)
}

/// Returns what a line prints of its `--pass` with `id`.
fn passing(id: &str) -> Value {
    json!({"form": "pass", "locator": id})
}

/// `card comment --pass` reads the card and sends the held comment's words on, as its view gives them, by the board's command `pass`; it says whom they are for only where the line does, since the board knows whom the agent meant; and it prints none of them, and what the server says still waits.
///
/// Scenario: a held comment of the card `ABC-1` is passed on by a line that says nothing more; by one that names the reporter, privately, at the revision 3, under the key `k2`; and by one that gives `--private` alone. Each runs against a server that answers the sample card, and then what a pass committed.
///
/// Expected behavior:
/// - each makes two calls: the read of the card, and the command `pass` with the new comment's id, which its key makes, the held one's, the held words, and whom they are for and that they are private only where the line says so;
/// - each prints its card, the held comment as `words`, its other arguments, the id that it made and its key, exits 0, and gives the server's `passed` as it came;
/// - each offers `card show` of its card first, and holds no held word.
#[test]
fn a_line_that_passes_held_words_on_sends_them_as_the_card_gives_them() {
    let committed = || Committed {
        passed: Some(Committed::PASSED.to_owned()),
        ..Committed::sample()
    };
    for (line, args, (key, expect), printed) in [
        (
            String::new(),
            json!({"comment": OF_K1, "passes": HELD, "body": WORDS}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "words": passing(HELD), "comment": OF_K1, "key": "k1"}),
        ),
        (
            " --to reporter --private --expect 3 --key k2".to_owned(),
            json!({"comment": OF_K2, "passes": HELD, "body": WORDS, "to": "reporter", "private": true}),
            ("k2", json!(3)),
            json!({"card": "ABC-1", "words": passing(HELD), "to": "reporter", "private": true, "comment": OF_K2, "expect": 3, "key": "k2"}),
        ),
        (
            " --private".to_owned(),
            json!({"comment": OF_K1, "passes": HELD, "body": WORDS, "private": true}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "words": passing(HELD), "private": true, "comment": OF_K1, "key": "k1"}),
        ),
    ] {
        let line = format!("card comment ABC-1 --pass {HELD}{line}");
        let card = answering(commented());
        let server = recording(vec![Ok(card), Ok(answering(committed()))]);

        let (exit, said) = answered(&line, &server);

        let command = json!({"command": "pass", "args": args});
        let sent = json!({"card": "ABC-1", "command": command, "key": key, "expect": expect});
        assert_eq!(server.calls(), [json!({"read": "ABC-1"}), sent], "{line}");
        assert_eq!((exit, &said["args"]), (0, &printed), "{line}");
        assert_eq!(said["result"]["passed"], Committed::PASSED, "{line}");
        assert_eq!(first(&said), "firstorder card show ABC-1", "{line}");
        assert!(!said.to_string().contains(WORDS), "{line}: {said}");
    }
}

/// With `--file` the words that are sent on are the file's, as it has them, and the card is not read.
///
/// Scenario: a held comment of the card `ABC-1` is passed on with `--file Cargo.toml`, a file of the tests' own package, from that package's folder.
///
/// Expected behavior:
/// - one call is made, `pass` with the file's whole text, and the file is printed by its name.
#[test]
fn the_words_of_a_file_are_passed_on_in_the_place_of_the_held_ones() {
    assert_sends([(
        format!("card comment ABC-1 --pass {HELD} --file Cargo.toml"),
        json!({"command": "pass", "args": {"comment": OF_K1, "passes": HELD, "body": FILE}}),
        ("k1", Value::Null),
        json!({"card": "ABC-1", "words": passing(HELD), "file": "Cargo.toml", "comment": OF_K1, "key": "k1"}),
    )]);
}

/// Words that the card does not show the caller are not sent on, and a card that the server does not give is refused as the server refuses it; nothing is sent after the read.
///
/// Scenario: `card comment ABC-1 --pass` names a comment of the sample card whose words the caller is not shown, and then one that the card does not have; and last a held one, of a card that the server refuses as none.
///
/// Expected behavior:
/// - the first two are refused `no_comment`, exit 3, in the sentence and with the fix that this test writes out, and offer `card show` of the card first;
/// - the last is `no_card`, exit 3, with the server's sentence and fix;
/// - each makes the read of the card and no other call, and prints its arguments, and no id that it made.
#[test]
fn what_the_card_does_not_show_is_not_passed_on() {
    let missing = Stop::new(Code::NoCard, "No card is named so.", "List the cards.");
    let card = || Ok(answering(commented()));
    let unshown = (
        "no_comment",
        "The card shows you no words of a comment of the id that `--pass` gives.",
        "Give `--pass` the id of a comment whose words `card show` of the card gives you under `comments`, or give words of your own by `--file`.",
    );

    for (id, answer, (code, message, fix)) in [
        (UNSHOWN, card(), unshown),
        (NONE, card(), unshown),
        (
            HELD,
            Err(Box::new(missing)),
            ("no_card", "No card is named so.", "List the cards."),
        ),
    ] {
        let server = recording(vec![answer]);

        let (exit, said) = answered(&format!("card comment ABC-1 --pass {id}"), &server);

        assert_eq!(server.calls(), [json!({"read": "ABC-1"})], "{id}");
        assert_eq!((exit, &said["error"]["code"]), (3, &json!(code)), "{said}");
        assert_eq!(said["error"]["message"], message);
        assert_eq!(said["fix"], fix);
        let args = json!({"card": "ABC-1", "words": passing(id)});
        assert_eq!(said["args"], args);
        if code == "no_comment" {
            let offered = ["firstorder card show ABC-1", "firstorder describe"];
            assert_eq!(next_lines(&said), offered);
        }
    }
}

/// What a line says wrong of words that it passes on is refused before any call, in the words of its own flags.
///
/// Scenario: `card comment ABC-1` is run with `--body` and `--file`; with `--pass` and `--reply-to`; with `--pass` and a file that is not there; and with `--pass`, privately, for everyone.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, in the sentence and with the fix that this test writes out, and prints its arguments but the words; no call is made.
#[test]
fn a_line_that_passes_words_on_wrongly_is_refused_before_any_call() {
    let usage = |message: &str, fix: &str, args: Value| {
        RefusedLine::new((2, "usage"), message, fix).printing(args)
    };
    let pass = format!("card comment ABC-1 --pass {HELD}");

    assert_refused_before_any_call([
        (
            "card comment ABC-1 --body Secret --file Cargo.toml".to_owned(),
            usage(
                "The line gives `--file` and no `--pass`, and the file's words are those that `--pass` sends on.",
                "Give `--pass` the held comment's id beside `--file`, or give the words by `--body`.",
                json!({"card": "ABC-1", "file": "Cargo.toml"}),
            ),
        ),
        (
            format!("{pass} --reply-to {NONE}"),
            usage(
                "The line gives `--pass` and `--reply-to`, and a comment that passes words on answers none of its own.",
                "Leave `--reply-to` out: whoever reads the comment finds, by the one that it passes on, what that one answers.",
                json!({"card": "ABC-1", "words": passing(HELD), "reply_to": NONE}),
            ),
        ),
        (
            format!("{pass} --file no-such-file.txt"),
            usage(
                "The file of `--file`, `no-such-file.txt`, cannot be read: No such file or directory (os error 2).",
                "Give `--file` a file that this user may read, or leave it out to send the words as they are held.",
                json!({"card": "ABC-1", "words": passing(HELD), "file": "no-such-file.txt"}),
            ),
        ),
        (
            format!("{pass} --private --to everyone"),
            usage(
                "The line gives `--private` to words that are for everyone on the card.",
                "Give `card comment` `--to` with whom the words are for, `reporter` or `engineer`, beside `--private`; or leave `--private` out.",
                json!({"card": "ABC-1", "words": passing(HELD), "private": true, "to": "everyone"}),
            ),
        ),
    ]);
}
