// SPDX-License-Identifier: Apache-2.0
//! `card consult`: what it sends and prints.

use serde_json::{Value, json};

use super::assert_sends;

/// The id that the key `k1` makes a consult, as Python's `hashlib` and `uuid` made it of the name `consult k1`.
const OF_K1: &str = "154f0717-a138-8b38-9ce0-a9f3a8011785";

/// The id that the key `k2` makes a consult, as they made it of the name `consult k2`.
const OF_K2: &str = "63d7afc1-4254-80d8-9347-40c9f0641719";

/// `card consult` sends its question, by one call, under the id that its key makes, and says back all of its line but the question.
///
/// Scenario: a consult of the card `ABC-1` with its question alone, and one under the key `k2` at the revision 3, run against a server that answers each with what a command committed. Each question holds `Secret`. A line that gives no key makes `k1`.
///
/// Expected behavior:
/// - each makes one call: its card, the board's command `consult` with the consult's id and the question and nothing else, its key, and the revision expected, or none;
/// - each prints its card, the id that it made and its key, and the revision where the line expects one, exits 0, and offers `card show` of its card first;
/// - no answer holds `Secret`.
#[test]
fn a_consult_sends_its_question_under_the_id_that_its_key_makes() {
    assert_sends([
        (
            "card consult ABC-1 --question Secret1".to_owned(),
            json!({"command": "consult", "args": {"consult": OF_K1, "question": "Secret1"}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "consult": OF_K1, "key": "k1"}),
        ),
        (
            "card consult --expect 3 --key k2 --question Secret2 ABC-1".to_owned(),
            json!({"command": "consult", "args": {"consult": OF_K2, "question": "Secret2"}}),
            ("k2", json!(3)),
            json!({"card": "ABC-1", "consult": OF_K2, "expect": 3, "key": "k2"}),
        ),
    ]);
}
