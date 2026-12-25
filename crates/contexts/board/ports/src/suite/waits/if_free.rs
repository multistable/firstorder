// SPDX-License-Identifier: Apache-2.0
//! The clauses of the lock that waits for no other unit: it locks a free card, skips one that another unit holds and goes on, and finds no card that the store does not hold, each at once and with no failure.

use crate::suite::Stores;
use crate::suite::given::{
    board, card, case, created, kept_policy, locked, note, policy, revision, sure, written,
};
use crate::{Failure, Locking, Store};

/// A card that no other unit holds is locked at once, read as a lock that waits reads it, and held by its unit until it ends.
///
/// Scenario: a policy names the board `main`, on which the card 1 is created. A unit locks the card 1 if it is free; while it holds it, a second unit locks the card 1 if it is free; then the first reads its lines, reads the time, appends a note on it and finishes. Last, a unit locks the card 2, then the card 1 if it is free.
///
/// Expected behavior:
/// - the lock answers that the unit locked the card, at revision 1;
/// - the second unit's lock of the card 1, while the first holds it, answers that another unit holds it;
/// - the unit reads the card's one line, and is kept, so that the card reads at revision 2;
/// - the card 1's lock after the card 2's is `Misused`.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_free_card_is_locked_at_once_and_held_until_its_unit_ends<S: Stores>(stores: &S) {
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
    let (found, read, unit) = answered(store.lock_if_free(unit, card(1)).await);
    let unit = sure(unit.ok_or(found), "lock_if_free");
    let second = sure(store.begin().await, "begin");
    let (beside, _, _) = answered(store.lock_if_free(second, card(1)).await);
    let (unit, lines) = sure(store.lines(unit, card(1)).await, "lines");
    let (unit, _) = sure(store.now(unit).await, "now");
    let (unit, _) = sure(
        store.append(unit, &[note(card(1), "noted")]).await,
        "append",
    );
    sure(store.finish(unit).await, "finish");
    let after = revision(locked(&store, card(1)).await.as_ref());
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock(unit, card(2)).await, "lock");
    let (late, _, _) = answered(store.lock_if_free(unit, card(1)).await);

    assert_eq!((found, read), ("Locked", Some(1)));
    assert_eq!(beside, "Elsewhere");
    assert_eq!(lines.len(), 1);
    assert_eq!(after, Some(2));
    assert_eq!(late, "Misused");
}

