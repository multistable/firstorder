// SPDX-License-Identifier: Apache-2.0
//! The clause of the policies, and of the boards that they name.

use crate::suite::Stores;
use crate::suite::given::{
    board, card, case, created, kept_policy, next_number, policy, sure, written,
};
use crate::{Failure, KeptPolicy, Store};

/// Policies are numbered from 1 with no gap, and `policy` gives the last; a board is kept from the first policy that names it, its next number 1, and never kept anew; of two units that keep a policy at once, the later meets `Raced`.
///
/// Scenario: the store is read before any policy; a policy of the board `main` is kept, and a card created on it; a policy of `main` and `other` is kept; a unit locks both boards; a board that no policy named is locked. Then a unit keeps a third policy and, while it holds it, another keeps a fourth, and the first finishes.
///
/// Expected behavior:
/// - no policy is read before the first, and the first two are numbered 1 and 2, the last read whole;
/// - `main`'s next number is 2 after the second policy, and `other`'s is 1;
/// - the board that no policy named is `Corrupt`;
/// - the fourth policy is `Raced`, and the last policy read is the third, numbered 3.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn policies_are_numbered_from_one_and_a_board_is_kept_once<S: Stores>(stores: &S) {
    let store = stores.store();
    let (main, other) = (board("main"), board("other"));
    let unit = sure(store.begin().await, "begin");
    let (_, none) = sure(store.policy(unit).await, "policy");
    let first = kept_policy(&store, &policy(&["main"])).await;
    written(
        &store,
        Some(&main),
        &[card(1)],
        &[created(card(1), &main, 1)],
    )
    .await;
    let both = policy(&["main", "other"]);
    let second = kept_policy(&store, &both).await;
    let unit = sure(store.begin().await, "begin");
    let (unit, last) = sure(store.policy(unit).await, "policy");
    let (unit, main_next) = sure(store.lock_board(unit, &main).await, "lock_board");
    let (_, other_next) = sure(store.lock_board(unit, &other).await, "lock_board");
    let unit = sure(store.begin().await, "begin");
    let unnamed = store.lock_board(unit, &board("unnamed")).await.err();

    let third = policy(&["third"]);
    let unit = sure(store.begin().await, "begin");
    let (holding, _) = sure(store.keep_policy(unit, &third).await, "keep_policy");
    let unit = sure(store.begin().await, "begin");
    let (raced, finished) = stores
        .both(store.keep_policy(unit, &policy(&["fourth"])), async {
            stores.waiting().await;
            store.finish(holding).await
        })
        .await;
    sure(finished, "finish");
    let unit = sure(store.begin().await, "begin");
    let (_, after) = sure(store.policy(unit).await, "policy");

    assert_eq!(none, None);
    assert_eq!((first, second), (1, 2));
    assert_eq!(
        last.map(|kept| (kept.number.get().get(), kept.files)),
        Some((2, both))
    );
    assert_eq!((main_next.get(), other_next.get()), (2, 1));
    assert_eq!(case(unnamed.as_ref()), Some("Corrupt"), "{unnamed:?}");
    assert_eq!(raced.err(), Some(Failure::Raced));
    assert_eq!(
        after.map(|KeptPolicy { number, files }| (number.get().get(), files)),
        Some((3, third))
    );
    assert_eq!(next_number(&store, &board("third")).await, 1);
}
