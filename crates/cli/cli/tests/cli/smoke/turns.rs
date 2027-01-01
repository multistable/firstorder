// SPDX-License-Identifier: Apache-2.0
//! `smoke` as a turn runs it.

use client::testing::Answering;
use firstorder_cli::testing::{Rests, next_lines};
use serde_json::{Value, json};

use super::server::CARD;
use super::{LINE, paced};

/// A turn that runs `smoke` is refused before any call, since it could not close the card that the walk would create.
///
/// Scenario: the line that each test walks a card by is run by a turn, against a server that answers nothing.
///
/// Expected behavior:
/// - it is refused `person_only`, exit 4, by the one line that it prints, which says that a turn closes no card that it creates, and whose fix names no token;
/// - no call is made, no card is among its arguments, and it offers `describe` alone.
#[test]
fn a_turn_that_runs_smoke_is_refused_before_any_call() {
    let attempt = json!({"card": *CARD, "turn": 1, "attempt": 1});
    let attempt = serde_json::from_value(attempt).unwrap();
    let server = Answering::new(Vec::new()).called_by(attempt);

    let (exit, said, answer) = paced(LINE, &server, &Rests::default());

    let error = &answer["error"];
    assert_eq!(server.calls(), Vec::<Value>::new(), "{answer}");
    assert_eq!((exit, &error["code"]), (4, &json!("person_only")));
    assert_eq!(said, Vec::<Value>::new());
    let message = error["message"].as_str().unwrap();
    let why = "a turn closes no card that it creates";
    assert!(message.contains(why), "{message}");
    let fix = answer["fix"].as_str().unwrap();
    assert!(!fix.to_lowercase().contains("token"), "{fix}");
    let args = json!({"board": "smoke", "pool": "scripted"});
    assert_eq!(answer["args"], args);
    assert_eq!(next_lines(&answer), ["firstorder describe"]);
}
