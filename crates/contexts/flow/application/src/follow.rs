// SPDX-License-Identifier: Apache-2.0
//! The engine follows the log once: each line after its place makes its card due, and the place moves past the last line read.

use std::num::NonZeroU16;

use board_application::{Fed, Store, begin, finish, follow, now};
use flow_domain::LeaseNumber;
use flow_ports::Failure as Flow;
use wire::board::{CardId, Seq};

use crate::Failure;

/// What one following of the log did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Following {
    /// The engine followed `lines` lines (of the log), each of which made its card due where it names one, and its place is past the last of them; `more` where the log held a line past that one when they were read.
    Followed {
        /// How many lines it followed, none where none stood past its place.
        lines: usize,
        /// Whether the log held a line past the last that it followed.
        more: bool,
        /// Each of those lines that is unread, by its number in the log's order, with the card that it names, where it names one. No later follow meets it, since the place is past it.
        unread: Vec<(Seq, Option<CardId>)>,
    },
    /// The lease is no longer the engine's: a later one was claimed. Nothing of the unit was kept.
    Superseded,
}

impl Following {
    /// Returns the unread lines that the follow went past, as [`Following::Followed`] holds them: none where the lease was another's.
    #[must_use]
    pub fn unread(self) -> Vec<(Seq, Option<CardId>)> {
        match self {
            Self::Followed {
                lines: _,
                more: _,
                unread,
            } => unread,
            Self::Superseded => Vec::new(),
        }
    }
}

/// Follows the log once for the engine whose lease is numbered `lease`, in one unit fenced for that lease: reads the engine's place, reads at most `limit` lines after it through the board's feed, makes the card of each line that names one due at the unit's time, whatever the line's kind, one that this program does not know and one that is unread among them, and moves the place past the last line read, one that names no card among them. An unread line so stops its own card alone, whose advance then fails. A unit of no line keeps nothing.
///
/// The unit stays open over the board's read, which runs on another connection: for that read, it holds the fleet's lock, so that no engine claims a lease or follows meanwhile, and the read of at most `limit` lines bounds how long. Run again once it followed some lines, it follows none of them: the place is past them. A card that a line makes due again stays due at the earlier time.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store fails to begin or finish the unit, to read its time, or to read the feed; [`Failure::Flow`] where the flow's store fails, but for a later lease, which answers [`Following::Superseded`]. Nothing of the unit is kept then, but where the connection went while the unit finished, which leaves it unknown whether the unit was kept, as [`Store::finish`] says.
pub async fn follow_once<B, F>(
    board: &B,
    flow: &F,
    lease: LeaseNumber,
    limit: NonZeroU16,
) -> Result<Following, Failure>
where
    B: Store,
    F: flow_ports::Store<Unit = B::Unit>,
{
    let unit = begin(board).await.map_err(Failure::Board)?;
    let unit = match flow.fence(unit, lease).await {
        Ok(unit) => unit,
        Err(Flow::Superseded) => return Ok(Following::Superseded),
        Err(failure) => return Err(Failure::Flow(failure)),
    };
    let (unit, place) = flow.place(unit).await.map_err(Failure::Flow)?;
    let followed = follow(board, place, limit).await.map_err(Failure::Board)?;
    let (cards, through) = owed(&followed.lines);
    let unit = match through {
        Some(through) => {
            let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
            flow.mark_due(unit, &cards, at, through)
                .await
                .map_err(Failure::Flow)?
        }
        None => unit,
    };
    finish(board, unit).await.map_err(Failure::Board)?;
    let last = through.or(place);
    Ok(Following::Followed {
        lines: followed.lines.len(),
        more: followed.head > last,
        unread: unread(&followed.lines),
    })
}

/// Returns the cards that `lines` make due, one for each line that names a card, whatever its kind, and the number of the last line, past which the place moves, whether or not it names a card. None where there is no line.
fn owed(lines: &[Fed]) -> (Vec<CardId>, Option<Seq>) {
    let mut cards = Vec::with_capacity(lines.len());
    let mut through = None;
    for line in lines {
        let (seq, card) = match line {
            Fed::Line(entry) => (entry.seq, entry.spot.map(|spot| spot.card)),
            Fed::Newer {
                seq,
                card,
                kind: _,
                v: _,
            }
            | Fed::Unread { seq, card, kind: _ } => (*seq, *card),
        };
        cards.extend(card);
        through = Some(seq);
    }
    (cards, through)
}

/// Returns each of `lines` that is unread, by its number, with the card that it names, where it names one.
fn unread(lines: &[Fed]) -> Vec<(Seq, Option<CardId>)> {
    lines
        .iter()
        .filter_map(|line| match line {
            Fed::Unread { seq, card, kind: _ } => Some((*seq, *card)),
            Fed::Line(_)
            | Fed::Newer {
                seq: _,
                card: _,
                kind: _,
                v: _,
            } => None,
        })
        .collect()
}

#[cfg(test)]
mod tests;
