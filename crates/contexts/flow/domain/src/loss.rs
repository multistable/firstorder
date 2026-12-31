// SPDX-License-Identifier: Apache-2.0
//! What the loss of an attempt makes of its turn, which says which kind of line (of the log) the loss is: `attempt.lost`, where the turn goes on, or `turn.ended`, where it ends.

use wire::Open;
use wire::flow::{Ending, Loss};

use crate::turn::{Phase, Running};

/// How many counted losses a turn survives: the next one ends it.
const LOSSES_SURVIVED: u32 = 3;

/// What the loss of a turn's attempt makes of the turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AfterLoss {
    /// The turn goes on with its next attempt: the loss is `attempt.lost`.
    GoesOn,
    /// The turn ends so: the loss is `turn.ended`.
    Ends(Ending),
}

/// Returns whether a loss taken as `how` counts against its turn: one that never started, crashed or vanished may be the turn's own fault, and counts; one preempted, unreachable or lapsed is not, and counts none.
#[must_use]
pub const fn counts(how: Loss) -> bool {
    match how {
        Loss::NeverStarted | Loss::Crashed | Loss::Vanished => true,
        Loss::Preempted | Loss::Unreachable | Loss::Lapsed => false,
    }
}

/// Judges the loss of the attempt of `running` that runs now, taken as `how` says: a stopping turn ends stopped; a going one goes on after each counted loss that `LOSSES_SURVIVED` allows, and ends lost at the counted loss past them; and a loss that counts none never ends it.
#[must_use]
pub const fn judge_loss(running: &Running, how: Loss) -> AfterLoss {
    match running.phase {
        Phase::Stopping => AfterLoss::Ends(Ending::Stopped),
        Phase::Going => {
            if counts(how) && running.counted >= LOSSES_SURVIVED {
                AfterLoss::Ends(Ending::Lost)
            } else {
                AfterLoss::GoesOn
            }
        }
    }
}

/// Judges the loss of the attempt of `running` that runs now, as [`judge_loss`] does, but in `phase`, which may be stopping before the turn's log says so, and taken in a way that this program may not know: one that it does not know counts none.
#[must_use]
pub(crate) const fn judge_open_loss(
    running: &Running,
    phase: Phase,
    how: &Open<Loss>,
) -> AfterLoss {
    match phase {
        Phase::Stopping => AfterLoss::Ends(Ending::Stopped),
        Phase::Going => match how {
            Open::Known(how) => judge_loss(running, *how),
            Open::Unknown(_) => AfterLoss::GoesOn,
        },
    }
}
