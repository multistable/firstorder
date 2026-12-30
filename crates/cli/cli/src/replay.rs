// SPDX-License-Identifier: Apache-2.0
//! `dev replay`: every card of the board folded from its lines, on one database, and compared with the card as kept.
//!
//! This crate reads the database's address and the login there, as `serve` reads them, and refuses what they get wrong before anything connects. It knows no database: the [`DevReplay`] that it is handed replays the log and hands back what it found, and this leaf answers it, or refuses it `drifted` where a card as kept differs from the fold of its lines.

use wire::Envelope;
use wire::board::{CardId, Replayed, drifted};

use crate::commands::DEV_REPLAY;
use crate::database::{Addresses, DatabaseGiven, answered};
use crate::refused::Refused;
use crate::words::Given;

/// What to do first about a replay that found a card that drifted. No command mends one.
const DRIFTED: &str = "Stop acting on the cards that `details.drifted` names, and report this refusal whole, with the line that ran it.";

/// The part that the program hands `dev replay`, which the host fills: it replays the board's log on a database, and writes nothing.
pub trait DevReplay {
    /// Folds every card of the board from its lines on the database that `database` names, logged in to as it says, compares each fold with the card as kept, and answers what it found: how much it folded, and each card as kept that differs from the fold of its lines, by id, in the order of their ids. It writes nothing.
    ///
    /// # Errors
    ///
    /// Why it did not replay: the database not reached, not of this program's tables yet, or the store's failure, with what to do about it.
    fn replay(&self, database: &DatabaseGiven) -> Result<(Replayed, Vec<CardId>), Box<Refused>>;
}

/// Answers `dev replay` with what its form read of the words after its own: what the replay found, where no card drifted; the refusal `drifted`, which names each card that did; or the refusal that says why it did not replay. A line whose address or login is wrong is refused before anything connects.
pub(crate) fn answer(
    replays: &dyn DevReplay,
    named: &dyn Addresses,
    given: &Given<'_>,
) -> Envelope<Replayed> {
    let replay = |database: &DatabaseGiven| {
        let (replayed, cards) = replays.replay(database)?;
        match drifted(replayed, &cards) {
            None => Ok(replayed),
            Some(refusal) => Err(Refused::of(refusal, DRIFTED)),
        }
    };
    answered(&DEV_REPLAY, named, given, replay, |_| Vec::new())
}
