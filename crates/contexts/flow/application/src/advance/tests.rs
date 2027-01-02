// SPDX-License-Identifier: Apache-2.0
//! The answer that the advance gives for what the card's lock read, and the tags that it says hold the card's turns. The whole advance of a card that holds a newer program's line, its due time and its unit, and of one that a tag holds, is the host's engine tests'.

use std::collections::BTreeMap;
use std::num::NonZeroU16;

use board_application::{Acceptance, Declared, Read};
use wire::board::{CardId, TagAdded, TagId};
use wire::policy::{Hold, Stops};

use super::filling::{barring_the_yes, turns_held_by, turns_stopped_by};
use super::{Advanced, Locked, locked};
use crate::Failure;

/// Returns the card whose id is numbered `n`.
fn card(n: u8) -> CardId {
    CardId::numbered(n.into())
}

/// A card that holds a line of a newer program's is left alone, answered with the line's kind and shape; a card that the board does not hold is the advance's error.
///
/// Scenario: the lock of card 1 reads a line of the kind `card.newer` in the shape 2; the lock of card 2 reads no card.
///
/// Expected behavior:
/// - card 1 is answered as newer, with the kind `card.newer` and the shape 2;
/// - card 2 fails, naming the card.
#[test]
fn a_card_of_a_newer_line_is_left_alone_and_one_that_the_board_does_not_hold_is_an_error() {
    let v = NonZeroU16::new(2).unwrap();
    let newer = Read::Newer {
        board: "main".parse().unwrap(),
        kind: "card.newer".to_owned(),
        v,
    };

    let left = locked(Some(newer), card(1));
    let missing = locked(None, card(2));

    assert_eq!(
        left,
        Ok(Locked::Left(Advanced::Newer {
            kind: "card.newer".to_owned(),
            v
        }))
    );
    assert_eq!(missing, Err(Failure::NoSuchCard(card(2))));
}

/// Returns the tag `id` as it was added to a card once the policy declared it.
fn added(id: &str) -> (TagId, TagAdded) {
    let tag: TagId = id.parse().unwrap();
    let added = TagAdded {
        tag: tag.clone(),
        plain: false,
        reason: None,
    };
    (tag, added)
}

/// Returns the tag `id` as it was added to a card while the policy declared none of that id.
fn added_plain(id: &str) -> (TagId, TagAdded) {
    let (tag, added) = added(id);
    let plain = TagAdded {
        plain: true,
        ..added
    };
    (tag, plain)
}

/// Returns the tag `id` as the policy declares it, with a hold that stops `stops`, or none.
fn declared(id: &str, stops: Option<Stops>) -> (TagId, Declared) {
    let tag = Declared {
        group: None,
        setters: vec![],
        route: None,
        card_type: None,
        acceptance: None,
        hold: stops.map(|what| Hold { what }),
        runner: None,
        requires: vec![],
    };
    (id.parse().unwrap(), tag)
}

/// Of the tags on a card, those alone hold its turns that are in effect and whose hold stops turns, and each is told by its own id.
///
/// Scenario: a card carries six tags: `area-log`, which holds nothing; `frozen`, whose hold stops landing; `looked-at`, whose hold stops writes; `paused` and `zeal`, whose holds stop turns; and `spent`, whose hold stops turns too, but which was plain when it was added. The policy declares each, and `waiting`, whose hold stops turns, and which the card does not carry. The same card is read without `paused` and `zeal`.
///
/// Expected behavior:
/// - the card's turns are held by `paused` and `zeal`, in that order;
/// - without the two, nothing holds them;
/// - the tags of the policy that hold a card's turns, on this card or not, are `paused`, `spent`, `waiting` and `zeal`.
#[test]
fn a_cards_turns_are_held_by_the_tags_in_effect_whose_hold_stops_turns() {
    let policy = BTreeMap::from([
        declared("area-log", None),
        declared("frozen", Some(Stops::Landing)),
        declared("looked-at", Some(Stops::Writes)),
        declared("paused", Some(Stops::Turns)),
        declared("spent", Some(Stops::Turns)),
        declared("waiting", Some(Stops::Turns)),
        declared("zeal", Some(Stops::Turns)),
    ]);
    let others = BTreeMap::from([
        added("area-log"),
        added("frozen"),
        added("looked-at"),
        added_plain("spent"),
    ]);
    let mut card = others.clone();
    card.extend([added("zeal"), added("paused")]);

    let ids = |ids: &[&str]| -> Vec<TagId> { ids.iter().map(|id| id.parse().unwrap()).collect() };
    assert_eq!(turns_held_by(&card, &policy), ids(&["paused", "zeal"]));
    assert_eq!(turns_held_by(&others, &policy), vec![]);
    assert_eq!(
        turns_stopped_by(&policy),
        ids(&["paused", "spent", "waiting", "zeal"])
    );
}

/// The policy's tags that say that nobody accepts a card are those that it declares so, whatever card carries them, and no tag that lets somebody accept one or says nothing of it.
///
/// Scenario: a policy declares `area-log`, which says nothing of a yes; `frozen` and `shut`, by which nobody accepts a card; and `night`, by which the creator of a card accepts it where they are one of none.
///
/// Expected behavior:
/// - the tags that bar a yes are `frozen` and `shut`, in that order.
#[test]
fn the_tags_that_bar_a_yes_are_those_by_which_nobody_accepts() {
    let accepts = |id, by| {
        let (tag, says) = declared(id, None);
        let says = Declared {
            acceptance: Some(by),
            ..says
        };
        (tag, says)
    };
    let policy = BTreeMap::from([
        declared("area-log", None),
        accepts("shut", Acceptance::Nobody),
        accepts("night", Acceptance::Creator(vec![])),
        accepts("frozen", Acceptance::Nobody),
    ]);

    let barring: Vec<String> = barring_the_yes(&policy)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(barring, ["frozen", "shut"]);
}
