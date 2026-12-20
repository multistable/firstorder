// SPDX-License-Identifier: Apache-2.0
//! A card's run: what the program keeps of the card's progress, folded from the lines of the card's log, so that folding them again, in their order, gives the run again.

use wire::board::Entry;

use crate::session::{Session, opened, read};
use crate::turn::{Moved, Turn, TurnLine};

/// What the program keeps of one card's progress, folded from the lines of the card's log: its sessions and its turn.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Run {
    /// The card's sessions, in the order in which they opened.
    pub sessions: Vec<Session>,
    /// The turn that runs, or how the last one ended.
    pub turn: Turn,
}

/// Folds `entry` into `run`, the run that the card's lines before it made. A line of the board's changes nothing of the run.
#[must_use]
pub fn fold(run: Run, entry: &Entry) -> Run {
    match TurnLine::of(&entry.event) {
        Some(line) => {
            let (turn, moved) = run.turn.after(line);
            let sessions = match moved {
                Moved::Began(started) => opened(run.sessions, started),
                Moved::Settled {
                    session,
                    read_through,
                } => read(run.sessions, session, read_through),
                Moved::Within => run.sessions,
            };
            Run { sessions, turn }
        }
        None => run,
    }
}
