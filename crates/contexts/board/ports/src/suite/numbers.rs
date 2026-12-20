// SPDX-License-Identifier: Apache-2.0
//! The clauses of the store's numbers: each line's `seq` and revision, each board's next number, and the bounds of all three.

use wire::board::{BoardId, CardId, GREATEST_EXACT};

use crate::suite::given::{
    board, card, case, created, kept_policy, locked, next_number, note, places, policy, revision,
    sure, written,
};
use crate::suite::{ByHand, Stores};
use crate::{Failure, Line, Store};

/// Lines are numbered on from the head, in the order given, with no gap and no number twice, by every unit and every handle; each card's from its revision, from 1.
///
/// Scenario: on one handle, a unit creates a card and notes it; on another, a unit creates a second card; on the first, a unit notes the first card twice; then two units, one on each handle, each note one card at once, twice and once.
///
/// Expected behavior:
/// - the first unit's lines take the `seq`s 1 and 2, at the revisions 1 and 2;
/// - the second's takes 3, at revision 1, and the third's 4 and 5, at the revisions 3 and 4;
/// - the two units at once take 6, 7 and 8 between them, each its own in a row and in its order, at the revisions 5 and 6 of the first card and 2 of the second;
/// - the first card is read at revision 6, and the second at revision 2.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn lines_are_numbered_on_from_the_head_and_each_cards_from_its_revision<S: Stores>(
    stores: &S,
) {
    let (one, other) = (stores.store(), stores.store());
    let main = board("main");
    kept_policy(&one, &policy(&["main"])).await;
    let made = [created(card(1), &main, 1), note(card(1), "noted")];
    let first = written(&one, Some(&main), &[card(1)], &made).await;
    let made = [created(card(2), &main, 2)];
    let second = written(&other, Some(&main), &[card(2)], &made).await;
    let noted = [note(card(1), "again"), note(card(1), "once more")];
    let third = written(&one, None, &[card(1)], &noted).await;
    let (at_once, beside) = stores
        .both(
            written(&one, None, &[card(1)], &noted),
            written(&other, None, &[card(2)], &[note(card(2), "beside")]),
        )
        .await;

    assert_eq!(places(&first), [(1, 1), (2, 2)]);
    assert_eq!(places(&second), [(3, 1)]);
    assert_eq!(places(&third), [(4, 3), (5, 4)]);
    let (at_once, beside) = (places(&at_once), places(&beside));
    assert!(
        at_once == [(6, 5), (7, 6)] && beside == [(8, 2)]
            || beside == [(6, 2)] && at_once == [(7, 5), (8, 6)],
        "{at_once:?} and {beside:?}"
    );
    assert_eq!(revision(locked(&one, card(1)).await.as_ref()), Some(6));
    assert_eq!(revision(locked(&one, card(2)).await.as_ref()), Some(2));
}

