// SPDX-License-Identifier: Apache-2.0
//! Whom an ask waits for: the one home of the answer, which is neither who may answer the ask, as the guard judges, nor who may read it, as [`Card::addresses`] says.

use std::collections::BTreeSet;

use wire::Open;
use wire::board::{ActorId, Addressee, Holder, Seq};
use wire::log::{Entry, Event};

use crate::card::{Ask, Card};

/// An ask of a card that waits for an answer, as the card's lines fold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitingAsk {
    /// The number of the line that put it.
    pub line: Seq,
    /// Whom it waits for, each once, in the order of their ids. Empty where it waits for nobody.
    pub whom: BTreeSet<ActorId>,
}

/// Returns whom `ask`, an ask of `card`, waits for: nobody once it is settled; the card's reporter or its engineer, where it is for that person, and nobody where the card has none; and where it is for everyone, whoever has a part in the card, its owner, its engineer, its reporter and the person who holds it, and nobody else, though whoever reads the card may read the ask. One for the reporters of the cards closed as its duplicates, whom the card alone does not name, waits for nobody, and neither does one for an addressee that this program does not know.
#[must_use]
pub fn waits_for(card: &Card, ask: &Ask) -> BTreeSet<ActorId> {
    if ask.settled.is_some() {
        return BTreeSet::new();
    }
    match &ask.put.to {
        Open::Known(Addressee::Everyone) => {
            let holder = match &card.holder {
                Open::Known(Holder::Person { actor }) => Some(*actor),
                Open::Known(Holder::Program | Holder::NoOne) | Open::Unknown(_) => None,
            };
            [card.owner, card.reporter]
                .into_iter()
                .chain(card.engineer)
                .chain(holder)
                .collect()
        }
        Open::Known(Addressee::Reporter) => BTreeSet::from([card.reporter]),
        Open::Known(Addressee::Engineer) => card.engineer.into_iter().collect(),
        Open::Known(Addressee::DuplicateReporters) | Open::Unknown(_) => BTreeSet::new(),
    }
}

/// Returns each ask of `card` that is not settled, in the order of the lines of `entries`, the card's own, that put them, with whom it waits for.
#[must_use]
pub fn waiting<'a>(card: &Card, entries: impl IntoIterator<Item = &'a Entry>) -> Vec<WaitingAsk> {
    let mut waiting = Vec::new();
    for entry in entries {
        if let Event::AskPut(put) = &entry.event
            && let Some(ask) = card.asks.get(&put.ask)
            && ask.settled.is_none()
        {
            waiting.push(WaitingAsk {
                line: entry.seq,
                whom: waits_for(card, ask),
            });
        }
    }
    waiting
}
