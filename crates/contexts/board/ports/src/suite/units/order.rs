// SPDX-License-Identifier: Apache-2.0
//! The clause of a unit's order: each call out of it is refused, and the order that the port states is not.

use std::collections::BTreeMap;
use std::str::FromStr;

use wire::board::{BoardId, Target};
use wire::object::Id;

use crate::suite::Stores;
use crate::suite::given::{
    about_none, board, card, case, comment, created, kept_policy, linked_to, note, policy, sure,
    written,
};
use crate::{Failure, KeptObject, Store, Wanted};

/// A call out of the unit's order is `Misused`, and the order that the port states is not.
///
/// Scenario: a policy names the boards `a` and `b`, on which the cards 1 and 2 are created; then fresh units make, each, one call out of order: a board's lock after a card's, after the time, or after a greater board's; a card's lock after a greater card's, after the time, or after the head; an append before the time, of a line on a card that the unit did not lock, of a card created without its board's lock, of a line on a card that the store does not hold, or of a line that creates a card or adds a link and names no card; the policy's lock after a board's, or after the time; a policy and an object kept without that lock, or, under it, after a board's or after the time, and a policy of files that do not read; the facts asked before the time, a count of a board that the unit did not lock, or a comment on a card that it did not lock. Last, one unit locks the policy twice, `a`, `b`, the card 1 twice and the card 2.
///
/// Expected behavior:
/// - each call out of order is `Misused`;
/// - the last unit's locks are given.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_call_out_of_the_units_order_is_misused<S: Stores>(stores: &S) {
    let store = stores.store();
    let (a, b) = (board("a"), board("b"));
    kept_policy(&store, &policy(&["a", "b"])).await;
    let made = [created(card(1), &a, 1), created(card(2), &a, 2)];
    written(&store, Some(&a), &[card(1), card(2)], &made).await;

    locks_out_of_order(&store, &a, &b).await;
    writes_out_of_order(&store, &a).await;
    policies_out_of_order(&store, &a).await;
    facts_out_of_order(&store, &a).await;

    let unit = sure(store.begin().await, "begin");
    let unit = sure(store.lock_policy(unit).await, "lock_policy");
    let unit = sure(store.lock_policy(unit).await, "lock_policy");
    let (unit, _) = sure(store.lock_board(unit, &a).await, "lock_board");
    let (unit, _) = sure(store.lock_board(unit, &b).await, "lock_board");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let (unit, _) = sure(store.lock(unit, card(2)).await, "lock");
    sure(store.finish(unit).await, "finish");
}

/// Asserts that each lock out of order is `Misused`: a board's after a card's, after the time or after a greater board's; a card's after a greater card's, after the time or after the head.
async fn locks_out_of_order<S: Store>(store: &S, a: &BoardId, b: &BoardId) {
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let met = store.lock_board(unit, a).await.err();
    assert_misused(met.as_ref(), "a board after a card");
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.now(unit).await, "now");
    let met = store.lock_board(unit, a).await.err();
    assert_misused(met.as_ref(), "a board after the time");
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock_board(unit, b).await, "lock_board");
    let met = store.lock_board(unit, a).await.err();
    assert_misused(met.as_ref(), "a board after a greater board");

    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock(unit, card(2)).await, "lock");
    let met = store.lock(unit, card(1)).await.err();
    assert_misused(met.as_ref(), "a card after a greater card");
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.now(unit).await, "now");
    let met = store.lock(unit, card(1)).await.err();
    assert_misused(met.as_ref(), "a card after the time");
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let (unit, _) = sure(store.now(unit).await, "now");
    let (unit, _) = sure(
        store.append(unit, &[note(card(1), "noted")]).await,
        "append",
    );
    let met = store.lock(unit, card(2)).await.err();
    assert_misused(met.as_ref(), "a card after the head");
}

/// Asserts that each write out of order is `Misused`: an append before the time, of a line on a card that the unit did not lock, of a card created without its board's lock, of a line on a card that the store does not hold, or of a line that creates a card or adds a link and names no card.
async fn writes_out_of_order<S: Store>(store: &S, a: &BoardId) {
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let met = store.append(unit, &[note(card(1), "noted")]).await.err();
    assert_misused(met.as_ref(), "an append before the time");
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let (unit, _) = sure(store.now(unit).await, "now");
    let met = store.append(unit, &[note(card(2), "noted")]).await.err();
    assert_misused(met.as_ref(), "a line on a card that the unit did not lock");
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock(unit, card(3)).await, "lock");
    let (unit, _) = sure(store.now(unit).await, "now");
    let met = store.append(unit, &[created(card(3), a, 3)]).await.err();
    assert_misused(met.as_ref(), "a card created without its board's lock");
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock(unit, card(3)).await, "lock");
    let (unit, _) = sure(store.now(unit).await, "now");
    let met = store.append(unit, &[note(card(3), "noted")]).await.err();
    assert_misused(
        met.as_ref(),
        "a line on a card that the store does not hold",
    );
    for (event, what) in [
        (created(card(3), a, 3).event, "a creation of no card"),
        (linked_to(card(1), 1, address()).event, "a link on no card"),
    ] {
        let unit = sure(store.begin().await, "begin");
        let (unit, _) = sure(store.lock_board(unit, a).await, "lock_board");
        let (unit, _) = sure(store.now(unit).await, "now");
        let met = store.append(unit, &[about_none(event)]).await.err();
        assert_misused(met.as_ref(), what);
    }
}

