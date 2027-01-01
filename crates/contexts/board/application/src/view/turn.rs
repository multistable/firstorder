// SPDX-License-Identifier: Apache-2.0
//! What a turn is told of the card that it works on: the card's view as the turn reads it, whoever the card names, with their names and their parts, and the number of the card's last line.

use std::num::NonZeroU16;

use access_application::Grants;
use board_ports::{Failure, Fed, Store};
use wire::Refusal;
use wire::access::{Caller, OrganisationId, Turn};
use wire::board::{CardView, Seq, TurnCard};

use super::{people, read_for, viewed};
use crate::commit::Sender;
use crate::failed::{Doing, met};
use crate::judging::Judging;

/// The most lines of a card that one read of the store asks for.
const MOST: u16 = 500;

/// Returns what `turn`, of `organisation`, is told of its own card under `judging`: the card as [`view`](super::view()) answers it to the turn, so that private words are left out by the one rule that leaves them out for a person, and without its people, and without what the turn may do on it, which its kind says; those people, beside it; and the number of the card's last line. It writes nothing.
///
/// # Errors
///
/// Those of [`view`](super::view()), of a card that is named by its id.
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
    // The unit wrote nothing, and is dropped.
    let (_, card, reader) = read_for(store, access, judging, &sender, &named).await?;
    let card = viewed(card, judging, reader)?;
    let through = last_line(store, &card)
        .await
        .map_err(|failure| met(failure, Doing::Reading))?;
    Ok(TurnCard {
        people: people::of_card(&card, judging),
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
