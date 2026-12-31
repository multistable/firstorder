// SPDX-License-Identifier: Apache-2.0
//! The entries of `board.toml`: what one leaves out stays left out and is in force from the default board, whether a board is open among it, and what its id may be.

use firstorder_wire::object::BoardSpec;
use firstorder_wire::policy::{Board, Boards, default_board};
use serde_json::json;

use super::BOARDS;

/// Returns the message of the refusal of `text` as a board file, and the text that it points at.
fn refused(text: &str) -> (String, &str) {
    let refusal = toml::from_str::<Boards>(text).unwrap_err();
    let at = text.get(refusal.span().unwrap()).unwrap();
    (refusal.message().to_owned(), at)
}

/// What an entry leaves out is kept as left out, so that a reader is told what the organisation wrote and no more, and is in force from the default board, but for the prefix, which is the id's letters.
///
/// Scenario: a board file is read that lists `web-shop2` by its id alone, and then `ops`, closed, with a reopen window of 3 days; and its boards are asked for as they are in force.
///
/// Expected behavior:
/// - the first entry's spec gives nothing, and the second's its openness and its window alone;
/// - in force, in the file's order, the first has the prefix `WEBSHOP` and each other value of the default board, and the second the prefix `OPS`, its own openness and window, and the rest of the default board's.
#[test]
fn what_a_board_leaves_out_stays_left_out() {
    let text = "[[board]]\nid = \"web-shop2\"\n\n[[board]]\nid = \"ops\"\nopen = false\nreopen_within_days = 3\n";

    let read: Boards = toml::from_str(text).unwrap();
    let in_force = read.in_force(default_board());

    let specs: Vec<(&str, &BoardSpec)> = read
        .board
        .iter()
        .map(|entry| (entry.id.as_str(), &entry.spec))
        .collect();
    let given = BoardSpec {
        open: Some(false),
        reopen_within_days: Some(3),
        ..BoardSpec::default()
    };
    assert_eq!(
        specs,
        [("web-shop2", &BoardSpec::default()), ("ops", &given)]
    );
    assert_eq!(
        in_force,
        [
            Board {
                id: "web-shop2".parse().unwrap(),
                prefix: "WEBSHOP".to_owned().try_into().unwrap(),
                ..default_board().clone()
            },
            Board {
                id: "ops".parse().unwrap(),
                prefix: "OPS".to_owned().try_into().unwrap(),
                open: false,
                reopen_within_days: 3,
                ..default_board().clone()
            },
        ]
    );
}

/// An entry says each key of a board once and by its own name, whatever it leaves out.
///
/// Scenario: an entry of an id and one more key is read: `colour`, which no board has; then an entry with no id; and then one whose window is a text.
///
/// Expected behavior:
/// - the first is refused at the key, by its name;
/// - the second is refused for want of its id;
/// - the third is refused at the text.
#[test]
fn an_entry_takes_its_own_keys_alone() {
    let (unknown, key) = refused("[[board]]\nid = \"ops\"\ncolour = \"red\"\n");
    let (missing, _) = refused("[[board]]\nopen = false\n");
    let (_, text) = refused("[[board]]\nid = \"ops\"\nreopen_within_days = \"3\"\n");

    assert!(unknown.contains("unknown field `colour`"), "{unknown}");
    assert_eq!(key, "colour");
    assert_eq!(missing, "missing field `id`");
    assert_eq!(text, "\"3\"");
}

/// A board's id is a slug, as every object's is, so that whatever names a board can address it.
///
/// Scenario: an entry is read under each of seven ids that are no slug, one of 64 characters among them, and under one of 63 characters.
///
/// Expected behavior:
/// - each of the seven is refused at the id, in a sentence that says the id and the rule;
/// - the last is read.
#[test]
fn a_board_whose_id_is_no_slug_is_refused_where_it_stands() {
    let entry = |id: &str| format!("[[board]]\nid = {}\n", json!(id));
    let longest = "a".repeat(63);
    let longer = "a".repeat(64);

    for id in ["Main", "web shop", "web_shop", "1st", "web-", &longer, ""] {
        let text = entry(id);
        let (message, at) = refused(&text);
        assert_eq!(at, json!(id).to_string());
        assert_eq!(
            message,
            format!(
                "`{id}` is no object's id: an id is a lower-case letter, then lower-case letters, digits and hyphens, the last a letter or a digit, 63 characters at most."
            )
        );
    }
    let read: Boards = toml::from_str(&entry(&longest)).unwrap();
    assert_eq!(read.board[0].id.as_str(), longest);
}

/// A board is open to its organisation unless its entry of the board file says otherwise.
///
/// Scenario: the sample's board file, which says nothing of it, is read; then the same file with `open = true` in its board's entry, and with `open = false`.
///
/// Expected behavior:
/// - the board is open, open and closed, in turn, and shown each time.
#[test]
fn a_board_is_open_unless_its_file_says_otherwise() {
    let says = ["", "open = true\n", "open = false\n"];

    let read = says.map(|line| {
        let file = BOARDS.replace("reopen_within_days", &format!("{line}reopen_within_days"));
        let boards = toml::from_str::<Boards>(&file).unwrap();
        let board = boards.in_force(default_board()).remove(0);
        (board.open, board.hidden)
    });

    assert_eq!(read, [(true, false), (true, false), (false, false)]);
}
