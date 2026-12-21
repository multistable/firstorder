// SPDX-License-Identifier: Apache-2.0
//! The clauses of the lookups outside any unit: a card by its board and its number.

use std::num::NonZeroU32;

use crate::suite::Stores;
use crate::suite::given::{board, card, created, kept_policy, policy, read, sure, written};
use crate::{Read, Store};

/// A card is read by its board and its number, as `read_card` reads it, and none is read where the store holds no card of that number on that board.
///
/// Scenario: a policy keeps the boards `main` and `other`; the cards 1 and 2 are created on `main`, numbered 1 and 2, and the card 3 on `other`, numbered 1. The cards numbered 1 and 2 on `main` and 1 on `other` are read, then the card numbered 3 on `main`, and the card numbered 1 on `none`, a board that the store does not keep.
///
/// Expected behavior:
/// - each of the three cards reads by its board and its number as `read_card` reads it;
/// - the number that `main` has given no card, and the board that the store does not keep, each read none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_card_is_read_by_its_board_and_its_number<S: Stores>(stores: &S) {
    let store = stores.store();
    let (main, other) = (board("main"), board("other"));
    kept_policy(&store, &policy(&["main", "other"])).await;
    let on_main = [card(1), card(2)];
    let made = [created(card(1), &main, 1), created(card(2), &main, 2)];
    written(&store, Some(&main), &on_main, &made).await;
    written(
        &store,
        Some(&other),
        &[card(3)],
        &[created(card(3), &other, 1)],
    )
    .await;

    let mut reads = Vec::new();
    for (each, on, number) in [
        (card(1), &main, 1),
        (card(2), &main, 2),
        (card(3), &other, 1),
    ] {
        reads.push((
            each,
            numbered(&store, on, number).await,
            read(&store, each).await,
        ));
    }
    let unnumbered = numbered(&store, &main, 3).await;
    let unkept = numbered(&store, &board("none"), 1).await;

    for (each, by_number, by_id) in reads {
        assert!(by_id.is_some(), "{each}: no card");
        assert_eq!(by_number, by_id, "{each}");
    }
    assert_eq!(unnumbered, None);
    assert_eq!(unkept, None);
}

/// Returns the card numbered `number` on `board`, as `read_numbered` reads it.
async fn numbered<S: Store>(store: &S, board: &wire::board::BoardId, number: u32) -> Option<Read> {
    let number = sure(NonZeroU32::new(number).ok_or(number), "a card's number");
    sure(store.read_numbered(board, number).await, "read_numbered")
}
