// SPDX-License-Identifier: Apache-2.0
//! `card split`: what it sends and prints, what it refuses before any call, and what it declares.

use firstorder_cli::COMMANDS;
use firstorder_cli::testing::next_lines;
use serde_json::{Value, json};
use wire::Sample;
use wire::board::Committed;

use super::{answered, answering, first, nothing_answered, recording};

/// The ids that the key `k1` makes the first two pieces of a split, as Python's `hashlib` and `uuid` made them of the names `piece 1 k1` and `piece 2 k1`.
const OF_K1: [&str; 2] = [
    "d079df91-9d69-8f7a-b2c8-a3ebac456cb3",
    "064559a4-2453-8d41-89f8-9b1eb2ec5783",
];

/// The id that the key `k2` makes the first piece, as they made it of the name `piece 1 k2`.
const OF_K2: &str = "87f3a11f-afc4-8fb0-b277-188c858cd2f0";

/// `card split` sends, by one call, the split of its card into the pieces of its line, in their order, each of the id that the run's key and its place make, and prints the ids and no title.
///
/// Scenario: `card split` of the card `ABC-1` into two pieces with no key, which makes `k1`, and into one at the revision 3 under the key `k2`, each title holding `Secret`, run against a server that answers each with what a command committed.
///
/// Expected behavior:
/// - each makes one call: its card, the split with each piece's id and title and nothing else, its key, and the revision expected, or none;
/// - each prints its card, its key, the revision where its line gives one, and the ids of its pieces under `cards`, in their order; exits 0; and offers `card show` of its card first;
/// - no answer holds `Secret`.
#[test]
fn card_split_sends_each_piece_under_an_id_of_its_key() {
    let [one, two] = OF_K1;
    let lines = [
        (
            r#"card split ABC-1 --pieces [{"title":"Secret1"},{"title":"Secret2"}]"#,
            json!([{"card": one, "title": "Secret1"}, {"card": two, "title": "Secret2"}]),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "cards": [one, two], "key": "k1"}),
        ),
        (
            r#"card split --pieces [{"title":"Secret3"}] ABC-1 --expect 3 --key k2"#,
            json!([{"card": OF_K2, "title": "Secret3"}]),
            ("k2", json!(3)),
            json!({"card": "ABC-1", "cards": [OF_K2], "expect": 3, "key": "k2"}),
        ),
    ];

    for (line, pieces, (key, expect), args) in lines {
        let server = recording(vec![Ok(answering(Committed::sample()))]);

        let (exit, said) = answered(line, &server);

        let command = json!({"command": "split", "args": {"pieces": pieces}});
        let call = json!({"card": "ABC-1", "command": command, "key": key, "expect": expect});
        assert_eq!(server.calls(), [call], "{line}");
        assert_eq!((exit, &said["args"]), (0, &args), "{line}");
        assert_eq!(first(&said), "firstorder card show ABC-1", "{line}");
        assert!(!said.to_string().contains("Secret"), "{line}: {said}");
    }
}

/// A split that nothing answered is offered again under the key that the run made, with a placeholder in the place of its pieces, whose titles are cards' words.
///
/// Scenario: `card split` of the card `ABC-1` into one piece, with no key, run against a server that nothing answered; the run makes the key `k1`.
///
/// Expected behavior:
/// - it is `away`, exit 7, and its first next action is the same line, with `<pieces>` for the pieces and with `--key k1`;
/// - it prints the id of the piece, and `Secret` nowhere.
#[test]
fn a_split_is_offered_again_without_its_titles() {
    let server = recording(vec![Err(Box::new(nothing_answered()))]);

    let (exit, said) = answered(r#"card split ABC-1 --pieces [{"title":"Secret"}]"#, &server);

    assert_eq!((exit, &said["error"]["code"]), (7, &json!("away")));
    assert_eq!(
        first(&said),
        "firstorder card split ABC-1 --pieces <pieces> --key k1"
    );
    assert_eq!(said["args"]["cards"], json!([OF_K1[0]]));
    assert!(!said.to_string().contains("Secret"), "{said}");
}

/// A value of `--pieces` that is no list of pieces is refused before any call, with how to write one, and with nothing of it said back; an id that the caller gives a piece is refused too, and never dropped, since the run makes each, and so is a second title of one piece, which would make no card.
///
/// Scenario: `card split` of the card `ABC-1` is run with a text that is no JSON, an object, an empty list, a list of a list, a list of a text, and lists of a piece with no title, with a title that is a number, with an id beside its title, and with two titles, each but the empty one holding `Secret`, against a server that answers nothing.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, naming `--pieces`, by the sentence and the fix written here;
/// - each offers `describe` alone, and holds no `Secret`;
/// - no call is made.
#[test]
fn a_value_that_is_no_list_of_pieces_is_refused_before_any_call() {
    let server = recording(Vec::new());

    for pieces in [
        "Secret",
        r#"{"title":"Secret"}"#,
        "[]",
        r#"[["Secret"]]"#,
        r#"["Secret"]"#,
        r#"[{"name":"Secret"}]"#,
        r#"[{"title":"Secret"},{"title":7}]"#,
        r#"[{"card":"0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f","title":"Secret"}]"#,
        r#"[{"title":"Read","title":"Secret"}]"#,
    ] {
        let (exit, said) = answered(&format!("card split ABC-1 --pieces {pieces}"), &server);

        let error = &said["error"];
        assert_eq!((exit, &error["code"]), (2, &json!("usage")), "{pieces}");
        assert_eq!(error["details"]["argument"], "--pieces", "{pieces}");
        assert_eq!(
            error["message"],
            "This line gives `--pieces` a value that is no JSON list of the pieces of a split.",
            "{pieces}"
        );
        assert_eq!(
            said["fix"],
            r#"Give `card split` `--pieces` a JSON list with an object for each piece, one at least, which holds its `title` and nothing else, as `[{"title":"Read the export"}]`, in one word of the line: the run makes each piece's id."#,
            "{pieces}"
        );
        assert_eq!(next_lines(&said), ["firstorder describe"], "{pieces}");
        assert!(!said.to_string().contains("Secret"), "{pieces}: {said}");
    }
    assert_eq!(server.calls(), Vec::<Value>::new());
}

/// `card split` declares that it writes, and that it cannot be undone: a piece is a card of its own, which no command joins to the card that it was split from.
///
/// Scenario: the command is found among every command.
///
/// Expected behavior:
/// - it declares that it writes, that what it does cannot be undone, that it reaches nothing outside, and the level 1.
#[test]
fn card_split_declares_that_it_writes_and_is_not_undone() {
    let split = COMMANDS
        .iter()
        .find(|command| command.words == "card split")
        .unwrap();

    assert_eq!(
        json!([split.effect, split.reversible, split.external, split.level]),
        json!(["writes", false, false, 1])
    );
}
