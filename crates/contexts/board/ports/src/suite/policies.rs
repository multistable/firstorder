// SPDX-License-Identifier: Apache-2.0
//! The clauses of the policies, of the boards that they name, and of the lock under which a policy is kept; and, in `objects`, of what is kept of an object beside them.

mod objects;

use crate::suite::Stores;
use crate::suite::given::{
    board, card, case, created, kept_policy, next_number, policy, sure, written,
};
use crate::{Failure, KeptPolicy, Store};

pub use objects::{
    a_policy_and_an_object_are_read_at_one_moment,
    an_object_is_read_as_the_last_unit_kept_it_with_the_last_policy,
};

/// Policies are numbered from 1 with no gap, and `policy` gives the last; a board is kept from the first policy that names it, its next number 1, and never kept anew.
///
/// Scenario: the store is read before any policy; a policy of the board `main` is kept, and a card created on it; a policy of `main` and `other` is kept; a unit locks both boards; a board that no policy named is locked.
///
/// Expected behavior:
/// - no policy is read before the first, and the two are numbered 1 and 2, the last read whole;
/// - `main`'s next number is 2 after the second policy, and `other`'s is 1;
/// - the board that no policy named is `Corrupt`.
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

    assert_eq!(none, None);
    assert_eq!((first, second), (1, 2));
    assert_eq!(
        last.map(|kept| (kept.number.get().get(), kept.files)),
        Some((2, both))
    );
    assert_eq!((main_next.get(), other_next.get()), (2, 1));
    assert_eq!(case(unnamed.as_ref()), Some("Corrupt"), "{unnamed:?}");
}

/// A second unit that locks the policy while a first holds its lock waits until the first ends, then reads the policy that the first kept, and keeps its own after it.
///
/// Scenario: a policy is kept. A unit locks the policy, keeps a second, of the board `second`, and holds the lock; meanwhile another locks the policy, and once it waits the first finishes; the other then reads the last policy, keeps a third, of the board `third`, and finishes.
///
/// Expected behavior:
/// - the other unit reads the second policy, whole;
/// - its own is numbered 3, and is the last policy read after it;
/// - the board `third` is kept, its next number 1.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_second_unit_that_locks_the_policy_waits_and_keeps_its_own_after_the_firsts<
    S: Stores,
>(
    stores: &S,
) {
    let store = stores.store();
    kept_policy(&store, &policy(&["first"])).await;
    let (second, third) = (policy(&["second"]), policy(&["third"]));
    let unit = sure(store.begin().await, "begin");
    let unit = sure(store.lock_policy(unit).await, "lock_policy");
    let (holding, _) = sure(store.keep_policy(unit, &second).await, "keep_policy");

    let after = async {
        let unit = store.lock_policy(store.begin().await?).await?;
        let (unit, last) = store.policy(unit).await?;
        let (unit, number) = store.keep_policy(unit, &third).await?;
        store.finish(unit).await?;
        Ok::<_, Failure>((last, number.get().get()))
    };
    let (after, finished) = stores
        .both(after, async {
            stores.waiting().await;
            store.finish(holding).await
        })
        .await;
    sure(finished, "finish");
    let (read, kept) = sure(after, "the second unit");
    let unit = sure(store.begin().await, "begin");
    let (_, last) = sure(store.policy(unit).await, "policy");

    let numbered = |kept: KeptPolicy| (kept.number.get().get(), kept.files);
    assert_eq!(read.map(numbered), Some((2, second)));
    assert_eq!(kept, 3);
    assert_eq!(last.map(numbered), Some((3, third)));
    assert_eq!(next_number(&store, &board("third")).await, 1);
}
