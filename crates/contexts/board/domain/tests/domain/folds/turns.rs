// SPDX-License-Identifier: Apache-2.0
//! The folds of the flow's lines (of the log) about a card: each counts a revision, and changes nothing else of the card.

use std::collections::BTreeSet;

use firstorder_board_domain::Card;
use wire::Sample;
use wire::access::Caller;
use wire::log::Event;

use super::{card, fold, revision};
use crate::fixtures::id;

/// A line of the flow's, `turn.started`, `attempt.lost`, `turn.stopping`, `turn.ended`, `card.handed_on`, `pull.opened`, `pull.merged`, `pull.closed`, `attempt.claimed`, `attempt.started` or `effect.failed`, counts a revision and changes nothing else of the card.
///
/// Scenario: each sample line of the flow's kinds is written by the program itself and folded into the card as it was.
///
/// Expected behavior:
/// - the samples hold each of those kinds;
/// - after each line, the card is as it was, at revision 2.
#[test]
fn a_line_of_the_flows_counts_a_revision_alone() {
    let flows = [
        "turn.started",
        "attempt.lost",
        "turn.stopping",
        "turn.ended",
        "card.handed_on",
        "pull.opened",
        "pull.merged",
        "pull.closed",
        "attempt.claimed",
        "attempt.started",
        "effect.failed",
    ];
    let program = Caller::Platform { actor: id(9) };
    let mut kinds = BTreeSet::new();

    for event in Event::samples() {
        let kind = event.kind();
        if !flows.contains(&kind) {
            continue;
        }

        assert_eq!(
            fold(Some(card()), &program, &event),
            Some(Card {
                revision: revision(2),
                ..card()
            }),
            "{kind}"
        );
        kinds.insert(kind);
    }
    assert_eq!(kinds, BTreeSet::from(flows));
}
