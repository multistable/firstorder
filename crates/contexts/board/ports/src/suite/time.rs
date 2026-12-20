// SPDX-License-Identifier: Apache-2.0
//! The clause of a unit's time: read once, after its locks, and carried by every line that it writes.

use crate::Store;
use crate::suite::Stores;
use crate::suite::given::{board, card, created, kept_policy, note, policy, sure, written};

/// A unit's time is read once, after all of its locks and not when it began or asked for its first, and every line that it writes carries it.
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
