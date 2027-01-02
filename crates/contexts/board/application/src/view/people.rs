// SPDX-License-Identifier: Apache-2.0
//! Whom an answer names: whoever a card's view, or a page of the feed, shows by their actor, each once, with the name that the policy gives them and never their address. Each list is made from the answer as its reader is shown it, and from the actors in it alone, never from a text.

use std::collections::{BTreeMap, BTreeSet};
use std::iter::once;

use wire::Open;
use wire::board::{ActorId, CardView, Holder, NamedActor, OnCard, Part};
use wire::log::FeedItem;

use crate::judging::Judging;

/// Returns whoever did what one of `items` says and has a name by the policy of `judging`, each once and in the order of their ids.
pub(super) fn of_page(items: &[FeedItem], judging: &Judging) -> Vec<NamedActor> {
    let acted: BTreeSet<ActorId> = items.iter().filter_map(FeedItem::actor).collect();
    acted
        .into_iter()
        .filter_map(|actor| {
            let name = judging.names.get(&actor)?.clone();
            Some(NamedActor { actor, name })
        })
        .collect()
}

/// Returns whoever `card` names by their actor, each once and in the order of their ids, with the name that the policy of `judging` gives them, and nothing else that it says of them, and their parts on the card.
pub(super) fn of_card(card: &CardView, judging: &Judging) -> Vec<OnCard> {
    let wrote = card.comments.iter().map(|comment| comment.author);
    let asked = card
        .asks
        .iter()
        .flat_map(|ask| once(ask.asker).chain(ask.settled_by));
    let consulted = card.consults.iter().map(|consult| consult.asker);
    let set = card.checks.iter().map(|check| check.setter);
    let paused = card.paused.iter().flat_map(|paused| {
        let also = paused.also.iter().map(|pause| pause.by);
        once(paused.by).chain(also)
    });
    let closed = card.closed.iter().filter_map(|closed| closed.by);
    let mut named: BTreeMap<ActorId, Vec<Open<Part>>> = wrote
        .chain(asked)
        .chain(consulted)
        .chain(set)
        .chain(paused)
        .chain(closed)
        .map(|actor| (actor, Vec::new()))
        .collect();
    for (actor, part) in [
        (Some(card.reporter), Part::Reporter),
        (card.engineer, Part::Engineer),
        (card.owner, Part::Owner),
        (Some(card.creator), Part::Creator),
        (held_by(&card.holder), Part::Holder),
    ] {
        if let Some(actor) = actor {
            named.entry(actor).or_default().push(part.into());
        }
    }
    named
        .into_iter()
        .map(|(actor, parts)| OnCard {
            actor,
            name: judging.names.get(&actor).cloned(),
            parts,
        })
        .collect()
}

/// Returns the person who is `holder`, where a person holds the card.
const fn held_by(holder: &Open<Holder>) -> Option<ActorId> {
    match holder {
        Open::Known(Holder::Person { actor }) => Some(*actor),
        Open::Known(Holder::Program | Holder::NoOne) | Open::Unknown(_) => None,
    }
}
