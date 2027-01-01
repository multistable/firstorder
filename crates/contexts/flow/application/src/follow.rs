// SPDX-License-Identifier: Apache-2.0
//! The engine follows the log once: each line after its place makes its card due, a line that pauses the organisation or resumes it the cards that this concerns, and the place moves past the last line read.

use std::num::NonZeroU16;

use board_application::{Fed, Store, begin, finish, follow, now};
use flow_domain::LeaseNumber;
use flow_ports::Failure as Flow;
use wire::Time;
use wire::board::{CardId, Seq};

use crate::Failure;

/// The kind of the line that pauses an organisation, as the log writes it.
const PAUSED: &str = "org.paused";

/// The kind of the line that resumes one.
const RESUMED: &str = "org.resumed";

/// What one following of the log did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Following {
    /// The engine followed `lines` lines (of the log), each of which made its card due where it names one, or, where it pauses the organisation or resumes it, the cards that this concerns, and its place is past the last of them; `more` where the log held a line past that one when they were read.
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
/// A line that pauses the organisation, by its kind, whatever its shape and though it is unread, makes due each card that has an attempt, since each has something to stop, and one that resumes it each card whose turn a pause kept back, as [`Store::make_attempted_due`](flow_ports::Store::make_attempted_due) and [`Store::make_resumed_due`](flow_ports::Store::make_resumed_due) say. No other card is due by either.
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
    let owed = owed(&followed.lines);
    let unit = match owed.through {
        Some(through) => {
            let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
            let made = made_due(flow, unit, &owed, at).await;
            let unit = made.map_err(Failure::Flow)?;
            let marked = flow.mark_due(unit, &owed.cards, at, through).await;
            marked.map_err(Failure::Flow)?
        }
        None => unit,
    };
    finish(board, unit).await.map_err(Failure::Board)?;
    let last = owed.through.or(place);
    Ok(Following::Followed {
        lines: followed.lines.len(),
        more: followed.head > last,
        unread: unread(&followed.lines),
    })
}

/// What the lines of one follow make due.
#[derive(Debug, Default, PartialEq, Eq)]
struct Owed {
    /// The card of each line that names one, whatever the line's kind.
    cards: Vec<CardId>,
    /// Whether a line paused the organisation, which makes due each card that has an attempt.
    paused: bool,
    /// Whether a line resumed it, which makes due each card whose turn a pause kept back.
    resumed: bool,
    /// The number of the last line, past which the place moves, whether or not it names a card. None where there is no line.
    through: Option<Seq>,
}

/// Returns what `lines` make due.
fn owed(lines: &[Fed]) -> Owed {
    let mut owed = Owed::default();
    for line in lines {
        let (seq, card, kind) = match line {
            Fed::Line(entry) => (
                entry.seq,
                entry.spot.map(|spot| spot.card),
                entry.event.kind(),
            ),
            Fed::Newer {
                seq,
                card,
                kind,
                v: _,
            }
            | Fed::Unread { seq, card, kind } => (*seq, *card, kind.as_str()),
        };
        owed.cards.extend(card);
        owed.paused |= kind == PAUSED;
        owed.resumed |= kind == RESUMED;
        owed.through = Some(seq);
    }
    owed
}

/// Makes due in `unit`, at its time `at`, the cards that a pause or a resume among the lines followed concerns, as `owed` says.
///
/// # Errors
///
/// The store's failure.
async fn made_due<F: flow_ports::Store>(
    flow: &F,
    mut unit: F::Unit,
    owed: &Owed,
    at: Time,
) -> Result<F::Unit, Flow> {
    if owed.paused {
        unit = flow.make_attempted_due(unit, at).await?;
    }
    if owed.resumed {
        unit = flow.make_resumed_due(unit, at).await?;
    }
    Ok(unit)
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
