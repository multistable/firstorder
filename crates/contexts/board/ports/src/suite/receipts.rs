// SPDX-License-Identifier: Apache-2.0
//! The clauses of a command's key: what a unit keeps under it, who reads it, how two units of one key take turns, where the key's calls stand in a unit's order, and, in `held`, what a key holds that this program did not write.

mod held;

use std::str::FromStr;

use wire::board::{ActorId, BoardId, CardId, Command, CommandKey, Receipt};
use wire::{Open, Sample};

use crate::suite::Stores;
use crate::suite::given::{
    board, card, case, created, instant, kept_policy, note, policy, sure, written,
};
use crate::{Busy, Failure, KeptReceipt, Store};

pub use held::{
    a_kept_command_of_a_known_name_that_does_not_read_is_unknown,
    a_kept_command_of_a_newer_name_reads_as_unknown,
    a_kept_refusal_of_a_newer_class_is_read_and_written_back_with_it,
    a_kept_refusal_of_a_newer_code_is_read_and_written_back_with_it,
    a_key_of_255_characters_is_kept_and_read_back,
    what_a_key_holds_out_of_the_published_form_is_corrupt,
};

/// A receipt kept under a key is read by a later unit of that actor's key, and of no other; a unit dropped before it finishes keeps none.
///
/// Scenario: on a store whose clock is fixed, a first unit locks an actor's key `first`, finds nothing under it, reads the time and keeps a committed command's receipt under it, sent to the card 1; a second does the same under `second` with a refused command's receipt, sent to the card 2; a third under `dropped`, and is dropped. Later units read each of the three keys, the key `first` of another actor, and a key that no unit kept.
///
/// Expected behavior:
/// - under `first` and `second`, a later unit reads the card, the command and the receipt that were kept there, and the fixed time;
/// - under `dropped`, under the other actor's `first` and under the key that no unit kept, it reads nothing.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_receipt_is_read_under_its_actors_key_alone_and_a_dropped_unit_keeps_none<
    S: Stores,
>(
    stores: &S,
) {
    let at = instant(946_684_800, 7);
    let store = stores.fixed(at);
    let [(sent, committed), (refused_sent, refused)] = sent();
    kept(&store, actor(1), &key("first"), card(1), &sent, &committed).await;
    kept(
        &store,
        actor(1),
        &key("second"),
        card(2),
        &refused_sent,
        &refused,
    )
    .await;
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(
        store.receipt(unit, actor(1), &key("dropped")).await,
        "receipt",
    );
    let (unit, _) = sure(store.now(unit).await, "now");
    drop(sure(
        store
            .keep_receipt(unit, actor(1), &key("dropped"), card(1), &sent, &committed)
            .await,
        "keep_receipt",
    ));

    assert_eq!(
        under(&store, actor(1), "first").await,
        Some(KeptReceipt {
            card: card(1),
            command: Open::Known(sent),
            receipt: committed,
            at
        })
    );
    assert_eq!(
        under(&store, actor(1), "second").await,
        Some(KeptReceipt {
            card: card(2),
            command: Open::Known(refused_sent),
            receipt: refused,
            at
        })
    );
    assert_eq!(under(&store, actor(1), "dropped").await, None);
    assert_eq!(under(&store, actor(2), "first").await, None);
    assert_eq!(under(&store, actor(1), "never").await, None);
}

/// A second unit that locks a key that a first unit holds waits for it: past the time that the store gives a wait it is `Busy`, and once the first ends it reads what the first kept.
///
/// Scenario: a first unit locks an actor's key, reads the time and keeps a receipt under it, and holds it; a second unit locks the key and waits past its time; a third, of another handle, locks the key while the first holds it, and the first finishes once the third waits.
///
/// Expected behavior:
/// - the second unit's lock is `Busy`;
/// - the third unit's lock waits, which the store's tests see, and it reads the card, the command and the receipt that the first kept.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_second_unit_of_a_key_waits_for_its_lock_and_reads_the_first_units_receipt<
    S: Stores,
