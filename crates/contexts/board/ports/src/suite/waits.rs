// SPDX-License-Identifier: Apache-2.0
//! The clauses of two units on one card or one board: the second waits for the first's lock, and a wait is given up in time.

use crate::suite::Stores;
use crate::suite::given::{
    board, card, created, kept_policy, note, policy, revision, sure, written,
};
use crate::{Failure, Store};

/// A second unit that locks a card that a first unit holds waits until the first ends, then reads the lines that the first kept.
///
/// Scenario: a card is created; a first unit locks it and notes it; a second unit, of another handle, locks it while the first holds it, and the first finishes once the second waits.
///
/// Expected behavior:
/// - the second unit's lock waits, which the store's tests see;
/// - it reads the card at revision 2, with the first unit's line.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_second_unit_on_a_card_waits_for_its_lock_and_reads_the_first_units_lines<
    S: Stores,
>(
    stores: &S,
) {
    let (first, second) = (stores.store(), stores.store());
    let main = board("main");
    kept_policy(&first, &policy(&["main"])).await;
    written(
        &first,
        Some(&main),
        &[card(1)],
        &[created(card(1), &main, 1)],
    )
    .await;
    let unit = sure(first.begin().await, "begin");
    let (unit, _) = sure(first.lock(unit, card(1)).await, "lock");
    let (unit, _) = sure(first.now(unit).await, "now");
    let (holding, _) = sure(
        first.append(unit, &[note(card(1), "noted")]).await,
        "append",
    );
    let waiting = sure(second.begin().await, "begin");

    let (read, finished) = stores
        .both(second.lock(waiting, card(1)), async {
            stores.waiting().await;
            first.finish(holding).await
        })
        .await;

    sure(finished, "finish");
    assert_eq!(revision(sure(read, "lock").1.as_ref()), Some(2));
}

/// A second unit that locks a board that a first unit holds waits until the first ends, then reads the next number after the first's card.
///
/// Scenario: a policy names the board `main`; a first unit locks `main` and creates a card on it; a second unit, of another handle, locks `main` while the first holds it, and the first finishes once the second waits.
///
/// Expected behavior:
/// - the second unit's lock waits, which the store's tests see;
/// - it reads `main`'s next number as 2.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_second_unit_on_a_board_waits_for_its_lock_and_reads_its_next_number_anew<
    S: Stores,
>(
    stores: &S,
) {
    let (first, second) = (stores.store(), stores.store());
    let main = board("main");
    kept_policy(&first, &policy(&["main"])).await;
    let unit = sure(first.begin().await, "begin");
    let (unit, _) = sure(first.lock_board(unit, &main).await, "lock_board");
    let (unit, _) = sure(first.lock(unit, card(1)).await, "lock");
    let (unit, _) = sure(first.now(unit).await, "now");
    let (holding, _) = sure(
        first.append(unit, &[created(card(1), &main, 1)]).await,
        "append",
    );
    let waiting = sure(second.begin().await, "begin");

    let (read, finished) = stores
        .both(second.lock_board(waiting, &main), async {
            stores.waiting().await;
            first.finish(holding).await
        })
        .await;

    sure(finished, "finish");
    assert_eq!(sure(read, "lock_board").1.get(), 2);
}

/// A unit that waits for a lock past the time that the store gives a wait meets `Busy`.
///
/// Scenario: a card is created; a first unit locks it; a second unit locks it while the first holds it, and the first never ends.
///
/// Expected behavior:
/// - the second unit's lock is `Busy`.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_wait_for_a_lock_past_its_time_is_busy<S: Stores>(stores: &S) {
    let store = stores.store();
    let main = board("main");
    kept_policy(&store, &policy(&["main"])).await;
    written(
        &store,
        Some(&main),
        &[card(1)],
        &[created(card(1), &main, 1)],
    )
    .await;
    let unit = sure(store.begin().await, "begin");
    let (holding, _) = sure(store.lock(unit, card(1)).await, "lock");
    let waiting = sure(store.begin().await, "begin");

    let busy = store.lock(waiting, card(1)).await.err();

    drop(holding);
    assert_eq!(busy, Some(Failure::Busy));
}
