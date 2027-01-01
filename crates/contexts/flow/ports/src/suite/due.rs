// SPDX-License-Identifier: Apache-2.0
//! The clauses of the cards' due times and the engine's place: a card made due keeps its earliest due time, the place moves in the same unit, a unit dropped keeps neither, the cards due by a time are read in their order, and a due time is kept to the microsecond. Those of the effects (acts owed outside), which are due as a card is, stand in `effects`, and of those that a consent owes in `bindings`, that of the cards that wait for a pool in `pool`, and those of the cards that an organisation's pause concerns in `pause`.

mod bindings;
mod effects;
mod pause;
mod pool;

use std::num::NonZeroU16;

use jiff::Timestamp;
use wire::Time;

use crate::Store;
use crate::suite::Stores;
use crate::suite::given::{at, card, engine, fenced, instant, kept, nanoseconds_after, seq, sure};

pub use bindings::{
    a_consents_effect_is_due_while_the_forge_rests,
    a_consents_effect_is_kept_apart_from_a_cards_of_the_same_id,
};
pub use effects::{
    a_call_of_the_effects_out_of_order_is_misused,
    a_second_unit_waits_for_an_effect_and_reads_what_the_first_kept,
    a_unit_that_is_not_the_effects_organisations_is_misused,
    an_effect_is_kept_as_its_tries_leave_it_until_it_is_removed,
    one_card_owes_an_effect_in_each_of_two_organisations_apart,
    the_cells_side_finds_an_organisation_that_owes_an_effect_alone,
    the_effects_due_by_a_time_are_read_as_their_next_try_may_begin,
};
pub use pause::{
    a_card_that_a_pause_kept_back_is_made_due_once_and_no_other_is,
    each_card_that_has_an_attempt_is_made_due_and_no_other_is,
};
pub use pool::a_card_that_found_no_pool_is_due_once_its_organisation_has_one;

/// A card made due keeps its earliest due time, so that one due later is made due earlier, a due time kept replaces it whatever it was, and the engine's place moves on in the same unit, or stays where cards are made due through no line; a unit dropped keeps neither.
///
/// Scenario: a lease is claimed at 0 s. A unit at 1 s reads the place, makes the cards 2, 1 and 2 due at 1 s through the line 3, and reads the place and the two cards' due times again. A unit at 2 s makes the cards 1 and 3 due at 2 s through the line 5, keeps the card 2 due at 900 s, the card 3 due at no time and the cards 4 and 5, never made due, at 10 s. A unit at 3 s makes the cards 3 and 4 due at 3 s through the line 6, and the cards 6, 5, 1 and 6 due at 3 s through no line. A unit at 4 s makes the card 2 due at 4 s through the line 9, keeps the card 1 due at no time, and is dropped. A last unit reads them all.
///
/// Expected behavior:
/// - the place is none before the first unit makes any card due, and the line 3 after, in the same unit, where each of the two cards is due at 1 s;
/// - at the end, the place is the line 6; the card 1 is due at 1 s, its earlier due time; the card 2 at 900 s, as kept; the card 3 at 3 s, made due again after it was due at no time; the cards 4 and 5 at 3 s, made due earlier than the 10 s at which each was kept due; and the card 6 at 3 s, never made due before;
/// - the dropped unit changed nothing of these.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_card_made_due_keeps_its_earliest_due_time_and_the_place_moves_with_it<S: Stores>(
    stores: &S,
) {
    let store = stores.store();
    let cards = [1, 2, 3, 4, 5, 6].map(card);
    let number = engine(stores, at(0, 0)).await;
    let unit = fenced(stores, at(1, 0), number).await;
    let (unit, before) = sure(store.place(unit).await, "place");
    let marked = [card(2), card(1), card(2)];
    let unit = sure(
        store.mark_due(unit, &marked, at(1, 0), seq(3)).await,
        "mark_due",
    );
    let (unit, after) = sure(store.place(unit).await, "place");
    let (unit, first) = sure(store.due_at(unit, card(1)).await, "due_at");
    let (unit, second) = sure(store.due_at(unit, card(2)).await, "due_at");
    stores.finish(unit).await;

    let unit = fenced(stores, at(2, 0), number).await;
    let marked = [card(1), card(3)];
    let unit = sure(
        store.mark_due(unit, &marked, at(2, 0), seq(5)).await,
        "mark_due",
    );
    let unit = sure(
        store.keep_due(unit, card(2), Some(at(900, 0))).await,
        "keep_due",
    );
    let mut unit = sure(store.keep_due(unit, card(3), None).await, "keep_due");
    for later in [card(4), card(5)] {
        let kept = store.keep_due(unit, later, Some(at(10, 0))).await;
        unit = sure(kept, "keep_due");
    }
    stores.finish(unit).await;
    let unit = fenced(stores, at(3, 0), number).await;
    let marked = [card(3), card(4)];
    let unit = sure(
        store.mark_due(unit, &marked, at(3, 0), seq(6)).await,
        "mark_due",
    );
    let made = [card(6), card(5), card(1), card(6)];
    let unit = sure(store.make_due(unit, &made, at(3, 0)).await, "make_due");
    stores.finish(unit).await;
    let unit = fenced(stores, at(4, 0), number).await;
    let unit = sure(
        store.mark_due(unit, &[card(2)], at(4, 0), seq(9)).await,
        "mark_due",
    );
    drop(sure(store.keep_due(unit, card(1), None).await, "keep_due"));

    let end = kept(stores, at(5, 0), number, &cards).await;
    assert_eq!(before, None);
    assert_eq!(after, Some(seq(3)));
    assert_eq!((first, second), (Some(at(1, 0)), Some(at(1, 0))));
    assert_eq!(
        end,
        (
            Some(seq(6)),
            vec![
                Some(at(1, 0)),
                Some(at(900, 0)),
                Some(at(3, 0)),
                Some(at(3, 0)),
                Some(at(3, 0)),
                Some(at(3, 0))
            ]
        )
    );
}

