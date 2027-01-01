// SPDX-License-Identifier: Apache-2.0
//! `dev replay`: every card of every organisation folded from its lines, on one database, and compared with the card as kept, and each organisation's log held to its chain.
//!
//! This crate reads the database's address and the login there, as `serve` reads them, and refuses what they get wrong before anything connects. It knows no database: the [`DevReplay`] that it is handed replays each log and hands back what it found, and this leaf answers it, or refuses it, where a card as kept differs from the fold of its lines, a log's chain is broken or a line does not read.

use wire::Envelope;
use wire::board::{ReplayFound, Replayed};

use crate::commands::DEV_REPLAY;
use crate::database::{Addresses, DatabaseGiven, answered};
use crate::refused::Refused;
use crate::words::Given;

/// What to do first about a replay that found a card that drifted, a log whose chain is broken, or a line that does not read. No command mends any of them. Which cards a broken chain leaves in doubt nobody can say, so it is every card of its organisation.
const FOUND: &str = "Stop acting on the cards that `details` names, and on every card of each organisation that it names under `broken`, and report this refusal whole, with the line that ran it.";

/// The part that the program hands `dev replay`, which the host fills: it replays the log of every organisation on a database, and writes nothing.
pub trait DevReplay {
    /// Folds every card of every organisation from its lines on the database that `database` names, logged in to as it says, compares each fold with the card as kept, holds each organisation's log to its chain, and answers what it found: how much it read, each card as kept that differs from the fold of its lines, each log whose chain is broken, and each line that does not read. It writes nothing.
    ///
    /// # Errors
    ///
    /// Why it did not replay all of it: the database not reached, not of this program's tables yet, or holding no organisation, or the store's failure, with what to do about it.
    fn replay(&self, database: &DatabaseGiven) -> Result<ReplayFound, Box<Refused>>;
}

/// Answers `dev replay` with what its form read of the words after its own: the replay's counts, where no card drifted, every chain held and every line read; the refusal that names each card that drifted, each log whose chain is broken and each line that does not read; or the refusal that says why it did not replay. A line whose address or login is wrong is refused before anything connects.
pub(crate) fn answer(
    replays: &dyn DevReplay,
    named: &dyn Addresses,
    given: &Given<'_>,
) -> Envelope<Replayed> {
    let replay = |database: &DatabaseGiven| {
        let found = replays.replay(database)?;
        match found.refusal() {
            None => Ok(found.replayed),
            Some(refusal) => Err(Refused::of(refusal, FOUND)),
        }
    };
    answered(&DEV_REPLAY, named, given, replay, |_| Vec::new())
}