/// A board's next number moves on by the cards that a unit creates on it, and by nothing else; a board and a number are one card's, and a card's id is one card's on every board.
///
/// Scenario: a policy names the boards `main` and `other`. On `main`, a unit creates one card; a second creates three and notes one of them; a third notes a card; a fourth creates a card at a number already taken. Then a unit creates a card on `main` and, while it holds the head, another creates a card of the same id on `other`, and the first finishes.
///
/// Expected behavior:
/// - `main`'s next number is 1, then 2, 5 and 5;
/// - the card at a number already taken is `Corrupt`, and the number stays 5;
/// - the card of the same id on `other` is `Raced`, and `other`'s next number stays 1.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_boards_next_number_moves_by_the_cards_that_a_unit_creates<S: Stores>(stores: &S) {
    let store = stores.store();
    let (main, other) = (board("main"), board("other"));
    kept_policy(&store, &policy(&["main", "other"])).await;
    let mut next = vec![next_number(&store, &main).await];
    written(
        &store,
        Some(&main),
        &[card(1)],
        &[created(card(1), &main, 1)],
    )
    .await;
    next.push(next_number(&store, &main).await);
    let pieces = [card(2), card(3), card(4)];
    let mut made: Vec<_> = pieces
        .iter()
        .zip(2..)
        .map(|(piece, number)| created(*piece, &main, number))
        .collect();
    made.push(note(card(2), "noted"));
    written(&store, Some(&main), &pieces, &made).await;
    next.push(next_number(&store, &main).await);
    written(&store, None, &[card(1)], &[note(card(1), "noted")]).await;
    next.push(next_number(&store, &main).await);
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock_board(unit, &main).await, "lock_board");
    let (unit, _) = sure(store.lock(unit, card(5)).await, "lock");
    let (unit, _) = sure(store.now(unit).await, "now");
    let taken = store
        .append(unit, &[created(card(5), &main, 2)])
        .await
        .err();
    next.push(next_number(&store, &main).await);

    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock_board(unit, &main).await, "lock_board");
    let (unit, _) = sure(store.lock(unit, card(6)).await, "lock");
    let (unit, _) = sure(store.now(unit).await, "now");
    let (first, _) = sure(
        store.append(unit, &[created(card(6), &main, 5)]).await,
        "append",
    );
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock_board(unit, &other).await, "lock_board");
    let (unit, _) = sure(store.lock(unit, card(6)).await, "lock");
    let (later, _) = sure(store.now(unit).await, "now");
    let (raced, finished) = stores
        .both(
            store.append(later, &[created(card(6), &other, 1)]),
            store.finish(first),
        )
        .await;
    sure(finished, "finish");

    assert_eq!(next, [1, 2, 5, 5, 5]);
    assert_eq!(case(taken.as_ref()), Some("Corrupt"), "{taken:?}");
    assert_eq!(raced.err(), Some(Failure::Raced));
    assert_eq!(next_number(&store, &other).await, 1);
}

/// A `seq`, a revision or a board's next number that a unit would take past its bound is `Corrupt`, and the unit writes nothing.
///
/// Scenario: a card is created on `main`. By hand, the head is set one short of 2^53 − 1, and a unit notes the card twice, then another once; the head is set back, the card's revision is set to 2^32 − 1, and a unit notes it; `main`'s next number is set to 2^32 − 1, and a unit creates a card at it.
///
/// Expected behavior:
/// - the two lines past the head's bound are `Corrupt`, and the one line after them takes the `seq` 2^53 − 1 at the revision 2;
/// - the line past the revision's bound is `Corrupt`, and the card is read at revision 2 still;
/// - the card past the number's bound is `Corrupt`, and `main`'s next number is 2^32 − 1 still.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_number_past_its_bound_is_corrupt_and_writes_nothing<S: Stores>(stores: &S) {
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
    let mut met = Vec::new();

    stores.write_by_hand(ByHand::Head(GREATEST_EXACT - 1)).await;
    let twice = [note(card(1), "one"), note(card(1), "two")];
    met.push(corrupt(&store, None, card(1), &twice).await);
    let last = written(&store, None, &[card(1)], &[note(card(1), "last")]).await;
    stores.write_by_hand(ByHand::Head(2)).await;
    stores
        .write_by_hand(ByHand::Revision(card(1), u64::from(u32::MAX)))
        .await;
    met.push(corrupt(&store, None, card(1), &[note(card(1), "past")]).await);
    stores.write_by_hand(ByHand::Revision(card(1), 2)).await;
    let read = revision(locked(&store, card(1)).await.as_ref());
    stores
        .write_by_hand(ByHand::NextNumber(main.clone(), u64::from(u32::MAX)))
        .await;
    let made = [created(card(2), &main, u32::MAX)];
    met.push(corrupt(&store, Some(&main), card(2), &made).await);

    assert_eq!(places(&last), [(GREATEST_EXACT, 2)]);
    assert_eq!(met, [true, true, true]);
    assert_eq!(read, Some(2));
    assert_eq!(next_number(&store, &main).await, u32::MAX);
}

/// Returns whether appending `lines`, in a unit that locks `board` where one is given and `card`, is `Corrupt`.
async fn corrupt<S: Store>(
    store: &S,
    board: Option<&BoardId>,
    card: CardId,
    lines: &[Line],
) -> bool {
    let mut unit = sure(store.begin().await, "begin");
    if let Some(board) = board {
        unit = sure(store.lock_board(unit, board).await, "lock_board").0;
    }
    let (unit, _) = sure(store.lock(unit, card).await, "lock");
    let (unit, _) = sure(store.now(unit).await, "now");
    case(store.append(unit, lines).await.err().as_ref()) == Some("Corrupt")
}
