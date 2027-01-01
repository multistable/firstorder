// SPDX-License-Identifier: Apache-2.0
//! The card commands as a turn runs them: by the token of its attempt, in the file that `FIRSTORDER_TOKEN_FILE` names, with no flag and no word that a person's line does not have. Against a listener of the test's own, which says where each is sent; against a served program, by the token that a claim handed, in `up/turns.rs`.

use std::fs;

use super::http::{Canned, answer};
use super::{TOKEN, home, run_with};
use crate::calls::CARD;
use crate::calls::attempts::{FAR, signed};

/// A command that a turn runs is sent to the turn's own endpoint by its attempt's token alone, whatever other token the environment holds: a command to the card that the line names, and a create at the turn's card.
///
/// Scenario: `card comment` and `card create` run with a listener's address in `FIRSTORDER_URL`, a laptop's token in `FIRSTORDER_TOKEN`, and in `FIRSTORDER_TOKEN_FILE` a file that holds the token of an attempt of the turn 1 of a card, with a line's end after it. The comment names another card.
///
/// Expected behavior:
/// - each is a `POST` to the endpoint of that turn, in the token's organisation, by the command's name: the comment's under the card that its line names, and the create's under the token's own;
/// - each carries the key of its line and the attempt's token, and not the laptop's.
#[test]
fn a_command_that_a_turn_runs_goes_to_its_turns_endpoint_by_its_attempts_token() {
    let home = home("turns");
    let own = signed("acme", CARD, FAR);
    let file = home.join("token");
    fs::write(&file, format!("{own}\n")).unwrap();
    let other = "00000000-0000-0000-0000-00000000000b";
    let comment = ["card", "comment", other, "--body", "Seen", "--key", "k1"];
    let created = ["card", "create", "Mend", "--key", "k1"];

    let asked = [&comment[..], &created[..]].map(|words| {
        let canned = Canned::answering(answer("404 Not Found", ""));
        let more = [("FIRSTORDER_TOKEN_FILE", file.to_str().unwrap())];
        run_with(words, &home, Some(&canned.address), Some(TOKEN), &more);
        canned.asked()
    });
    fs::remove_dir_all(&home).unwrap();

    let at = [(other, "comment"), (CARD, "create")];
    for (asked, (card, name)) in asked.iter().zip(at) {
        let line = format!("post /v1/orgs/acme/turns/{card}/1/commands/{name} http/1.1\r\n");
        assert!(asked.starts_with(&line), "{asked}");
        assert!(asked.contains("idempotency-key: k1\r\n"), "{asked}");
        let shown = format!("authorization: bearer {}\r\n", own.to_lowercase());
        assert!(asked.contains(&shown), "{asked}");
        assert!(!asked.contains("fo_laptop_"), "{asked}");
    }
}
