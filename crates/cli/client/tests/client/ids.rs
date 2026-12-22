// SPDX-License-Identifier: Apache-2.0
//! The ids that a run makes from its key.

use firstorder_client::{card, link};
use wire::board::CommandKey;

/// The ids that a run makes are UUIDs of version 8 made from its key, as RFC 9562 makes one by name over SHA-256: the same key makes the same ids, another key others, and a card's id differs from a link's.
///
/// Scenario: the card's and the link's ids are made from the keys `k1` and `k2`, and from `k1` again.
///
/// Expected behavior:
/// - each is the id that Python's `hashlib` and `uuid` made from the namespace of URLs and the name `card k1`, `card k2`, `link k1` or `link k2`, with the version 8 and the variant set;
/// - `k1` makes the same two ids again.
#[test]
fn the_same_key_makes_the_same_ids_and_another_key_others() {
    let one: CommandKey = "k1".parse().unwrap();
    let two: CommandKey = "k2".parse().unwrap();

    let made = [
        card(&one).to_string(),
        card(&two).to_string(),
        link(&one).to_string(),
        link(&two).to_string(),
    ];

    assert_eq!(
        made,
        [
            "8606a6b6-44e6-8a90-b72b-d0ff8958d04a",
            "3b27a918-50c0-8336-a200-36486a6fc0c1",
            "b1c23745-e8a7-898e-9b3f-adf88f6f88d7",
            "ad1998c5-e0b2-8daf-9199-ab53246b60bf",
        ]
    );
    assert_eq!((card(&one), link(&one)), (card(&one), link(&one)));
}
