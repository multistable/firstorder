// SPDX-License-Identifier: Apache-2.0
//! What a list of cards tells of a card, and is narrowed and ordered by: the card's own fields that a store keeps beside its lines, and the two that no card holds, which line created it and since when it stands in its column.

use wire::board::{ActorId, CardType, Holder, Role, Seq, TagId};
use wire::log::Entry;
use wire::{Open, Time};

use super::evolve;
use crate::card::Card;

/// What a list of cards tells of a card beside its id, its board, its number and its revision, as its lines fold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    /// The number of the line that created it, which orders the cards from the newest: no two cards share one, and none ever changes.
    pub created: Seq,
    /// Its title.
    pub title: String,
    /// Its type. Absent until someone gives it one.
    pub card_type: Option<CardType>,
    /// The role of its column.
    pub role: Open<Role>,
    /// Since when it stands in a column of that role: the time of its last line that gave it another role than it had, or that created it.
    pub since: Time,
    /// Who may act on it.
    pub holder: Open<Holder>,
    /// Who answers for what it asks.
    pub owner: ActorId,
    /// Who asked for it.
    pub reporter: ActorId,
    /// Who answers for its work. Absent until someone is given it.
    pub engineer: Option<ActorId>,
    /// The ids of its tags, in their order.
    pub tags: Vec<TagId>,
}

/// Folds every line of `entries` in order, from no card, as [`replay`](crate::replay) does, and returns the card with what a list tells of it.
#[must_use]
pub fn listed<'a>(entries: impl IntoIterator<Item = &'a Entry>) -> Option<(Card, Listed)> {
    let mut card: Option<Card> = None;
    let mut stands: Option<(Seq, Time)> = None;
    for entry in entries {
        let before = card.as_ref().map(|card| card.role.clone());
        card = evolve(card, entry);
        let after = card.as_ref().map(|card| &card.role);
        if after != before.as_ref() {
            let created = stands.map_or(entry.seq, |(created, _)| created);
            stands = Some((created, entry.at));
        }
    }
    let (card, (created, since)) = card.zip(stands)?;
    let listed = Listed {
        created,
        title: card.title.clone(),
        card_type: card.card_type.clone(),
        role: card.role.clone(),
        since,
        holder: card.holder.clone(),
        owner: card.owner,
        reporter: card.reporter,
        engineer: card.engineer,
        tags: card.tags.keys().cloned().collect(),
    };
    Some((card, listed))
}
