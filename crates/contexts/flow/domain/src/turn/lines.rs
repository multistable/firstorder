// SPDX-License-Identifier: Apache-2.0
//! Which turn's line (of the log) each thing that happens to a card's turn writes, and what the line carries, as the flow's page's table of a turn's lines says.
//!
//! Each function says the line and writes nothing: its caller hands the line to the board, in the unit that acts on what happened. Two things that a turn's lines say are given by none of them, since the turn's own calls to the program bring them: that an attempt was heard to run, and that a turn did its work.

use wire::Open;
use wire::flow::{
    AttemptClaimed, AttemptLost, AttemptNumber, Ending, Spend, TurnEnded, TurnNumber, TurnStarted,
    TurnStopping, UsdMicros,
};

use crate::attempt::{Afterwards, Attempt};
use crate::begin::Begin;
use crate::loss::{AfterLoss, judge_loss};
use crate::turn::{Phase, Running, Turn};

/// The line that an attempt which is gone writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GoneLine {
    /// Its turn goes on with its next attempt.
    Lost(AttemptLost),
    /// Its turn ends.
    Ended(TurnEnded),
}

/// The line that a stop of a turn writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StopLine {
    /// Its attempt was claimed, and is asked to go.
    Stopping(TurnStopping),
    /// Its attempt was still offered, and is withdrawn (of an offer): the turn ends.
    Ended(TurnEnded),
}

/// Returns the line that starts the turn `begin`.
#[must_use]
pub const fn start_line(begin: &Begin) -> TurnStarted {
    TurnStarted {
        turn: begin.turn,
        session: begin.session,
        kind: Open::Known(begin.kind),
        occasion: Open::Known(begin.occasion),
    }
}

/// Returns the line of the claim `claimed`, where `turn` runs the attempt that it names and has it offered. Any other claim writes none: one of an attempt whose claim is written already, of an attempt that was asked to go, of an attempt or a turn that does not run.
#[must_use]
pub fn claim_line(turn: &Turn, claimed: AttemptClaimed) -> Option<AttemptClaimed> {
    let running = runs(turn, claimed.turn, claimed.attempt)?;
    match running.is {
        Attempt::Offered => Some(claimed),
        Attempt::Claimed | Attempt::Started | Attempt::Leaving => None,
    }
}

/// Returns the line that `afterwards`, what the program learned of the attempt `attempt` of the turn `number`, writes, where `turn` runs that attempt; `spend` is what the attempt had spent when it was last heard of, where that is known. An attempt that is not gone writes none, and one that is handed out again none, since its claim is written already.
#[must_use]
pub fn gone_line(
    turn: &Turn,
    number: TurnNumber,
    attempt: AttemptNumber,
    afterwards: Afterwards,
    spend: Option<Spend>,
) -> Option<GoneLine> {
    let running = runs(turn, number, attempt)?;
    let ends = |how, spend| Some(GoneLine::Ended(end(running, how, spend)));
    match afterwards {
        Afterwards::Is(_) | Afterwards::HandedAgain => None,
        Afterwards::Withdrawn | Afterwards::Stopped => ends(Ending::Stopped, spend),
        Afterwards::Gone(how) => match judge_loss(running, how) {
            AfterLoss::GoesOn => Some(GoneLine::Lost(AttemptLost {
                turn: number,
                attempt,
                how: Open::Known(how),
                spend,
            })),
            AfterLoss::Ends(ending) => ends(ending, spend),
        },
    }
}

/// Returns the line that a stop of `running` writes, whose attempt that runs is `is`, as the caller reads it where the attempt itself is kept: a pool may have claimed it before the line of the claim is written, and a claimed attempt is never withdrawn (of an offer). A stop of a claimed attempt whose turn is stopping already writes none.
#[must_use]
pub fn stop_line(running: &Running, is: Attempt) -> Option<StopLine> {
    match is {
        Attempt::Offered => Some(StopLine::Ended(end(running, Ending::Stopped, None))),
        Attempt::Claimed | Attempt::Started | Attempt::Leaving => match running.phase {
            Phase::Going => Some(StopLine::Stopping(TurnStopping {
                turn: running.turn,
                attempt: running.attempt,
            })),
            Phase::Stopping => None,
        },
    }
}

/// Returns the line that ends `running` at its limit (of a turn), whatever became of its attempts; `spend` is what its attempt that runs had spent when it was last heard of, where that is known.
#[must_use]
pub fn limit_line(running: &Running, spend: Option<Spend>) -> TurnEnded {
    end(running, Ending::OverDeadline, spend)
}

/// Returns what holds of `turn` where it runs the attempt `attempt` of the turn `number`, and none where it does not.
fn runs(turn: &Turn, number: TurnNumber, attempt: AttemptNumber) -> Option<&Running> {
    match turn {
        Turn::Running(running) => running.named(number, attempt).then_some(running),
        Turn::Settled(_) => None,
    }
}

/// Returns the end of `running`, ended as `how` says by its attempt that runs, which had spent `spend`, where that is known. Its spend is the whole turn's, over all of its attempts, and it names no line (of the log) that its session read through, since it brings no result.
fn end(running: &Running, how: Ending, spend: Option<Spend>) -> TurnEnded {
    let last = spend.map_or(UsdMicros::default(), |spend| spend.usd_micros);
    TurnEnded {
        turn: running.turn,
        attempt: running.attempt,
        how: Open::Known(how),
        spend: Spend {
            usd_micros: running.spent.saturating_add(last),
        },
        read_through: None,
    }
}
