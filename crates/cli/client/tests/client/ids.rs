// SPDX-License-Identifier: Apache-2.0
//! The ids that a run makes from its key.

use firstorder_client::{ask, card, comment, consult, link, pieces};
use wire::board::CommandKey;

/// The ids that a run makes are UUIDs of version 8 made from its key, as RFC 9562 makes one by name over SHA-256: the same key makes the same ids, another key others, and the ids of a card, a comment, a link, an ask and a consult differ.
///
/// Scenario: the card's, the comment's, the link's, the ask's and the consult's ids are made from the keys `k1` and `k2`, and from `k1` again.
///
/// Expected behavior:
/// - each is the id that Python's `hashlib` and `uuid` made from the namespace of URLs and the name `card k1`, `card k2`, `comment k1`, `comment k2`, `link k1`, `link k2`, `ask k1`, `ask k2`, `consult k1` or `consult k2`, with the version 8 and the variant set;
/// - `k1` makes the same five ids again.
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
        consult(&one).to_string(),
        consult(&two).to_string(),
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
            "154f0717-a138-8b38-9ce0-a9f3a8011785",
            "63d7afc1-4254-80d8-9347-40c9f0641719",
        ]
    );
    let again = [
        card(&one).to_string(),
        comment(&one).to_string(),
        link(&one).to_string(),
        ask(&one).to_string(),
        consult(&one).to_string(),
    ];
    assert_eq!(
        again,
        [made[0].as_str(), &made[2], &made[4], &made[6], &made[8]]
    );
}

/// The ids of a split's pieces are made from its key and each piece's place, so that they differ from one another and from a new card's under the same key, the same key makes the same ids, and one piece more changes none before it.
///
/// Scenario: the ids of the pieces of a split are made from the key `k1`, of two pieces and then of one, and from the key `k2`, of two.
///
/// Expected behavior:
/// - each is the id that Python's `hashlib` and `uuid` made from the namespace of URLs and the name `piece 1 k1`, `piece 2 k1`, `piece 1 k2` or `piece 2 k2`, with the version 8 and the variant set;
/// - the one of a split of one piece is the first of the two;
/// - none is the id that `k1` makes a new card.
#[test]
fn each_piece_of_a_split_has_an_id_of_its_own() {
    let one: CommandKey = "k1".parse().unwrap();
    let two: CommandKey = "k2".parse().unwrap();
    let made =
        |key, count| -> Vec<String> { pieces(key).take(count).map(|id| id.to_string()).collect() };

    assert_eq!(
        made(&one, 2),
        [
            "d079df91-9d69-8f7a-b2c8-a3ebac456cb3",
            "064559a4-2453-8d41-89f8-9b1eb2ec5783",
        ]
    );
    assert_eq!(
        made(&two, 2),
        [
            "87f3a11f-afc4-8fb0-b277-188c858cd2f0",
            "a82a90b1-e7d6-8b30-97fa-869abd841eb6",
        ]
    );
    assert_eq!(made(&one, 1), made(&one, 2)[..1]);
    assert!(!made(&one, 2).contains(&card(&one).to_string()));
}