>(
    stores: &S,
) {
    let (first, third) = (stores.store(), stores.store());
    let [(command, receipt), _] = sent();
    let unit = sure(first.begin().await, "begin");
    let (unit, _) = sure(first.receipt(unit, actor(1), &key("k")).await, "receipt");
    let (unit, _) = sure(first.now(unit).await, "now");
    let holding = sure(
        first
            .keep_receipt(unit, actor(1), &key("k"), card(1), &command, &receipt)
            .await,
        "keep_receipt",
    );
    let second = sure(first.begin().await, "begin");
    let busy = first.receipt(second, actor(1), &key("k")).await.err();
    let waiting = sure(third.begin().await, "begin");

    let (read, finished) = stores
        .both(third.receipt(waiting, actor(1), &key("k")), async {
            stores.waiting().await;
            first.finish(holding).await
        })
        .await;

    sure(finished, "finish");
    assert_eq!(busy, Some(Failure::Busy(Busy::NotGiven)));
    assert_eq!(
        sure(read, "receipt")
            .1
            .map(|kept| (kept.card, kept.command, kept.receipt)),
        Some((card(1), Open::Known(command), receipt))
    );
}

/// A key's calls out of the unit's order are `Misused`, and the order that the port states, the key first and its receipt last, is not.
///
/// Scenario: a policy names the board `main`, on which the card 1 is created; then fresh units make, each, one call out of order: the key's lock after a board's lock, after a card's, after the time, or after another key; the receipt kept for a key that the unit did not lock, before the time, a second time, or under a key that holds one already; a card's lock or an append after the receipt. Last, one unit locks a key, `main` and the card 1, reads the time, notes the card, keeps the key's receipt and finishes.
///
/// Expected behavior:
/// - each call out of order is `Misused`;
/// - the last unit's calls are given, and its receipt is kept.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_keys_call_out_of_the_units_order_is_misused<S: Stores>(stores: &S) {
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
    let [(command, receipt), _] = sent();
    kept(&store, actor(1), &key("kept"), card(1), &command, &receipt).await;

    locks_out_of_order(&store, &main).await;
    receipts_out_of_order(&store, &command, &receipt).await;

    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.receipt(unit, actor(1), &key("k")).await, "receipt");
    let (unit, _) = sure(store.lock_board(unit, &main).await, "lock_board");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let (unit, _) = sure(store.now(unit).await, "now");
    let (unit, _) = sure(
        store.append(unit, &[note(card(1), "noted")]).await,
        "append",
    );
    let unit = sure(
        store
            .keep_receipt(unit, actor(1), &key("k"), card(1), &command, &receipt)
            .await,
        "keep_receipt",
    );
    sure(store.finish(unit).await, "finish");
    assert!(under(&store, actor(1), "k").await.is_some());
}

/// Asserts that each lock of a key out of order is `Misused`: after a board's lock, after a card's, after the time, or after another key.
async fn locks_out_of_order<S: Store>(store: &S, main: &BoardId) {
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock_board(unit, main).await, "lock_board");
    let met = store.receipt(unit, actor(1), &key("k")).await.err();
    assert_misused(met.as_ref(), "a key after a board");
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let met = store.receipt(unit, actor(1), &key("k")).await.err();
    assert_misused(met.as_ref(), "a key after a card");
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.now(unit).await, "now");
    let met = store.receipt(unit, actor(1), &key("k")).await.err();
    assert_misused(met.as_ref(), "a key after the time");
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.receipt(unit, actor(1), &key("a")).await, "receipt");
    let met = store.receipt(unit, actor(1), &key("b")).await.err();
    assert_misused(met.as_ref(), "a second key");
}

