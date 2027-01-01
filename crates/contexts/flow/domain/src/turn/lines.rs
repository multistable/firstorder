// SPDX-License-Identifier: Apache-2.0
//! Which turn's line (of the log) each thing that happens to a card's turn writes, and what the line carries, as the flow's page's table of a turn's lines says.
//!
//! Each function says the line and writes nothing: its caller hands the line to the board, in the unit that acts on what happened.

use wire::Open;
use wire::access::Classification;
use wire::board::Seq;
use wire::flow::{
    AttemptClaimed, AttemptLost, AttemptNumber, AttemptStarted, EndedArrival, Ending, Loss, Spend,
    TurnEnded, TurnNumber, TurnStarted, TurnStopping, UsdMicros,
};

use crate::attempt::{Afterwards, Attempt, ClaimLine, KeptAttempt, LoggedAttempt};
use crate::begin::Begin;
use crate::loss::{AfterLoss, judge_open_loss};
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

/// Returns the line that starts the turn `begin`, whose kind the policy in force lets read `may_read`.
#[must_use]
pub const fn start_line(begin: &Begin, may_read: Classification) -> TurnStarted {
    TurnStarted {
        turn: begin.turn,
        session: begin.session,
        kind: Open::Known(begin.kind),
        occasion: Open::Known(begin.occasion),
        may_read: Some(Open::Known(may_read)),
    }
}

/// Returns the line of the claim `claimed`, where `turn` runs the attempt that it names and the line of that attempt's claim is not written yet, whatever else is written of the attempt. A claim that a pool made before a stop, and that is given after the stop's line, is so written still: a caller owes no order between what a card's pools said and the card's step. Any other claim writes none: one whose line is written already, and one of an attempt or a turn that does not run. So what a card's pools said is given in the order that they said it: a claim that is given once its attempt is known to be gone writes none.
#[must_use]
pub fn claim_line(turn: &Turn, claimed: AttemptClaimed) -> Option<AttemptClaimed> {
    let running = runs(turn, claimed.turn, claimed.attempt)?;
    match running.is {
        LoggedAttempt::Offered
        | LoggedAttempt::Started(ClaimLine::Unwritten)
        | LoggedAttempt::Leaving(ClaimLine::Unwritten) => Some(claimed),
        LoggedAttempt::Claimed
        | LoggedAttempt::Started(ClaimLine::Written)
        | LoggedAttempt::Leaving(ClaimLine::Written) => None,
    }
}

/// Returns the line that says that an attempt was heard to run, as `heard` names it, where `turn` runs that attempt and has it as offered or claimed: so it is written once. Of an attempt that was heard before, of one that was asked to go, and of one that does not run, it writes none.
#[must_use]
pub fn heard_line(turn: &Turn, heard: AttemptStarted) -> Option<AttemptStarted> {
    let running = runs(turn, heard.turn, heard.attempt)?;
    match running.is {
        LoggedAttempt::Offered | LoggedAttempt::Claimed => Some(heard),
        LoggedAttempt::Started(_) | LoggedAttempt::Leaving(_) => None,
    }
}

/// Returns the line that `told`, the word of what ran an attempt that it has ended, writes, where `turn` runs that attempt; `kept` is the card's attempt as the store keeps it, where it keeps that one, and `given` is the last line (of the log) that the program gave the attempt.
///
/// What the attempt had spent is the greater of what `told` says and what its last report said, as [`KeptAttempt::grown`] says. A turn whose work is done ends `completed`, stopping or not, and names what its session read, which is never past `given`: a session that had read further would hear no news of the lines between. A stopping turn ends `stopped` in every other way, and so does one whose attempt `kept` says that a stop asked to go, though no line says so yet: a report of an attempt of a paused organisation marks it so before the engine writes the line. A going one ends as `told` says, past its limit and in a way that the program does not know too, but in two ways, by which the attempt is lost, and its turn goes on or ends as [`lost_line`] says. One is that it stopped, though its turn was not asked to: an attempt whose claim lapsed was asked to go by that, so it is lost `lapsed`; one that nothing asked is lost `crashed`, which counts, since a turn that ends `stopped` is owed again at once, and one that stops of itself would be begun without end. The other is that it says that it was `lost`, which is the program's word alone, said of a turn's fourth counted loss: it is lost `crashed`, its claim lapsed or not.
#[must_use]
pub fn ended_line(
    turn: &Turn,
    told: &EndedArrival,
    kept: Option<&KeptAttempt>,
    given: Option<Seq>,
) -> Option<GoneLine> {
    let running = runs(turn, told.turn, told.attempt)?;
    let spend = kept.map_or_else(|| told.spend.clone(), |kept| kept.grown(&told.spend));
    let spend = Some(spend);
    let phase = phase_of(running, kept);
    let lost = |how, spend| Some(loss_of(running, phase, Open::Known(how), spend));
    let (how, read_through) = match (&told.how, phase) {
        // None where `told` names no line, since none is the least.
        (Open::Known(Ending::Completed), Phase::Going | Phase::Stopping) => {
            (told.how.clone(), told.read_through.min(given))
        }
        (Open::Known(Ending::Stopped), Phase::Going) => return lost(unasked(kept), spend),
        (Open::Known(Ending::Lost), Phase::Going) => return lost(Loss::Crashed, spend),
        (
            Open::Known(
                Ending::OverDeadline | Ending::Failed | Ending::OutOfSteps | Ending::OutOfMoney,
            )
            | Open::Unknown(_),
            Phase::Going,
        ) => (told.how.clone(), None),
        (
            Open::Known(
                Ending::Stopped
                | Ending::Lost
                | Ending::OverDeadline
                | Ending::Failed
                | Ending::OutOfSteps
                | Ending::OutOfMoney,
            )
            | Open::Unknown(_),
            Phase::Stopping,
        ) => (Open::Known(Ending::Stopped), None),
    };
    Some(GoneLine::Ended(TurnEnded {
        read_through,
        ..end(running, how, spend)
    }))
}

