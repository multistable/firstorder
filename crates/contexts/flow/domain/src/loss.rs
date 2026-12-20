// SPDX-License-Identifier: Apache-2.0
//! What the loss of an attempt makes of its turn, which says which kind of line (of the log) the loss is: `attempt.lost`, where the turn goes on, or `turn.ended`, where it ends.

use wire::flow::{Ending, Loss};

use crate::turn::{Phase, Running};

/// How many crashed attempts a turn survives: the next crash ends it.
const CRASHES_SURVIVED: u32 = 3;

/// What the loss of a turn's attempt makes of the turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AfterLoss {
    /// The turn goes on with its next attempt: the loss is `attempt.lost`.
    GoesOn,
    /// The turn ends so: the loss is `turn.ended`.
    Ends(Ending),
}

/// Judges the loss of the attempt of `running` that runs now, taken as `how` says: a stopping turn ends stopped; a going one goes on after each crash that `CRASHES_SURVIVED` allows, and ends lost at the crash past them; and a preempted attempt never counts.
#[must_use]
pub const fn judge_loss(running: &Running, how: Loss) -> AfterLoss {
    match running.phase {
        Phase::Stopping => AfterLoss::Ends(Ending::Stopped),
        Phase::Going => match how {
            Loss::Crashed if running.crashes >= CRASHES_SURVIVED => AfterLoss::Ends(Ending::Lost),
            Loss::Crashed | Loss::Preempted => AfterLoss::GoesOn,
        },
    }
}