/// Asserts that each call of the policy out of order is `Misused`: its lock after a board's, or after the time; a policy and an object kept without that lock, or, under it, after a board's or after the time; and a policy of files that do not read.
async fn policies_out_of_order<S: Store>(store: &S, a: &BoardId) {
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock_board(unit, a).await, "lock_board");
    let met = store.lock_policy(unit).await.err();
    assert_misused(met.as_ref(), "the policy's lock after a board's");
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.now(unit).await, "now");
    let met = store.lock_policy(unit).await.err();
    assert_misused(met.as_ref(), "the policy's lock after the time");

    let files = policy(&["a"]);
    let settings = sure(Id::from_str("settings"), "an object's id");
    let object = KeptObject::UNWRITTEN;
    let unit = sure(store.begin().await, "begin");
    let met = store.keep_policy(unit, &files).await.err();
    assert_misused(met.as_ref(), "a policy kept without its lock");
    let unit = sure(store.begin().await, "begin");
    let met = store
        .keep_object(unit, "settings", &settings, &object)
        .await
        .err();
    assert_misused(met.as_ref(), "an object kept without the policy's lock");
    let unit = policy_then_board(store, a).await;
    let met = store.keep_policy(unit, &files).await.err();
    assert_misused(met.as_ref(), "a policy kept after a board's lock");
    let unit = policy_then_board(store, a).await;
    let met = store
        .keep_object(unit, "settings", &settings, &object)
        .await
        .err();
    assert_misused(met.as_ref(), "an object kept after a board's lock");
    let unit = policy_then_time(store).await;
    let met = store.keep_policy(unit, &files).await.err();
    assert_misused(met.as_ref(), "a policy kept after the time");
    let unit = policy_then_time(store).await;
    let met = store
        .keep_object(unit, "settings", &settings, &object)
        .await
        .err();
    assert_misused(met.as_ref(), "an object kept after the time");

    let unit = sure(store.begin().await, "begin");
    let unit = sure(store.lock_policy(unit).await, "lock_policy");
    let met = store.keep_policy(unit, &BTreeMap::new()).await.err();
    assert_misused(met.as_ref(), "a policy of files that do not read");
}

/// Returns a unit of `store`, still open, that locked the policy and then the board `a`.
async fn policy_then_board<S: Store>(store: &S, a: &BoardId) -> S::Unit {
    let unit = sure(store.begin().await, "begin");
    let unit = sure(store.lock_policy(unit).await, "lock_policy");
    sure(store.lock_board(unit, a).await, "lock_board").0
}

/// Returns a unit of `store`, still open, that locked the policy and then read the time.
async fn policy_then_time<S: Store>(store: &S) -> S::Unit {
    let unit = sure(store.begin().await, "begin");
    let unit = sure(store.lock_policy(unit).await, "lock_policy");
    sure(store.now(unit).await, "now").0
}

/// Returns an address, as a link's target.
fn address() -> Target {
    Target::Address("https://example.com/one".to_owned())
}

/// Asserts that each ask of the facts out of order is `Misused`: before the time, for a count of a board that the unit did not lock, or for a comment on a card that it did not lock.
async fn facts_out_of_order<S: Store>(store: &S, a: &BoardId) {
    let nothing = Wanted {
        capped: None,
        from: None,
        cites: None,
    };
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let met = store.facts(unit, &nothing).await.err();
    assert_misused(met.as_ref(), "the facts before the time");
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let (unit, _) = sure(store.now(unit).await, "now");
    let count = Wanted {
        capped: Some((a.clone(), Vec::new())),
        ..nothing.clone()
    };
    let met = store.facts(unit, &count).await.err();
    assert_misused(
        met.as_ref(),
        "a count of a board that the unit did not lock",
    );
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let (unit, _) = sure(store.now(unit).await, "now");
    let cited = Wanted {
        cites: Some((card(2), comment(1))),
        ..nothing
    };
    let met = store.facts(unit, &cited).await.err();
    assert_misused(
        met.as_ref(),
        "a comment on a card that the unit did not lock",
    );
}

/// Asserts that `failure`, what a call out of order met, is `Misused`, naming the call by `what`.
fn assert_misused(failure: Option<&Failure>, what: &str) {
    assert_eq!(case(failure), Some("Misused"), "{what}: {failure:?}");
}
