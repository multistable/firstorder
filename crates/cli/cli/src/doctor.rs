// SPDX-License-Identifier: Apache-2.0
//! `doctor --replay`: every card of the board folded from its lines, on one database, and compared with the card as kept.
//!
//! This crate reads the command's words and the database's address, as `serve` reads them, and refuses what they get wrong before anything connects. It knows no database: the [`DoctorReplay`] that it is handed replays the log and hands back what it found, and this leaf answers it, or refuses it `drifted` where a card as kept differs from the fold of its lines.

use std::collections::BTreeMap;
use std::ffi::OsString;

use wire::board::{CardId, Replayed, drifted};
use wire::{Code, Envelope, NextAction, Param, Refusal};

use crate::commands::{DESCRIBE, DOCTOR_REPLAY};
use crate::serve::{Serve, Unserved, database};

/// What to do first about a replay that found a card that drifted. No command mends one.
const DRIFTED: &str = "Stop acting on the cards that `details.drifted` names, and report this refusal whole, with the line that ran it.";

/// The part that the program hands `doctor --replay`, which the host fills: it replays the board's log on a database, and writes nothing.
pub trait DoctorReplay {
    /// Folds every card of the board from its lines on the database whose address is `database`, which the program's reader read, compares each fold with the card as kept, and answers what it found: how much it folded, and each card as kept that differs from the fold of its lines, by id, in the order of their ids. It writes nothing.
    ///
    /// # Errors
    ///
    /// Why it did not replay: the database not reached, not of this program's tables yet, or the store's failure, with what to do about it.
    fn replay(&self, database: &str) -> Result<(Replayed, Vec<CardId>), Box<Unserved>>;
}

/// The words of `doctor --replay` after its own: the database, where it is given.
pub(crate) struct Words<'a> {
    /// The address of `--database`, where it is given.
    database: Option<&'a str>,
}

/// Returns the words of `doctor --replay` that `words`, those after its own, give: `--database` and its address, where it is given, once, as UTF-8 text; none where they give anything else.
pub(crate) fn words(words: &[OsString]) -> Option<Words<'_>> {
    let given = crate::words::read(&DOCTOR_REPLAY.form, words)?.named;
    Some(Words {
        database: given.get("--database").copied(),
    })
}

/// Answers `doctor --replay` with `words` after its own: what the replay found, where no card drifted; the refusal `drifted`, which names each card that did; or the refusal that says why it did not replay. A line whose words or address are wrong is refused before anything connects.
pub(crate) fn answer(
    doctor: &dyn DoctorReplay,
    serve: &dyn Serve,
    words: &[OsString],
) -> Envelope<Replayed> {
    let command = format!("firstorder {}", DOCTOR_REPLAY.words);
    let describe = vec![NextAction::literal(
        &format!("firstorder {}", DESCRIBE.words),
        DESCRIBE.says,
    )];
    let Some(given) = self::words(words) else {
        return Envelope::refused(
            &command,
            Refusal::new(
                Code::Usage,
                "`doctor --replay` takes `--database` at most once with its value, and nothing else, and this line gives it something else.",
            ),
            "Give `doctor --replay` nothing after it, or `--database <address>` with the address of the database that `serve` serves on.",
            describe,
        );
    };
    let replayed = database(given.database, serve).and_then(|database| doctor.replay(&database));
    match replayed {
        Ok((replayed, cards)) => match drifted(replayed, &cards) {
            None => Envelope::answered(&command, replayed, Vec::new()),
            Some(refusal) => Envelope::refused(&command, refusal, DRIFTED, describe),
        },
        Err(unserved) => {
            let next = if unserved.refusal.retryable() {
                [vec![again(given.database)], describe].concat()
            } else {
                describe
            };
            Envelope::refused(&command, unserved.refusal, &unserved.fix, next)
        }
    }
}

/// Returns `doctor --replay` as it ran, to be run again: the address of `--database`, where it was given, as a placeholder that the caller fills, since no line that the program writes holds it, and it may name a user.
fn again(database: Option<&str>) -> NextAction {
    let line = format!("firstorder {}", DOCTOR_REPLAY.words);
    if database.is_none() {
        return NextAction::literal(&line, DOCTOR_REPLAY.says);
    }
    let database = Param {
        value: None,
        default: None,
        choices: None,
        description: Some(
            "The database's address that `--database` was given, which no line of the program holds."
                .to_owned(),
        ),
    };
    NextAction {
        params: Some(BTreeMap::from([("database".to_owned(), database)])),
        ..NextAction::literal(&format!("{line} --database <database>"), DOCTOR_REPLAY.says)
    }
}
