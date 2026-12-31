// SPDX-License-Identifier: Apache-2.0
//! The clauses of the log as the source of each card: what `append` returned is what the log holds, each card reads as the fold of its lines, and a replay folds every card that the log holds and finds each card as kept that differs from its fold, or that the store lost.

use std::collections::BTreeSet;
use std::num::NonZeroU16;

use wire::Sample;
use wire::board::CardId;
use wire::log::{Entry, Event};

use crate::suite::given::{
    board, card, created, fed, followed, kept_policy, line, policy, read, sure, written,
};
use crate::suite::{ByHand, Stores};
use crate::{Line, Read, Replay, Store};

/// The log holds each line as `append` returned it, each card reads as the fold of the lines that `append` returned for it, and a replay finds no drift until a card as kept is moved off its lines, in its revision, its board or its number.
///
/// Scenario: a policy keeps the boards `main` and `other`, and the cards 1, 2 and 3 are created on `main`. Each sample of the published language's lines, but a card's creation, is written on the three cards in turn, in units of one, two and three lines in turn. The log is followed whole, each card is read, and the log is replayed; then, by hand, the revision that the store keeps of the card 1 is moved, the card 2 is moved to `other`, and the card 3 to the number 1000, and the log is replayed again.
///
/// Expected behavior:
/// - the samples give more than thirty lines, so that each card holds many kinds;
/// - the follower reads each line that `append` returned, whole and in its order;
/// - each card reads as the fold of the lines that `append` returned for it;
/// - the replay folds three cards, none newer, reads every line, and finds no drift;
/// - after the moves, the replay finds the cards 1, 2 and 3 drifted, each for its own move.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn the_log_holds_what_append_returned_and_rebuilds_each_card<S: Stores>(stores: &S) {
    let store = stores.store();
    let main = board("main");
    kept_policy(&store, &policy(&["main", "other"])).await;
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
        let named: BTreeSet<CardId> = unit.iter().filter_map(|line| line.card).collect();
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
    stores
        .write_by_hand(ByHand::Board(card(2), board("other")))
        .await;
    stores.write_by_hand(ByHand::Number(card(3), 1000)).await;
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
        Replay {
            cards: 3,
            newer: 0,
            lines,
            drifted: Vec::new(),
            unread: Vec::new(),
        }
    );
    assert_eq!(
        moved,
        Replay {
            cards: 3,
            newer: 0,
            lines,
            drifted: vec![card(1), card(2), card(3)],
            unread: Vec::new(),
        }
    );
}

/// A replay folds every card that the log holds lines of, and finds one whose row the store lost, its lines left, as drifted, in the order of the cards' ids; a card that holds a newer program's line is drifted too where its row is lost.
///
/// Scenario: a policy keeps the board `main`, and the cards 1, 2, 3 and 4 are created on it, a line each. By hand, what the store keeps of the card 2 is lost, its lines left; the revision that it keeps of the card 3 is moved; and the card 4 is given a line of a kind that this program does not know, and then what the store keeps of it is lost. The log is replayed.
///
/// Expected behavior:
/// - the replay folds the cards 1, 2 and 3, counts the card 4 as newer, and reads the five lines;
/// - it finds the cards 2, 3 and 4 drifted, in that order.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_replay_folds_every_card_that_the_log_holds_and_finds_one_whose_row_is_gone<
    S: Stores,
>(
    stores: &S,
) {
    let store = stores.store();
    let main = board("main");
    kept_policy(&store, &policy(&["main"])).await;
    let cards = [card(1), card(2), card(3), card(4)];
    let made: Vec<_> = cards
        .iter()
        .zip(1..)
        .map(|(each, number)| created(*each, &main, number))
        .collect();
    written(&store, Some(&main), &cards, &made).await;
    stores.write_by_hand(ByHand::Unkept(card(2))).await;
    stores.write_by_hand(ByHand::Revision(card(3), 1000)).await;
    stores
        .write_by_hand(ByHand::Line {
            card: Some(card(4)),
            kind: "card.unknown".to_owned(),
            v: NonZeroU16::MIN,
        })
        .await;
    stores.write_by_hand(ByHand::Unkept(card(4))).await;

    let replayed = sure(store.replay().await, "replay");

    assert_eq!(
        replayed,
        Replay {
            cards: 3,
            newer: 1,
            lines: 5,
            drifted: vec![card(2), card(3), card(4)],
            unread: Vec::new(),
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