/// Returns the phase of `running`, as its card's log and `kept`, its attempt as the store keeps it, tell it together: stopping where either says that a stop asked the attempt to go.
fn phase_of(running: &Running, kept: Option<&KeptAttempt>) -> Phase {
    match running.phase {
        Phase::Stopping => Phase::Stopping,
        Phase::Going => kept.map_or(Phase::Going, KeptAttempt::phase),
    }
}

/// Returns what took an attempt that stopped while its turn was going, by where the store has it, `kept`: only the lapse of its claim asks a going turn's attempt to go.
const fn unasked(kept: Option<&KeptAttempt>) -> Loss {
    match kept {
        Some(kept) => match kept.is {
            Attempt::Leaving => Loss::Lapsed,
            Attempt::Offered | Attempt::Claimed | Attempt::Started => Loss::Crashed,
        },
        None => Loss::Crashed,
    }
}

/// Returns the line that `afterwards`, what the program learned of the attempt `attempt` of the turn `number`, writes, where `turn` runs that attempt; `kept` is that attempt as the store keeps it, where it keeps it, which says what the attempt had spent when it was last heard of, and whether a stop asked it to go, as [`ended_line`] reads it. An attempt that is not gone writes none, and one that is handed out again none, since its turn goes on with the same attempt. One that is withdrawn (of an offer) writes none here: the stop that withdrew it writes its turn's end, as [`stop_line`] says.
#[must_use]
pub fn gone_line(
    turn: &Turn,
    number: TurnNumber,
    attempt: AttemptNumber,
    afterwards: Afterwards,
    kept: Option<&KeptAttempt>,
) -> Option<GoneLine> {
    let running = runs(turn, number, attempt)?;
    match afterwards {
        Afterwards::Is(_) | Afterwards::HandedAgain | Afterwards::Withdrawn => None,
        Afterwards::Stopped => {
            let how = Open::Known(Ending::Stopped);
            let spend = kept.and_then(KeptAttempt::spend);
            Some(GoneLine::Ended(end(running, how, spend)))
        }
        Afterwards::Gone(how) => lost_line(turn, number, attempt, Open::Known(how), kept),
    }
}

/// Returns the line of the loss of the attempt `attempt` of the turn `number`, taken as `how` says, as [`gone_line`] does: a way that the program does not know is written as it came, and counts none.
#[must_use]
pub fn lost_line(
    turn: &Turn,
    number: TurnNumber,
    attempt: AttemptNumber,
    how: Open<Loss>,
    kept: Option<&KeptAttempt>,
) -> Option<GoneLine> {
    let running = runs(turn, number, attempt)?;
    let spend = kept.and_then(KeptAttempt::spend);
    Some(loss_of(running, phase_of(running, kept), how, spend))
}

/// Returns the line of the loss of the attempt that `running` runs, taken as `how` says while the turn was in `phase`, the attempt having spent `spend`, where that is known: its turn's end where that ends the turn.
fn loss_of(running: &Running, phase: Phase, how: Open<Loss>, spend: Option<Spend>) -> GoneLine {
    match judge_open_loss(running, phase, &how) {
        AfterLoss::GoesOn => GoneLine::Lost(AttemptLost {
            turn: running.turn,
            attempt: running.attempt,
            how,
            spend,
        }),
        AfterLoss::Ends(ending) => GoneLine::Ended(end(running, Open::Known(ending), spend)),
    }
}

/// Returns the line that a stop of `running` writes, whose attempt that runs is `kept`, as the caller reads it where the attempt itself is kept: a pool may have claimed it before the line of the claim is written, and a claimed attempt is never withdrawn (of an offer). None where `kept` is not the attempt that `running` runs, since the two were then not read together. An attempt that is offered has spent nothing. A stop of a claimed attempt whose turn is stopping already writes none.
#[must_use]
pub fn stop_line(running: &Running, kept: &KeptAttempt) -> Option<StopLine> {
    if !running.named(kept.attempt.turn, kept.attempt.attempt) {
        return None;
    }
    match kept.is {
        Attempt::Offered => {
            let how = Open::Known(Ending::Stopped);
            Some(StopLine::Ended(end(running, how, None)))
        }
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
    end(running, Open::Known(Ending::OverDeadline), spend)
}

/// Returns what holds of `turn` where it runs the attempt `attempt` of the turn `number`, and none where it does not.
fn runs(turn: &Turn, number: TurnNumber, attempt: AttemptNumber) -> Option<&Running> {
    match turn {
        Turn::Running(running) => running.named(number, attempt).then_some(running),
        Turn::Settled(_) => None,
    }
}

/// Returns the end of `running`, ended as `how` says by its attempt that runs, which had spent `spend`, where that is known. Its spend is the whole turn's, over all of its attempts, and it names no line (of the log) that its session read through, which [`ended_line`] alone adds.
fn end(running: &Running, how: Open<Ending>, spend: Option<Spend>) -> TurnEnded {
    let last = spend.map_or(UsdMicros::default(), |spend| spend.usd_micros);
    TurnEnded {
        turn: running.turn,
        attempt: running.attempt,
        how,
        spend: Spend {
            usd_micros: running.spent.saturating_add(last),
        },
        read_through: None,
    }
}
