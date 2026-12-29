// SPDX-License-Identifier: Apache-2.0
//! The ids that a run makes from its key.

use firstorder_client::{ask, card, comment, link};
use wire::board::CommandKey;

/// The ids that a run makes are UUIDs of version 8 made from its key, as RFC 9562 makes one by name over SHA-256: the same key makes the same ids, another key others, and the ids of a card, a comment, a link and an ask differ.
///
/// Scenario: the card's, the comment's, the link's and the ask's ids are made from the keys `k1` and `k2`, and from `k1` again.
///
/// Expected behavior:
/// - each is the id that Python's `hashlib` and `uuid` made from the namespace of URLs and the name `card k1`, `card k2`, `comment k1`, `comment k2`, `link k1`, `link k2`, `ask k1` or `ask k2`, with the version 8 and the variant set;
/// - `k1` makes the same four ids again.
#[test]
fn the_same_key_makes_the_same_ids_and_another_key_others() {
    let one: CommandKey = "k1".parse().unwrap();
    let two: CommandKey = "k2".parse().unwrap();

    let made = [
        card(&one).to_string(),
        card(&two).to_string(),
        comment(&one).to_string(),
        comment(&two).to_string(),
        link(&one).to_string(),
        link(&two).to_string(),
        ask(&one).to_string(),
        ask(&two).to_string(),
    ];

    assert_eq!(
        made,
        [
            "8606a6b6-44e6-8a90-b72b-d0ff8958d04a",
            "3b27a918-50c0-8336-a200-36486a6fc0c1",
            "77d8b4f0-7644-8177-822d-39129ae8a917",
            "13fb9a2f-747d-80e7-8bfb-d17981cedf11",
            "b1c23745-e8a7-898e-9b3f-adf88f6f88d7",
            "ad1998c5-e0b2-8daf-9199-ab53246b60bf",
            "33745540-70a2-8753-85d5-c3e5e4cdb810",
            "e21a001d-cf6a-8944-9dae-377b18fef1e3",
        ]
    );
    let again = [
        card(&one).to_string(),
        comment(&one).to_string(),
        link(&one).to_string(),
        ask(&one).to_string(),
    ];
    assert_eq!(again, [made[0].as_str(), &made[2], &made[4], &made[6]]);
}
