// SPDX-License-Identifier: Apache-2.0
//! A card's run: what the program keeps of the card's progress, folded from the lines of the card's log, so that folding them again, in their order, gives the run again.

use std::collections::BTreeMap;

use wire::flow::{SessionNumber, UsdMicros};
use wire::log::Entry;

use crate::session::{Session, opened, read};
use crate::turn::{Moved, Turn, TurnLine};

/// What the program keeps of one card's progress, folded from the lines of the card's log: its sessions, its turn, and what its turns have cost.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Run {
    /// The card's sessions, each by its number.
    pub sessions: BTreeMap<SessionNumber, Session>,
    /// The turn that runs, or how the last one ended.
    pub turn: Turn,
    /// What the card's turns are known to have cost: the sum of the spends of the ends that settled them.
    pub spent: UsdMicros,
}

/// Folds `entry` into `run`, the run that the card's lines before it made. A line of the board's changes nothing of the run.
#[must_use]
pub fn fold(run: Run, entry: &Entry) -> Run {
    let Some(line) = TurnLine::of(&entry.event) else {
        return run;
    };
    let (turn, moved) = run.turn.after(line);
    match moved {
        Moved::Began(started) => Run {
            sessions: opened(run.sessions, started),
            turn,
            spent: run.spent,
        },
        Moved::Settled {
            session,
            read_through,
            spend,
        } => Run {
            sessions: read(run.sessions, session, read_through),
            turn,
            spent: run.spent.saturating_add(spend),
        },
        Moved::Within => Run {
            sessions: run.sessions,
            turn,
            spent: run.spent,
        },
    }
}
