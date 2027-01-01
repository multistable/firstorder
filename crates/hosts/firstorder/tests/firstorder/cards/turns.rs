// SPDX-License-Identifier: Apache-2.0
//! The card commands, and `doctor`, as a turn runs them: by the token of its attempt, in the file that `FIRSTORDER_TOKEN_FILE` names, with no flag and no word that a person's line does not have. Against a listener of the test's own, which says where each is sent; against a served program, by the token that a claim handed, in `up/turns.rs`.

use std::fs;

use super::http::{Canned, answer};
use super::{TOKEN, home, run_with};
use crate::calls::CARD;
use crate::calls::attempts::{FAR, signed};

/// Runs each of `lines` as the turn 1 of [`CARD`]: with a listener's address in `FIRSTORDER_URL`, a laptop's token in `FIRSTORDER_TOKEN`, and in `FIRSTORDER_TOKEN_FILE` a file that holds the token of an attempt of that turn, with a line's end after it. Returns what each asked of its listener, once it is seen to show the attempt's token and not the laptop's.
fn asked_by_a_turn<const N: usize>(name: &str, lines: [&[&str]; N]) -> [String; N] {
    let home = home(name);
    let own = signed("acme", CARD, FAR);
    let file = home.join("token");
    fs::write(&file, format!("{own}\n")).unwrap();

    let asked = lines.map(|words| {
        let canned = Canned::answering(answer("404 Not Found", ""));
        let more = [("FIRSTORDER_TOKEN_FILE", file.to_str().unwrap())];
        run_with(words, &home, Some(&canned.address), Some(TOKEN), &more);
        canned.asked()
    });
    fs::remove_dir_all(&home).unwrap();

    let shown = format!("authorization: bearer {}\r\n", own.to_lowercase());
    for asked in &asked {
        assert!(asked.contains(&shown), "{asked}");
        assert!(!asked.contains("fo_laptop_"), "{asked}");
    }
    asked
}

/// A command that a turn runs is sent to the turn's own endpoint by its attempt's token alone, whatever other token the environment holds: a command to the card that the line names, and a create at the turn's card.
///
/// Scenario: `card comment` and `card create` run with a listener's address in `FIRSTORDER_URL`, a laptop's token in `FIRSTORDER_TOKEN`, and in `FIRSTORDER_TOKEN_FILE` a file that holds the token of an attempt of the turn 1 of a card, with a line's end after it. The comment names another card.
///
/// Expected behavior:
/// - each is a `POST` to the endpoint of that turn, in the token's organisation, by the command's name: the comment's under the card that its line names, and the create's under the token's own;
/// - each carries the key of its line and the attempt's token, and not the laptop's.
#[test]
fn a_command_that_a_turn_runs_goes_to_its_turns_endpoint_by_its_attempts_token() {
    let other = "00000000-0000-0000-0000-00000000000b";
    let comment = ["card", "comment", other, "--body", "Seen", "--key", "k1"];
    let created = ["card", "create", "Mend", "--key", "k1"];

    let asked = asked_by_a_turn("turns", [&comment, &created]);

    let at = [(other, "comment"), (CARD, "create")];
    for (asked, (card, name)) in asked.iter().zip(at) {
        let line = format!("post /v1/orgs/acme/turns/{card}/1/commands/{name} http/1.1\r\n");
        assert!(asked.starts_with(&line), "{asked}");
        assert!(asked.contains("idempotency-key: k1\r\n"), "{asked}");
    }
}

/// `card show` that a turn runs is sent to the turn's own read of its card, by its attempt's token alone, whatever other token the environment holds.
///
/// Scenario: `card show` of the turn's card runs as the commands above do.
///
/// Expected behavior:
/// - it is a `GET` of the card of that turn, in the token's organisation, and not of a person's read of a card;
/// - it carries the attempt's token and not the laptop's, and no key.
#[test]
fn card_show_that_a_turn_runs_goes_to_the_turns_own_read_of_its_card() {
    let [asked] = asked_by_a_turn("turn-shows", [&["card", "show", CARD]]);

    let line = format!("get /v1/orgs/acme/turns/{CARD}/1/card http/1.1\r\n");
    assert!(asked.starts_with(&line), "{asked}");
    assert!(!asked.contains("idempotency-key"), "{asked}");
}

/// `doctor` that a turn runs asks of its credential by the turn's own read of its card, which that credential opens, and never who its caller is, which it does not.
///
/// Scenario: `doctor --check credential` runs as the commands above do.
///
/// Expected behavior:
/// - it is a `GET` of the card of that turn, in the token's organisation, and not of who the caller is;
/// - it carries the attempt's token and not the laptop's.
#[test]
fn doctor_that_a_turn_runs_asks_by_the_turns_own_read_of_its_card() {
    let [asked] = asked_by_a_turn("turn-asks", [&["doctor", "--check", "credential"]]);

    let line = format!("get /v1/orgs/acme/turns/{CARD}/1/card http/1.1\r\n");
    assert!(asked.starts_with(&line), "{asked}");
}
