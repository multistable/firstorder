// SPDX-License-Identifier: Apache-2.0
//! The clauses of a unit's time: read once, after its cards' locks, carried by every line that it writes, and the fixed one where a test fixes the store's clock.

use crate::Store;
use crate::suite::Stores;
use crate::suite::given::{
    board, card, created, fed, followed, instant, kept_policy, note, policy, sure, written,
};

/// A unit's time is read once, after all of its cards' locks and not when it began or asked for its first, and every line that it writes carries it.
///
/// Scenario: two cards are created. A second unit begins and locks the first card. A first unit then locks the second card, reads its time, notes the card twice and reads its time again. The second unit locks the second card, which the first holds, and the first finishes once the second waits; the second then reads its time twice.
///
/// Expected behavior:
/// - the first unit's two reads give one time, and each of its lines carries it;
/// - the second unit's two reads give one time, later than the first unit's, though the second began first and took its first lock before the first unit read its time.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_units_time_is_read_once_after_its_locks_and_every_line_carries_it<S: Stores>(
    stores: &S,
) {
    let store = stores.store();
    let main = board("main");
    kept_policy(&store, &policy(&["main"])).await;
    let made = [created(card(1), &main, 1), created(card(2), &main, 2)];
    written(&store, Some(&main), &[card(1), card(2)], &made).await;
    let later = sure(store.begin().await, "begin");
    let (later, _) = sure(store.lock(later, card(1)).await, "lock");
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock(unit, card(2)).await, "lock");
    let (unit, first) = sure(store.now(unit).await, "now");
    let lines = [note(card(2), "one"), note(card(2), "two")];
    let (unit, entries) = sure(store.append(unit, &lines).await, "append");
    let (holding, again) = sure(store.now(unit).await, "now");

    let (locked, finished) = stores
        .both(store.lock(later, card(2)), async {
            stores.waiting().await;
            store.finish(holding).await
        })
        .await;
    sure(finished, "finish");
    let (later, _) = sure(locked, "lock");
    let (later, second) = sure(store.now(later).await, "now");
    let (_, second_again) = sure(store.now(later).await, "now");

    assert_eq!(again, first);
    assert_eq!(
        entries.iter().map(|entry| entry.at).collect::<Vec<_>>(),
        [first, first]
    );
    assert_eq!(second_again, second);
    assert!(second > first, "{second:?} is not later than {first:?}");
}

/// A store whose clock is fixed gives each of its units that time, and every line that they write carries it, as `append` returns it and as the log holds it.
///
/// Scenario: a store's clock is fixed at 20 December 2026, 10:00:00.000001 UTC. One of its units creates a card and notes it; a second notes it again, each reading its time; the log is followed from its start.
///
/// Expected behavior:
/// - each unit's time is the fixed one;
/// - each of the three lines, as `append` returned it, carries that time;
/// - the follower reads those three lines, whole.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_store_whose_clock_is_fixed_gives_each_unit_that_time<S: Stores>(stores: &S) {
    let at = instant(1_797_760_800, 1);
    let store = stores.fixed(at);
    let main = board("main");
    kept_policy(&store, &policy(&["main"])).await;

    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock_board(unit, &main).await, "lock_board");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let (unit, first) = sure(store.now(unit).await, "now");
    let made = [created(card(1), &main, 1), note(card(1), "one")];
    let (unit, mut entries) = sure(store.append(unit, &made).await, "append");
    sure(store.finish(unit).await, "finish");
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let (unit, second) = sure(store.now(unit).await, "now");
    let (unit, noted) = sure(store.append(unit, &[note(card(1), "two")]).await, "append");
    sure(store.finish(unit).await, "finish");
    entries.extend(noted);

    assert_eq!([first, second], [at, at]);
    assert_eq!(
        entries.iter().map(|entry| entry.at).collect::<Vec<_>>(),
        [at, at, at]
    );
    assert_eq!(followed(&store).await, fed(&entries));
}
