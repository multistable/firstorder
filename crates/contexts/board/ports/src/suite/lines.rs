// SPDX-License-Identifier: Apache-2.0
//! The clause of a card's lines as a unit reads them; and, in `chain`, those of the chain that the lines of a log are.

mod chain;

use std::num::NonZeroU16;

use crate::suite::given::{board, card, case, created, kept_policy, note, policy, sure, written};
use crate::suite::{ByHand, Stores};
use crate::{Read, Store};

pub use chain::{
    a_line_changed_or_taken_out_by_hand_is_found_at_its_place,
    a_line_taken_from_the_logs_end_shows_against_its_head,
    a_line_with_no_canonical_text_is_misused_and_nothing_is_kept,
    a_row_that_is_no_line_is_reported_broken_with_its_number,
    each_line_is_kept_with_its_digest_and_that_of_the_line_before_it,
    each_organisations_lines_are_a_chain_of_their_own,
    of_two_units_at_once_the_second_carries_on_from_the_firsts_line,
};

/// A unit reads every line of a card that it locked, in the card's order, its own among them, and reads none of a card that it did not lock or that holds a line that a newer program wrote.
///
/// Scenario: the cards 1 and 2 are created on `main` in one unit, and the card 1 is noted in another, so that its lines stand apart in the log. A unit locks the card 1, reads its lines, reads the time, notes it, reads its lines again, then reads the lines of the card 2, which it did not lock. Another unit locks the card 3, which the store does not hold, and reads its lines. Last, the card 2 is given by hand a line of a kind that this program does not know, and a unit locks it and reads its lines.
///
/// Expected behavior:
/// - the first read gives the card 1's creation and its note as the log holds them;
/// - the second gives them and then the unit's own note, as `append` returned it;
/// - the lines of the card 2, which the unit did not lock, are `Misused`;
/// - the card 3 has no lines;
/// - the card 2 then reads as newer at its lock, and its lines are `Misused`.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_unit_reads_every_line_of_a_card_that_it_locked_its_own_among_them<S: Stores>(
    stores: &S,
) {
    let store = stores.store();
    let main = board("main");
    kept_policy(&store, &policy(&["main"])).await;
    let made = written(
        &store,
        Some(&main),
        &[card(1), card(2)],
        &[created(card(1), &main, 1), created(card(2), &main, 2)],
    )
    .await;
    let noted = written(&store, None, &[card(1)], &[note(card(1), "noted")]).await;
    let kept: Vec<_> = made.iter().take(1).chain(&noted).cloned().collect();

    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let (unit, before) = sure(store.lines(unit, card(1)).await, "lines");
    let (unit, _) = sure(store.now(unit).await, "now");
    let (unit, own) = sure(
        store.append(unit, &[note(card(1), "again")]).await,
        "append",
    );
    let (unit, after) = sure(store.lines(unit, card(1)).await, "lines");
    let unlocked = store.lines(unit, card(2)).await.err();
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock(unit, card(3)).await, "lock");
    let (_, none) = sure(store.lines(unit, card(3)).await, "lines");
    stores
        .write_by_hand(ByHand::Line {
            card: Some(card(2)),
            kind: "card.unknown".to_owned(),
            v: NonZeroU16::MIN,
        })
        .await;
    let unit = sure(store.begin().await, "begin");
    let (unit, newer) = sure(store.lock(unit, card(2)).await, "lock");
    let unread = store.lines(unit, card(2)).await.err();

    assert_eq!(before, kept);
    assert_eq!(after, [kept, own].concat());
    assert_eq!(case(unlocked.as_ref()), Some("Misused"), "{unlocked:?}");
    assert_eq!(none, Vec::new());
    assert_eq!(
        newer,
        Some(Read::Newer {
            board: main,
            kind: "card.unknown".to_owned(),
            v: NonZeroU16::MIN
        })
    );
    assert_eq!(case(unread.as_ref()), Some("Misused"), "{unread:?}");
}
