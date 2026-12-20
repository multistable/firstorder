// SPDX-License-Identifier: Apache-2.0
//! What the loss of an attempt makes of its turn, which decides the line that the program writes of it: `attempt.lost`, where the turn goes on, or `turn.ended`, where it ends.

use wire::flow::{Ending, Loss};

use crate::turn::{Phase, Running};

/// How many attempts lost with their pods a turn survives: the next one ends it.
const LOST_ATTEMPTS_SURVIVED: u32 = 3;

/// What the loss of a turn's attempt makes of the turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AfterLoss {
    /// The turn goes on with its next attempt: the program writes `attempt.lost`.
    GoesOn,
    /// The turn ends so: the program writes `turn.ended`.
    Ends(Ending),
}

/// Judges the loss of the attempt of `running` that runs now, lost as `how` says: a stopping turn ends stopped; a working one goes on after each of its first three attempts lost with their pods, and ends lost at the fourth; and a preempted attempt never counts.
#[must_use]
pub const fn judge_loss(running: &Running, how: Loss) -> AfterLoss {
    match running.phase {
        Phase::Stopping => AfterLoss::Ends(Ending::Stopped),
        Phase::Working => match how {
            Loss::Lost if running.lost >= LOST_ATTEMPTS_SURVIVED => AfterLoss::Ends(Ending::Lost),
            Loss::Lost | Loss::Preempted => AfterLoss::GoesOn,
        },
    }
}
