// SPDX-License-Identifier: Apache-2.0
//! The clause of a unit's order: each call out of it is refused, and the order that the port states is not.

use crate::suite::Stores;
use crate::suite::given::{at, card, case, engine, fenced, seq, sure};
use crate::{Failure, Store};

/// A call out of the unit's order is `Misused`, and the order that the port states is not.
///
/// Scenario: fresh units at 1 s each make one call without the fence: the place read, a card made due through a line and one through none, a due time read and one kept, a card's wait for a pool kept and its wait for a resume, the cards that have an attempt made due and those that a pause kept back, and since when a card has failed read and kept. The cell's side claims a lease at 0 s; a unit at 0 s is fenced for it, and makes the card 1 due through the line 3. Fresh units at 1 s are then each fenced for the lease and make one call out of order: a second fence; the card 1 made due through the line 3, the engine's place, and through the line 2, before it. Last, a unit at 1 s is fenced and makes the card 1 due through the line 4.
///
/// Expected behavior:
/// - each call out of order is `Misused`;
/// - the fence and the card made due in one unit are given, and so are the last unit's calls.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_call_out_of_the_units_order_is_misused<S: Stores>(stores: &S) {
    let store = stores.store();
    unfenced(stores).await;

    let number = engine(stores, at(0, 0)).await;
    let unit = fenced(stores, at(0, 0), number).await;
    let unit = sure(
        store.mark_due(unit, &[card(1)], at(0, 0), seq(3)).await,
        "mark_due",
    );
    stores.finish(unit).await;

    let unit = fenced(stores, at(1, 0), number).await;
    let met = store.fence(unit, number).await.err();
    assert_misused(met.as_ref(), "a second fence");
    let unit = fenced(stores, at(1, 0), number).await;
    let met = store
        .mark_due(unit, &[card(1)], at(1, 0), seq(3))
        .await
        .err();
    assert_misused(met.as_ref(), "a place that stays where it is");
    let unit = fenced(stores, at(1, 0), number).await;
    let met = store
        .mark_due(unit, &[card(1)], at(1, 0), seq(2))
        .await
        .err();
    assert_misused(met.as_ref(), "a place moved back");

    let unit = fenced(stores, at(1, 0), number).await;
    let unit = sure(
        store.mark_due(unit, &[card(1)], at(1, 0), seq(4)).await,
        "mark_due",
    );
    stores.finish(unit).await;
}

/// Asserts that each call that needs the fence is `Misused` in a unit that was not fenced.
async fn unfenced<S: Stores>(stores: &S) {
    let store = stores.store();
    let unit = stores.begin(at(1, 0)).await;
    let met = store.place(unit).await.err();
    assert_misused(met.as_ref(), "the place read without the fence");
    let unit = stores.begin(at(1, 0)).await;
    let met = store
        .mark_due(unit, &[card(1)], at(1, 0), seq(1))
        .await
        .err();
    assert_misused(met.as_ref(), "a card made due without the fence");
    let unit = stores.begin(at(1, 0)).await;
    let met = store.make_due(unit, &[card(1)], at(1, 0)).await.err();
    assert_misused(
        met.as_ref(),
        "a card made due through no line without the fence",
    );
    let unit = stores.begin(at(1, 0)).await;
    let met = store.due_at(unit, card(1)).await.err();
    assert_misused(met.as_ref(), "a due time read without the fence");
    let unit = stores.begin(at(1, 0)).await;
    let met = store.keep_due(unit, card(1), None).await.err();
    assert_misused(met.as_ref(), "a due time kept without the fence");
    let unit = stores.begin(at(1, 0)).await;
    let met = store.await_pool(unit, card(1), at(1, 0), None).await.err();
    assert_misused(met.as_ref(), "a wait for a pool kept without the fence");
    let unit = stores.begin(at(1, 0)).await;
    let waits = store.await_resume(unit, card(1), at(1, 0), None).await;
    assert_misused(
        waits.err().as_ref(),
        "a wait for a resume kept without the fence",
    );
    let unit = stores.begin(at(1, 0)).await;
    let made = store.make_attempted_due(unit, at(1, 0)).await;
    assert_misused(
        made.err().as_ref(),
        "what has an attempt made due without the fence",
    );
    let unit = stores.begin(at(1, 0)).await;
    let made = store.make_resumed_due(unit, at(1, 0)).await;
    assert_misused(
        made.err().as_ref(),
        "what a pause kept back made due without the fence",
    );
    let unit = stores.begin(at(1, 0)).await;
    let met = store.failing_since(unit, card(1)).await.err();
    assert_misused(met.as_ref(), "a failing card read without the fence");
    let unit = stores.begin(at(1, 0)).await;
    let met = store
        .keep_failing(unit, card(1), at(1, 0), at(11, 0))
        .await
        .err();
    assert_misused(met.as_ref(), "a failing card kept without the fence");
}

/// Asserts that `failure`, what a call out of order met, is `Misused`, naming the call by `what`.
fn assert_misused(failure: Option<&Failure>, what: &str) {
    assert_eq!(case(failure), Some("Misused"), "{what}: {failure:?}");
}
