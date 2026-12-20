// SPDX-License-Identifier: Apache-2.0
//! The clause of the log as the source of each card: what `append` returned is what the log holds, each card reads as the fold of its lines, and a replay finds a card as kept that differs from its fold.

use std::collections::BTreeSet;

use wire::Sample;
use wire::board::CardId;
use wire::log::{Entry, Event};

use crate::suite::given::{
    board, card, created, fed, followed, kept_policy, line, policy, read, sure, written,
};
use crate::suite::{ByHand, Stores};
use crate::{Line, Read, Replayed, Store};

/// The log holds each line as `append` returned it, each card reads as the fold of the lines that `append` returned for it, and a replay finds no drift until a card as kept is moved off its lines.
///
/// Scenario: the cards 1, 2 and 3 are created. Each sample of the published language's lines, but a card's creation, is written on the three cards in turn, in units of one, two and three lines in turn. The log is followed whole, each card is read, and the log is replayed; then the revision that the store keeps of the card 1 is moved by hand, and the log is replayed again.
///
/// Expected behavior:
/// - the samples give more than thirty lines, so that each card holds many kinds;
/// - the follower reads each line that `append` returned, whole and in its order;
/// - each card reads as the fold of the lines that `append` returned for it;
/// - the replay folds three cards, none newer, reads every line, and finds no drift;
/// - after the revision is moved, the replay finds the card 1 drifted, and it alone.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn the_log_holds_what_append_returned_and_rebuilds_each_card<S: Stores>(stores: &S) {
    let store = stores.store();
    let main = board("main");
    kept_policy(&store, &policy(&["main"])).await;
    let cards = [card(1), card(2), card(3)];
    let made: Vec<_> = cards
        .iter()
        .zip(1..)
        .map(|(each, number)| created(*each, &main, number))
        .collect();
    let mut entries = written(&store, Some(&main), &cards, &made).await;
    let lines: Vec<Line> = Event::samples()
        .into_iter()
        .filter(|event| !creates(event))
        .zip(cards.iter().cycle())
        .map(|(event, each)| line(*each, event))
        .collect();
    let mut rest = lines.as_slice();
    for size in [1, 2, 3].into_iter().cycle() {
        if rest.is_empty() {
            break;
        }
        let (unit, after) = rest.split_at(size.min(rest.len()));
        let named: BTreeSet<CardId> = unit.iter().map(|line| line.card).collect();
        let named: Vec<CardId> = named.into_iter().collect();
        entries.extend(written(&store, None, &named, unit).await);
        rest = after;
    }
    let log = followed(&store).await;
    let mut reads = Vec::new();
    for each in cards {
        reads.push((each, read(&store, each).await, fold(&entries, each)));
    }
    let replayed = sure(store.replay().await, "replay");
    stores.write_by_hand(ByHand::Revision(card(1), 1000)).await;
    let moved = sure(store.replay().await, "replay");

    assert!(lines.len() > 30, "{} lines", lines.len());
    assert_eq!(log, fed(&entries));
    for (each, read, fold) in reads {
        assert!(fold.is_some(), "{each}: no card");
        assert_eq!(read, fold, "{each}");
    }
    let lines = u64::try_from(entries.len()).unwrap_or(u64::MAX);
    assert_eq!(
        replayed,
        Replayed {
            cards: 3,
            newer: 0,
            lines,
            drifted: Vec::new()
        }
    );
    assert_eq!(
        moved,
        Replayed {
            cards: 3,
            newer: 0,
            lines,
            drifted: vec![card(1)]
        }
    );
}

/// Returns whether `event` creates a card.
const fn creates(event: &Event) -> bool {
    if let Event::CardCreated(_) = event {
        return true;
    }
    false
}

/// Returns the card `each` as the domain folds the lines of `entries` that are about it.
fn fold(entries: &[Entry], each: CardId) -> Option<Read> {
    let about = entries
        .iter()
        .filter(|entry| entry.spot.is_some_and(|spot| spot.card == each));
    board_domain::replay(about).map(|card| Read::Card(Box::new(card)))
}