/// The cards due by a time are those whose due time is that time or earlier, the earliest first and, among those due at one time, by ascending id, as many as the limit allows; a card due at no time is among them only where it waited for the pool that its organisation has now.
///
/// Scenario: a lease is claimed at 0 s. One unit makes the card 1 due at 1 s through the line 1, the cards 6 and 5 due at 20 s through the line 2, and keeps the card 3 due at 10 s, the card 4 due at 10.000001 s, the card 2 due at 15 s and the card 7 due at no time. The cards due are read by 9.999999 s, by 10 s, by 20 s with a limit of 2, and by 20 s with a limit of 10.
///
/// Expected behavior:
/// - by 9.999999 s: the card 1;
/// - by 10 s: the cards 1 and 3;
/// - by 20 s, with a limit of 2: the cards 1 and 3;
/// - by 20 s, with a limit of 10: the cards 1, 3, 4, 2, 5 and 6.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn the_cards_due_by_a_time_are_read_earliest_first_within_the_limit<S: Stores>(
    stores: &S,
) {
    let store = stores.store();
    let number = engine(stores, at(0, 0)).await;
    let unit = fenced(stores, at(1, 0), number).await;
    let unit = sure(
        store.mark_due(unit, &[card(1)], at(1, 0), seq(1)).await,
        "mark_due",
    );
    let marked = [card(6), card(5)];
    let unit = sure(
        store.mark_due(unit, &marked, at(20, 0), seq(2)).await,
        "mark_due",
    );
    let unit = sure(
        store.keep_due(unit, card(3), Some(at(10, 0))).await,
        "keep_due",
    );
    let unit = sure(
        store.keep_due(unit, card(4), Some(at(10, 1))).await,
        "keep_due",
    );
    let unit = sure(
        store.keep_due(unit, card(2), Some(at(15, 0))).await,
        "keep_due",
    );
    let unit = sure(store.keep_due(unit, card(7), None).await, "keep_due");
    stores.finish(unit).await;
    let (two, ten) = (limit(2), limit(10));

    let before = sure(store.due(at(9, 999_999), ten).await, "due");
    let by_then = sure(store.due(at(10, 0), ten).await, "due");
    let within = sure(store.due(at(20, 0), two).await, "due");
    let all = sure(store.due(at(20, 0), ten).await, "due");

    assert_eq!(before, [card(1)]);
    assert_eq!(by_then, [card(1), card(3)]);
    assert_eq!(within, [card(1), card(3)]);
    assert_eq!(all, [card(1), card(3), card(4), card(2), card(5), card(6)]);
}

/// A due time is kept to the microsecond, what is finer dropped, up to the greatest time that a time holds, and the cards due by a time are read by it to the microsecond.
///
/// Scenario: a lease is claimed at 0 s. A unit at 1 s keeps the card 1 due at 5 June 2255, 23:47:34.740993 UTC, past 2^53 microseconds since 1970; makes the card 2 due one microsecond later, through the line 1; keeps the card 3 due at the greatest time that a time holds, 30 December 9999, 22:00:00.999999999 UTC; and keeps the card 4 due 999 nanoseconds after 10.000001 s. A unit at 2 s reads their due times; then the cards due are read by the card 1's due time, and by the greatest time.
///
/// Expected behavior:
/// - the cards 1 and 2 are due at the times given, to the microsecond;
/// - the card 3 is due at 30 December 9999, 22:00:00.999999 UTC, and the card 4 at 10.000001 s: what is finer than a microsecond is dropped;
/// - by the card 1's due time, the cards 4 and 1 are due; by the greatest time, the cards 4, 1, 2 and 3.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_due_time_is_kept_to_the_microsecond_up_to_the_greatest_time<S: Stores>(stores: &S) {
    let store = stores.store();
    let past_2255 = instant("2255-06-05T23:47:34.740993Z");
    let after_it = instant("2255-06-05T23:47:34.740994Z");
    let greatest = Time::from(Timestamp::MAX);
    let finer = nanoseconds_after(at(10, 1), 999);
    let number = engine(stores, at(0, 0)).await;
    let unit = fenced(stores, at(1, 0), number).await;
    let unit = sure(
        store.keep_due(unit, card(1), Some(past_2255)).await,
        "keep_due",
    );
    let unit = sure(
        store.mark_due(unit, &[card(2)], after_it, seq(1)).await,
        "mark_due",
    );
    let unit = sure(
        store.keep_due(unit, card(3), Some(greatest)).await,
        "keep_due",
    );
    let unit = sure(store.keep_due(unit, card(4), Some(finer)).await, "keep_due");
    stores.finish(unit).await;
    let cards = [card(1), card(2), card(3), card(4)];

    let (_, due) = kept(stores, at(2, 0), number, &cards).await;
    let by_then = sure(store.due(past_2255, limit(10)).await, "due");
    let all = sure(store.due(greatest, limit(10)).await, "due");

    let last = instant("9999-12-30T22:00:00.999999Z");
    assert_eq!(
        due,
        [Some(past_2255), Some(after_it), Some(last), Some(at(10, 1))]
    );
    assert_eq!(by_then, [card(4), card(1)]);
    assert_eq!(all, [card(4), card(1), card(2), card(3)]);
}

/// Returns the limit `n`, which is not 0.
fn limit(n: u16) -> NonZeroU16 {
    sure(NonZeroU16::new(n).ok_or("zero"), "a limit")
}
