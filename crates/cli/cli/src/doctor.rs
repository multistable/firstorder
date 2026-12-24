// SPDX-License-Identifier: Apache-2.0
//! `doctor --replay`: every card of the board folded from its lines, on one database, and compared with the card as kept.
//!
//! This crate reads the database's address, as `serve` reads it, and refuses what it gets wrong before anything connects. It knows no database: the [`DoctorReplay`] that it is handed replays the log and hands back what it found, and this leaf answers it, or refuses it `drifted` where a card as kept differs from the fold of its lines.

use wire::Envelope;
use wire::board::{CardId, Replayed, drifted};

use crate::commands::DOCTOR_REPLAY;
use crate::database::{self, Database, database};
use crate::describe::describe;
use crate::refused::Refused;
use crate::words::Given;

/// What to do first about a replay that found a card that drifted. No command mends one.
const DRIFTED: &str = "Stop acting on the cards that `details.drifted` names, and report this refusal whole, with the line that ran it.";

/// The part that the program hands `doctor --replay`, which the host fills: it replays the board's log on a database, and writes nothing.
pub trait DoctorReplay {
    /// Folds every card of the board from its lines on the database whose address is `database`, which the program's reader read, compares each fold with the card as kept, and answers what it found: how much it folded, and each card as kept that differs from the fold of its lines, by id, in the order of their ids. It writes nothing.
    ///
    /// # Errors
    ///
    /// Why it did not replay: the database not reached, not of this program's tables yet, or the store's failure, with what to do about it.
    fn replay(&self, database: &str) -> Result<(Replayed, Vec<CardId>), Box<Refused>>;
}

/// Answers `doctor --replay` with what its form read of the words after its own: what the replay found, where no card drifted; the refusal `drifted`, which names each card that did; or the refusal that says why it did not replay. A line whose address is wrong is refused before anything connects.
pub(crate) fn answer(
    doctor: &dyn DoctorReplay,
    named: &dyn Database,
    given: &Given<'_>,
) -> Envelope<Replayed> {
    let command = DOCTOR_REPLAY.line();
    let describe = vec![describe()];
    let address = given.value("--database");
    let replayed = database(address, named).and_then(|database| doctor.replay(&database));
    match replayed {
        Ok((replayed, cards)) => match drifted(replayed, &cards) {
            None => Envelope::answered(&command, replayed, Vec::new()),
            Some(refusal) => Envelope::refused(&command, refusal, DRIFTED, describe),
        },
        Err(refused) => {
            let next = if refused.refusal.retryable() {
                [
                    vec![database::again(&command, DOCTOR_REPLAY.says, address)],
                    describe,
                ]
                .concat()
            } else {
                describe
            };
            Envelope::refused(&command, refused.refusal, &refused.fix, next)
        }
    }
}