/// Asserts that each keeping of a receipt out of order is `Misused`, and each lock or append after it: for a key that the unit did not lock, before the time, a second time, and under a key that holds a receipt already.
async fn receipts_out_of_order<S: Store>(store: &S, command: &Command, receipt: &Receipt) {
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.receipt(unit, actor(1), &key("a")).await, "receipt");
    let (unit, _) = sure(store.now(unit).await, "now");
    let met = store
        .keep_receipt(unit, actor(1), &key("b"), card(1), command, receipt)
        .await
        .err();
    assert_misused(
        met.as_ref(),
        "a receipt for a key that the unit did not lock",
    );
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.receipt(unit, actor(1), &key("a")).await, "receipt");
    let met = store
        .keep_receipt(unit, actor(1), &key("a"), card(1), command, receipt)
        .await
        .err();
    assert_misused(met.as_ref(), "a receipt before the time");
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.receipt(unit, actor(1), &key("kept")).await, "receipt");
    let (unit, _) = sure(store.now(unit).await, "now");
    let met = store
        .keep_receipt(unit, actor(1), &key("kept"), card(1), command, receipt)
        .await
        .err();
    assert_misused(met.as_ref(), "a receipt under a key that holds one");

    let a = key("a");
    let kept = |unit| store.keep_receipt(unit, actor(1), &a, card(1), command, receipt);
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.receipt(unit, actor(1), &key("a")).await, "receipt");
    let (unit, _) = sure(store.now(unit).await, "now");
    let unit = sure(kept(unit).await, "keep_receipt");
    let met = kept(unit).await.err();
    assert_misused(met.as_ref(), "a second receipt");
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.receipt(unit, actor(1), &key("a")).await, "receipt");
    let (unit, _) = sure(store.now(unit).await, "now");
    let unit = sure(kept(unit).await, "keep_receipt");
    let met = store.lock(unit, card(1)).await.err();
    assert_misused(met.as_ref(), "a card after the receipt");
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.receipt(unit, actor(1), &key("a")).await, "receipt");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let (unit, _) = sure(store.now(unit).await, "now");
    let unit = sure(kept(unit).await, "keep_receipt");
    let met = store.append(unit, &[note(card(1), "noted")]).await.err();
    assert_misused(met.as_ref(), "an append after the receipt");
}

/// Keeps `receipt` under `actor`'s `key`, with `command` sent to `card`, in a unit of its own that locks the key, finds nothing under it and reads the time.
pub(super) async fn kept<S: Store>(
    store: &S,
    actor: ActorId,
    key: &CommandKey,
    card: CardId,
    command: &Command,
    receipt: &Receipt,
) {
    let unit = sure(store.begin().await, "begin");
    let (unit, found) = sure(store.receipt(unit, actor, key).await, "receipt");
    assert_eq!(found, None, "{key}");
    let (unit, _) = sure(store.now(unit).await, "now");
    let unit = sure(
        store
            .keep_receipt(unit, actor, key, card, command, receipt)
            .await,
        "keep_receipt",
    );
    sure(store.finish(unit).await, "finish");
}

/// Returns what `actor`'s key `text` holds, read in a unit that is then dropped.
pub(super) async fn under<S: Store>(store: &S, actor: ActorId, text: &str) -> Option<KeptReceipt> {
    let unit = sure(store.begin().await, "begin");
    sure(store.receipt(unit, actor, &key(text)).await, "receipt").1
}

/// Returns two commands as they were sent, each with a receipt: the first committed, the second refused.
pub(super) fn sent() -> [(Command, Receipt); 2] {
    let pairs: Vec<(Command, Receipt)> = Command::samples()
        .into_iter()
        .zip(Receipt::samples())
        .collect();
    sure(
        <[(Command, Receipt); 2]>::try_from(pairs).map_err(|pairs| pairs.len()),
        "two commands, each with a receipt",
    )
}

/// Returns the command's key `text`.
pub(super) fn key(text: &str) -> CommandKey {
    sure(CommandKey::from_str(text), "a command's key")
}

/// The number past which the actors' ids are numbered, so that an actor's id never meets a card's.
const ACTORS: u128 = 0xb000;

/// Returns the actor's id numbered `n`, past [`ACTORS`].
pub(super) fn actor(n: u8) -> ActorId {
    ActorId::numbered(ACTORS + u128::from(n))
}

/// Asserts that `failure`, what a call out of order met, is `Misused`, naming the call by `what`.
fn assert_misused(failure: Option<&Failure>, what: &str) {
    assert_eq!(case(failure), Some("Misused"), "{what}: {failure:?}");
}
