// SPDX-License-Identifier: Apache-2.0
//! `card handover`: what it sends and prints.

use serde_json::{Value, json};

use super::assert_sends;

/// The id that the key `k1` makes a comment, as Python's `hashlib` and `uuid` made it of the name `comment k1`.
const OF_K1: &str = "77d8b4f0-7644-8177-822d-39129ae8a917";

/// The id that the key `k2` makes a comment, as they made it of the name `comment k2`.
const OF_K2: &str = "13fb9a2f-747d-80e7-8bfb-d17981cedf11";

/// `card handover` sends its answer, by one call, under the comment's id that its key makes, and says back all of its line but the words.
///
/// Scenario: a hand-over on the card `ABC-1` with its words alone, and one under the key `k2` at the revision 3, run against a server that answers each with what a command committed. Each one's words hold `Secret`. A line that gives no key makes `k1`.
///
/// Expected behavior:
/// - each makes one call: its card, the board's command `handover` with the comment's id and the words and nothing else, its key, and the revision expected, or none;
/// - each prints its card, the id that it made and its key, and the revision where the line expects one, exits 0, and offers `card show` of its card first;
/// - no answer holds `Secret`.
#[test]
fn a_hand_over_sends_its_answer_under_the_comments_id_that_its_key_makes() {
    assert_sends([
        (
            "card handover ABC-1 --text Secret1".to_owned(),
            json!({"command": "handover", "args": {"comment": OF_K1, "text": "Secret1"}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "comment": OF_K1, "key": "k1"}),
        ),
        (
            "card handover --expect 3 --key k2 --text Secret2 ABC-1".to_owned(),
            json!({"command": "handover", "args": {"comment": OF_K2, "text": "Secret2"}}),
            ("k2", json!(3)),
            json!({"card": "ABC-1", "comment": OF_K2, "expect": 3, "key": "k2"}),
        ),
    ]);
}
