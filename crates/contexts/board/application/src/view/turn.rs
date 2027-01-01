// SPDX-License-Identifier: Apache-2.0
//! What a turn is told of the card that it works on: the card's view as the turn reads it, whoever the card names, with their names and their parts, and the number of the card's last line.

use std::collections::BTreeMap;
use std::iter::once;
use std::num::NonZeroU16;

use access_application::Grants;
use board_ports::{Failure, Fed, Store};
use wire::access::{Caller, OrganisationId, Turn};
use wire::board::{ActorId, CardView, Holder, OnCard, Part, Seq, TurnCard};
use wire::{Open, Refusal};

use super::view;
use crate::commit::Sender;
use crate::failed::{Doing, met};
use crate::judging::Judging;

/// The most lines of a card that one read of the store asks for.
const MOST: u16 = 500;

/// Returns what `turn`, of `organisation`, is told of its own card under `judging`: the card as [`view`] answers it to the turn, so that private words are left out by the one rule that leaves them out for a person; whoever that view names; and the number of the card's last line. It writes nothing.
///
/// # Errors
///
/// Those of [`view`], of a card that is named by its id.
pub async fn turn_card<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    organisation: &OrganisationId,
    turn: Turn,
) -> Result<TurnCard, Box<Refusal>> {
    let named = turn.card.to_string();
    let caller = Caller::Turn(turn);
    let sender = Sender {
        organisation,
        caller: &caller,
    };
    let card = view(store, access, judging, &sender, &named).await?;
    let through = last_line(store, &card)
        .await
        .map_err(|failure| met(failure, Doing::Reading))?;
    Ok(TurnCard {
        people: people(&card, judging),
        card,
        through,
    })
}

/// Returns the number of the last of the lines that `card` was folded from. They are the first of the card's, as many as its revision says, whatever the log gained since: a line is never taken out, and a later one stands after them.
///
/// # Errors
///
/// The store's failure, and [`Failure::Corrupt`] where it no longer gives that many lines that read.
async fn last_line<S: Store>(store: &S, card: &CardView) -> Result<Seq, Failure> {
    let missing = || {
        Failure::Corrupt(format!(
            "The card `{}` was folded from {} lines, and the store does not give them.",
            card.id, card.revision
        ))
    };
    let mut left = card.revision.get();
    let mut last = None;
    while let Some(most) = NonZeroU16::new(u16::try_from(left).map_or(MOST, |few| few.min(MOST))) {
        let mut lines = store.page(last, Some(card.id), most).await?;
        left = left.saturating_sub(u32::try_from(lines.len()).unwrap_or(left));
        last = match lines.pop().map(|paged| paged.line) {
            Some(Fed::Line(entry)) => Some(entry.seq),
            Some(
                Fed::Newer {
                    seq: _,
                    card: _,
                    kind: _,
                    v: _,
                }
                | Fed::Unread {
                    seq: _,
                    card: _,
                    kind: _,
                },
            )
            | None => return Err(missing()),
        };
    }
    last.ok_or_else(missing)
}

/// Returns whoever `card` names by their actor, each once and in the order of their ids, with the name that the policy of `judging` gives them, and nothing else that it says of them, and their parts on the card.
fn people(card: &CardView, judging: &Judging) -> Vec<OnCard> {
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
