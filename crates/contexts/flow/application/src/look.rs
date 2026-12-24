// SPDX-License-Identifier: Apache-2.0
//! The engine looks at a card before it reads its pulls: which of its links are due a read, and the store's time, in a unit of their own, so that the forge is asked outside any unit.

use board_application::{Card, Read, Store, begin, finish, lines, lock, now};
use flow_domain::{Run, due_a_read, fold};
use landing_application::Read as Reached;
use wire::Time;
use wire::board::{CardId, LinkAdded, LinkKind};

use crate::Failure;

/// The look (at a card): what the engine found of a card before it reads its pulls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Look {
    /// The card's live links of the kind `pull` whose pull is due a read, by what its run holds of each, in the order of their ids.
    pub links: Vec<LinkAdded>,
    /// The store's time as it looked.
    pub at: Time,
}

/// What the beat read of a card's pulls before its advance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    /// The reading of the links that the look found due a read.
    Read(Reached),
    /// The card was not read, and may be read at `until`, the end of the forge's rest, or at once where none: at its look no link of it was due a read, or the beat's reads were spent.
    Unread {
        /// When the card may be read.
        until: Option<Time>,
    },
}

/// Looks at `card` in a unit of its own, which writes nothing: locks it, folds every line of it into its run, and answers its live links of the kind `pull` whose pull is due a read, as [`due_a_read`] says, and the unit's time. A card that the board does not hold, or that holds a line of a newer program's, has none.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store fails.
pub async fn look<B: Store>(board: &B, card: CardId) -> Result<Look, Failure> {
    let unit = begin(board).await.map_err(Failure::Board)?;
    let (unit, read) = lock(board, unit, card).await.map_err(Failure::Board)?;
    let (unit, entries) = lines(board, unit, card).await.map_err(Failure::Board)?;
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    let run = entries.iter().fold(Run::default(), fold);
    let links = match read {
        Some(Read::Card(card)) => due_links(&card, &run).cloned().collect(),
        Some(Read::Newer { kind: _, v: _ }) | None => Vec::new(),
    };
    Ok(Look { links, at })
}

/// Returns the links of `card` that are due a read, by what `run` holds of each one's pull: its live links of the kind `pull`, as [`due_a_read`] says, in the order of their ids.
pub(crate) fn due_links<'a>(card: &'a Card, run: &'a Run) -> impl Iterator<Item = &'a LinkAdded> {
    let pull = LinkKind::pull();
    card.links
        .values()
        .filter(move |link| link.kind == pull && due_a_read(run, &link.link))
}