/// A card whose lock another unit holds is skipped at once, with no failure, and the unit that skipped it goes on: to a card of a greater id, never back to the card that it skipped.
///
/// Scenario: a policy names the board `main`, on which the cards 1 and 2 are created. A first unit locks the card 1 and holds it. While it holds it: a second unit locks the card 1 if it is free, then the card 2 if it is free, reads the time, appends a note on the card 2 and finishes; a third unit locks the card 1 if it is free, then reads its lines; a fourth locks the card 1 if it is free, twice. Then the first unit ends, and a last unit locks the card 1 if it is free.
///
/// Expected behavior:
/// - each unit's lock of the card 1, while the first holds it, answers that another unit holds it, where a lock that waited would end `Busy`;
/// - the second unit then locks the card 2, and is kept, so that the card 2 reads at revision 2;
/// - the third unit's read of the card 1's lines is `Misused`, since it holds no lock of it;
/// - the fourth unit's second lock of the card 1 is `Misused`;
/// - once the first unit ends, the last unit locks the card 1, at revision 1.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_card_that_another_unit_holds_is_skipped_at_once_and_its_unit_goes_on<S: Stores>(
    stores: &S,
) {
    let store = stores.store();
    let main = board("main");
    kept_policy(&store, &policy(&["main"])).await;
    let made = [created(card(1), &main, 1), created(card(2), &main, 2)];
    written(&store, Some(&main), &[card(1), card(2)], &made).await;
    let unit = sure(store.begin().await, "begin");
    let (holding, _) = sure(store.lock(unit, card(1)).await, "lock");

    let unit = sure(store.begin().await, "begin");
    let (skipped, _, unit) = answered(store.lock_if_free(unit, card(1)).await);
    let unit = sure(unit.ok_or(skipped), "lock_if_free");
    let (went_on, _, unit) = answered(store.lock_if_free(unit, card(2)).await);
    let unit = sure(unit.ok_or(went_on), "lock_if_free");
    let (unit, _) = sure(store.now(unit).await, "now");
    let (unit, _) = sure(
        store.append(unit, &[note(card(2), "noted")]).await,
        "append",
    );
    sure(store.finish(unit).await, "finish");
    let second = revision(locked(&store, card(2)).await.as_ref());

    let unit = sure(store.begin().await, "begin");
    let (third, _, unit) = answered(store.lock_if_free(unit, card(1)).await);
    let unit = sure(unit.ok_or(third), "lock_if_free");
    let unlocked = case(store.lines(unit, card(1)).await.err().as_ref());

    let unit = sure(store.begin().await, "begin");
    let (fourth, _, unit) = answered(store.lock_if_free(unit, card(1)).await);
    let unit = sure(unit.ok_or(fourth), "lock_if_free");
    let (again, _, _) = answered(store.lock_if_free(unit, card(1)).await);

    sure(store.finish(holding).await, "finish");
    let unit = sure(store.begin().await, "begin");
    let (last, read, _) = answered(store.lock_if_free(unit, card(1)).await);

    assert_eq!(
        (skipped, third, fourth),
        ("Elsewhere", "Elsewhere", "Elsewhere")
    );
    assert_eq!((went_on, second), ("Locked", Some(2)));
    assert_eq!(unlocked, Some("Misused"));
    assert_eq!(again, "Misused");
    assert_eq!((last, read), ("Locked", Some(1)));
}

/// A card that the store does not hold is no card, at once, and the unit may then create it under its board's lock, as after a lock that waits.
///
/// Scenario: a policy names the board `main`. A unit locks `main`, then the card 1, which no unit created, if it is free; reads the time, creates the card 1 on `main` and finishes. Then a unit locks the card 1 if it is free.
///
/// Expected behavior:
/// - the first lock answers that the store holds no such card;
/// - the unit is kept, and the last lock answers that it locked the card, at revision 1.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_card_that_the_store_does_not_hold_is_no_card_and_its_unit_may_create_it<
    S: Stores,
>(
    stores: &S,
) {
    let store = stores.store();
    let main = board("main");
    kept_policy(&store, &policy(&["main"])).await;

    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock_board(unit, &main).await, "lock_board");
    let (none, _, unit) = answered(store.lock_if_free(unit, card(1)).await);
    let unit = sure(unit.ok_or(none), "lock_if_free");
    let (unit, _) = sure(store.now(unit).await, "now");
    let (unit, _) = sure(
        store.append(unit, &[created(card(1), &main, 1)]).await,
        "append",
    );
    sure(store.finish(unit).await, "finish");
    let unit = sure(store.begin().await, "begin");
    let (made, read, _) = answered(store.lock_if_free(unit, card(1)).await);

    assert_eq!(none, "NoCard");
    assert_eq!((made, read), ("Locked", Some(1)));
}

/// Returns which of its three answers `asked` is, by its name, or the case of the failure that it met; the revision of the card that it locked, where it locked one; and the unit that it gave back, where it gave one back.
pub(in crate::suite) fn answered<U>(
    asked: Result<Locking<U>, Failure>,
) -> (&'static str, Option<u32>, Option<U>) {
    match asked {
        Ok(Locking::Locked(unit, read)) => ("Locked", revision(Some(&read)), Some(unit)),
        Ok(Locking::Elsewhere(unit)) => ("Elsewhere", None, Some(unit)),
        Ok(Locking::NoCard(unit)) => ("NoCard", None, Some(unit)),
        Err(failure) => (case(Some(&failure)).unwrap_or("none"), None, None),
    }
}
