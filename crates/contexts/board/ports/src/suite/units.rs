// SPDX-License-Identifier: Apache-2.0
//! The clauses of a unit's whole: what one that is dropped or fails leaves, and how `lock` reads a line that a newer program wrote.

use std::num::NonZeroU16;

use crate::suite::given::{
    board, card, case, created, kept_policy, locked, next_number, note, policy, sure, written,
};
use crate::suite::{ByHand, Stores};
use crate::{Read, Store};

/// A unit dropped before `finish`, or one that met a failure, writes nothing: no policy, board, card, line, number or head.
///
/// Scenario: a unit keeps a policy of the board `main` and is dropped; another keeps it and finishes. A unit creates a card and is dropped; another creates it, then locks a second card after the time, and is dropped with the failure that it meets. A last unit creates the card.
///
/// Expected behavior:
/// - after the first drop, the store keeps no policy, and `lock_board` of `main` is `Corrupt`;
/// - the policy then kept is numbered 1;
/// - after the second drop and after the failure, the card is not there, and `main`'s next number is still 1;
/// - the misordered lock is `Misused`;
/// - the last unit's line takes the `seq` 1 and the revision 1.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_unit_dropped_or_failed_writes_nothing<S: Stores>(stores: &S) {
    let store = stores.store();
    let main = board("main");
    let files = policy(&["main"]);
    let unit = sure(store.begin().await, "begin");
    drop(sure(store.keep_policy(unit, &files).await, "keep_policy"));
    let unit = sure(store.begin().await, "begin");
    assert_eq!(sure(store.policy(unit).await, "policy").1, None);
    let unit = sure(store.begin().await, "begin");
    let unkept = store.lock_board(unit, &main).await.err();
    assert_eq!(case(unkept.as_ref()), Some("Corrupt"), "{unkept:?}");
    assert_eq!(kept_policy(&store, &files).await, 1);

    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock_board(unit, &main).await, "lock_board");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let (unit, _) = sure(store.now(unit).await, "now");
    drop(sure(
        store.append(unit, &[created(card(1), &main, 1)]).await,
        "append",
    ));
    assert!(locked(&store, card(1)).await.is_none());
    assert_eq!(next_number(&store, &main).await, 1);

    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock_board(unit, &main).await, "lock_board");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let (unit, _) = sure(store.now(unit).await, "now");
    let (unit, _) = sure(
        store.append(unit, &[created(card(1), &main, 1)]).await,
        "append",
    );
    let misused = store.lock(unit, card(2)).await.err();
    assert_eq!(case(misused.as_ref()), Some("Misused"), "{misused:?}");
    assert!(locked(&store, card(1)).await.is_none());
    assert_eq!(next_number(&store, &main).await, 1);

    let entries = written(
        &store,
        Some(&main),
        &[card(1)],
        &[created(card(1), &main, 1)],
    )
    .await;
    assert_eq!(super::given::places(&entries), [(1, 1)]);
}

/// `lock` reads a card that holds a line of a kind, or of a shape of its kind, that this program does not know as the first such line, and the lines before it fold as ever.
///
/// Scenario: three cards are created and noted; a line of the kind `card.unknown` in its first shape is written by hand on the first card, and one of `note.added` in its second shape on the second; each card is locked.
///
/// Expected behavior:
/// - the first reads as `Newer` with the kind `card.unknown` and the shape 1;
/// - the second reads as `Newer` with the kind `note.added` and the shape 2;
/// - a third card, with no such line, reads as a card of revision 2.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_line_that_a_newer_program_wrote_is_read_by_lock_as_newer<S: Stores>(stores: &S) {
    let store = stores.store();
    let main = board("main");
    kept_policy(&store, &policy(&["main"])).await;
    let cards = [card(1), card(2), card(3)];
    let lines: Vec<_> = cards
        .iter()
        .zip(1..)
        .flat_map(|(each, number)| [created(*each, &main, number), note(*each, "noted")])
        .collect();
    written(&store, Some(&main), &cards, &lines).await;
    let second = NonZeroU16::MIN.saturating_add(1);
    stores
        .write_by_hand(ByHand::Line {
            card: card(1),
            kind: "card.unknown".to_owned(),
            v: NonZeroU16::MIN,
        })
        .await;
    stores
        .write_by_hand(ByHand::Line {
            card: card(2),
            kind: "note.added".to_owned(),
            v: second,
        })
        .await;

    assert_eq!(
        locked(&store, card(1)).await,
        Some(Read::Newer {
            kind: "card.unknown".to_owned(),
            v: NonZeroU16::MIN
        })
    );
    assert_eq!(
        locked(&store, card(2)).await,
        Some(Read::Newer {
            kind: "note.added".to_owned(),
            v: second
        })
    );
    assert_eq!(
        super::given::revision(locked(&store, card(3)).await.as_ref()),
        Some(2)
    );
}
