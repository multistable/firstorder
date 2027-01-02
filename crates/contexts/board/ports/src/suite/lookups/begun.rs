// SPDX-License-Identifier: Apache-2.0
//! The clause of whether a turn was ever begun, as an organisation's own log says it.

use std::num::NonZeroU16;

use crate::Store;
use crate::suite::given::{
    OTHER, board, card, created, kept_policy, organisation, policy, sure, written,
};
use crate::suite::{ByHand, Stores};

/// A turn was begun where the organisation's own log holds the start of one: not before, and not for what another organisation's log holds.
///
/// Scenario: on one database, the store's organisation and `beta` each keep a policy of the board `main`, and each creates the card 1 on it. Each is asked, in a unit of its own, whether a turn was begun. Then a line of the kind `turn.started` is kept by hand on the card 1 of the store's own, as an engine keeps one, and each is asked again.
///
/// Expected behavior:
/// - before the start, neither had a turn begun, though each log holds a line;
/// - after it, the store's own had, and `beta` still had none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_turn_was_begun_where_its_organisations_log_holds_a_start<S: Stores>(stores: &S) {
    let (ours, theirs) = (stores.store(), stores.store_of(&organisation(OTHER)));
    let main = board("main");
    for store in [&ours, &theirs] {
        kept_policy(store, &policy(&["main"])).await;
        let made = [created(card(1), &main, 1)];
        written(store, Some(&main), &[card(1)], &made).await;
    }

    let before = [begun(&ours).await, begun(&theirs).await];
    stores
        .write_by_hand(ByHand::Line {
            card: Some(card(1)),
            kind: "turn.started".to_owned(),
            v: NonZeroU16::MIN,
        })
        .await;
    let after = [begun(&ours).await, begun(&theirs).await];

    assert_eq!((before, after), ([false, false], [true, false]));
}

/// Returns whether `store`'s log holds the start of a turn, read in a unit that is then dropped.
async fn begun<S: Store>(store: &S) -> bool {
    let unit = sure(store.begin().await, "begin");
    sure(store.turn_begun(unit).await, "turn_begun").1
}
