// SPDX-License-Identifier: Apache-2.0
//! The readers' side of the store: what no line (of the log) says of a card, for whoever asks why it waits, and the organisation's pause with what it has yet to stop, for whoever asks how the organisation stands, in a unit of the board's store.

use std::future::Future;

use flow_domain::{Pause, Unlogged};
use wire::board::CardId;

use crate::Failure;

/// A pause (of an organisation) that stands, and how many attempts it has yet to stop.
type Stopping = (Pause, u64);

/// The flow's store of one organisation, as a reader of its cards, or of how it stands, asks it: it reads what the store (of the flow) alone knows, and writes nothing. It keeps and reads no other organisation's.
///
/// Its caller reads in a unit of the board's store of the same organisation, which this store names as its own [`Readers::Unit`], as [`Store`](crate::Store) does. A call of a unit that is not bound to the store's organisation, bound to another or to none, fails with [`Failure::Misused`] of [`NOT_THE_ATTEMPTS_ORGANISATIONS`](crate::NOT_THE_ATTEMPTS_ORGANISATIONS), before anything else is asked of the unit.
///
/// It takes no lock and waits for none, so a call may come anywhere in a unit. What it reads is of one moment with what else the unit reads where the unit is one that reads a single moment.
pub trait Readers: Send + Sync {
    /// A unit of the store, which is the board's store's own.
    type Unit: Send;

    /// Returns what the store alone knows of `card`: its attempts that are kept; of the last of them, by its turn, when it was offered, when its claim lapsed, where it did, what its turn host reported, as far as [`TurnHosts::keep_report`](crate::TurnHosts::keep_report) counts that as heard, and its pool, or, where none is kept, the organisation's first pool made; since when the organisation is paused, and by which line (of the log); since when the program's step of the card has failed; and when the engine's lease runs out. Of a card of which nothing is kept, what the organisation and the fleet say stands alone. It reads the card's id as it is given, and does not say whether there is such a card.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] of a unit that is not the store's organisation's; [`Failure::Corrupt`] where a row does not read, or the fleet's is missing; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn unlogged(
        &self,
        unit: Self::Unit,
        card: CardId,
    ) -> impl Future<Output = Result<(Self::Unit, Unlogged), Failure>> + Send;

    /// Returns the pause that stands, with what it has yet to stop: how many attempts of the organisation, of whichever card, a pool claimed and the store still keeps, since none is known to be gone. One whose claim lapsed is among them, and an offer that no pool claimed is not. None where the organisation is not paused.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] of a unit that is not the store's organisation's; [`Failure::Corrupt`] where the organisation's row does not read, or holds a part of a pause; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn standing(
        &self,
        unit: Self::Unit,
    ) -> impl Future<Output = Result<(Self::Unit, Option<Stopping>), Failure>> + Send;
}
