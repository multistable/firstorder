// SPDX-License-Identifier: Apache-2.0
//! The cards that a door finds outside any unit.

use firstorder_board_application::{Read, card};
use wire::board::{CardId, CardKey};

use crate::given::{self, create, judging, kept};

/// A card is found by its key: its board by the key's prefix under the policy, then the board's card of the key's number; none where either is missing.
///
/// Scenario: on a store whose policy states the boards `main`, of the prefix `PA`, and `side`, of `PB`, the cards 1 and 2 are created on `main` and the card 3 on `side`; then the keys `PA-1`, `PA-2`, `PB-1`, `PA-3` and `PC-1` are looked up.
///
/// Expected behavior:
/// - `PA-1`, `PA-2` and `PB-1` find the cards 1, 2 and 3;
/// - `PA-3`, a number that `main` gave no card, and `PC-1`, a prefix of no board, find none.
#[tokio::test]
async fn a_card_is_found_by_its_key() {
    let empty = kept(&["main", "side"]).await;
    let store = empty.store();
    let both = judging(&["main", "side"]);
    for (n, board) in [(1, "main"), (2, "main"), (3, "side")] {
        let made = create(n, Some(board));
        firstorder_board_application::commit(
            &store,
            &both,
            given::card(n),
            &made,
            &given::caller(),
            &given::key(&format!("create-{n}")),
            None,
        )
        .await
        .unwrap();
    }

    let mut found = Vec::new();
    for text in ["PA-1", "PA-2", "PB-1", "PA-3", "PC-1"] {
        let key: CardKey = text.parse().unwrap();
        found.push(id(card(&store, &both, &key).await.unwrap()));
    }
    empty.remove().await.unwrap();

    let ids = [1, 2, 3].map(|n| Some(given::card(n)));
    assert_eq!(found, [ids[0], ids[1], ids[2], None, None]);
}

/// Returns the id of the card that `read` folded, none where it is no card.
fn id(read: Option<Read>) -> Option<CardId> {
    match read {
        Some(Read::Card(card)) => Some(card.id),
        Some(Read::Newer { kind: _, v: _ }) | None => None,
    }
}
