// SPDX-License-Identifier: Apache-2.0
//! The engine takes what arrived for an attempt: the next arrival of an organisation's inbox, in one unit with the lines that it owes the card's log.

use board_application::{
    ArrivalKind, ArrivalNumber, Card, Inbox, Judging, KeptArrival, TurnLine, access, begin, finish,
    lines, next_arrival, now, read_judging, still_in_force, take_arrival,
};
use flow_domain::{
    Afterwards, Attempt, GoneLine, LeaseNumber, Run, Step, Turn, claim_line, fold, gone_line,
    lost_line, next_step,
};
use flow_ports::{Attempts, Failure as Flow, Taken};
use wire::board::{ActorId, CardId, PlatformCommand, Why};
use wire::flow::{AttemptClaimed, AttemptRef, ClaimedArrival, GoneArrival, Loss, ReturnArrival};
use wire::{Open, Time};

use super::stepping::{moved, told as line_told};
use super::{Locked, free, locked, situation};
use crate::Failure;

/// What one taking did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Taking {
    /// The inbox holds no arrival that is not taken.
    Nothing,
    /// The arrival of this number was taken, and what it owes the card's log is written, or it owes nothing.
    Taken(Taken),
    /// The next arrival, of this number, is of a kind that this program does not know: it is not taken, and every later one of the organisation waits behind it.
    Unknown(Taken),
    /// Another unit holds the lock of the next arrival's card, for which the engine does not wait. Nothing was kept, and the arrival waits for a later look.
    PassedOver(CardId),
    /// The card of the next arrival, of this number, holds a line that a newer program wrote, so this program cannot read what the arrival owes it. It is not taken, and every later one of the organisation waits behind it, as behind one that is [`Taking::Unknown`].
    Newer(Taken),
    /// The lease is no longer the engine's: a later one was claimed. Nothing of the unit was kept.
    Superseded,
    /// A policy was kept after the taking read the one in force. Nothing was kept, and the arrival waits for a later look.
    Overtaken,
}

/// What an arrival tells of an attempt.
enum Told {
    /// A pool claimed it, as this line says.
    Claimed(AttemptClaimed),
    /// It is gone, taken so, or as its stopping turn asked where this is none.
    Gone(Option<Open<Loss>>),
}

/// Takes the next arrival of the organisation's inbox, past the last that the engine took, for the engine whose lease is numbered `lease`, as the platform's actor `platform`. In one unit, fenced for that lease, it locks the arrival's card and the card's attempts, writes the line that the arrival owes the card's log, where it owes one, marks the arrival taken, and moves on what the engine has taken: all of it is kept, or none.
///
/// A claim writes its line once. Where the line leaves the platform's move for `begun` as the card's next step, as a turn's first claim does, the card makes that move in the same unit. An attempt that is gone writes its loss or its turn's end, as [`lost_line`] and [`gone_line`] judge, or nothing where the log says already that it is gone; and only then is it removed from the attempts, so that its turn's next can be offered; where it writes nothing, no line makes the card due, so the card is due at once, since its next turn may have waited for the attempt to go, and has failed since when it had. What it had spent is not known, since nothing tells the program yet: a loss names none, and a turn's end counts nothing for it.
///
/// An arrival that is not taken, for whatever reason, is the next at the next look: this skips none, and one that keeps failing is set aside by [`keep_untaken`](crate::keep_untaken) alone.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store fails, or access's as the board's store words the same case, or where the arrival's body does not read; [`Failure::HeadBusy`] where another unit holds the head of the organisation's log for longer than the lock is waited for; [`Failure::Flow`] where the flow's store fails, but for a later lease, which answers [`Taking::Superseded`]; [`Failure::NoSuchCard`] where the board holds no card that the arrival names; and [`Failure::Refused`] where the policy in force states no board of the card's. Nothing of the unit is kept then, but where the connection went while the unit finished, which leaves it unknown whether the unit was kept.
pub async fn take_once<B, F, T, A>(
    board: &B,
    flow: &F,
    attempts: &T,
    access: &A,
    platform: ActorId,
    lease: LeaseNumber,
) -> Result<Taking, Failure>
where
    B: Inbox,
    F: flow_ports::Store<Unit = B::Unit>,
    T: Attempts<Unit = B::Unit>,
    A: access::Store,
{
    let unit = begin(board).await.map_err(Failure::Board)?;
    let (unit, taken) = flow.taken(unit).await.map_err(Failure::Flow)?;
    let past = taken.map(numbered).transpose()?;
    let next = next_arrival(board, unit, past).await;
    let (unit, Some(next)) = next.map_err(Failure::Board)? else {
        return Ok(Taking::Nothing);
    };
    let (number, last) = (next.number, Taken::new(next.number.get()));
    let Some((attempt, told)) = read(&next)? else {
        return Ok(Taking::Unknown(last));
    };
    // The unit holds no lock yet, so the policy is read beside it, and held to be the last after.
    let judging = read_judging(board, access).await.map_err(Failure::Board)?;
    let in_force = still_in_force(board, unit, &judging).await;
    let (unit, true) = in_force.map_err(Failure::Board)? else {
        return Ok(Taking::Overtaken);
    };
    let card = attempt.card;
    let Some((unit, held)) = free(board, unit, card).await.map_err(Failure::Board)? else {
        return Ok(Taking::PassedOver(card));
    };
    let held = match locked(held, card)? {
        Locked::Card(held) => held,
        Locked::Left(_) => return Ok(Taking::Newer(last)),
    };
    let locked = attempts.lock_attempts(unit, card).await;
    let (unit, kept) = locked.map_err(Failure::Flow)?;
    let unit = match flow.fence(unit, lease).await {
        Ok(unit) => unit,
        Err(Flow::Superseded) => return Ok(Taking::Superseded),
        Err(failure) => return Err(Failure::Flow(failure)),
    };
    let (unit, entries) = lines(board, unit, card).await.map_err(Failure::Board)?;
    let run = entries.iter().fold(Run::default(), fold);
    // An arrival is taken at the unit's time, and before the log's head is locked.
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    let unit = take_arrival(board, unit, number).await;
    let mut unit = unit.map_err(Failure::Board)?;
    let gone = match &told {
        Told::Gone(_) => kept
            .iter()
            .any(|kept| kept.attempt == attempt && kept.is != Attempt::Offered),
        Told::Claimed(_) => false,
    };
    let line = owed(&run.turn, attempt, told);
    let unmarked = gone && line.is_none();
    if let Some(line) = line {
        unit = written(board, unit, &judging, platform, &held, run, line).await?;
    }
    if gone {
        let removed = attempts.remove_gone(unit, attempt).await;
        unit = removed.map_err(Failure::Flow)?;
    }
    if unmarked {
        unit = made_due(flow, unit, card, at).await?;
    }
    let unit = flow.take_to(unit, last).await.map_err(Failure::Flow)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    Ok(Taking::Taken(last))
}

/// Makes `card` due at `at` in `unit`, where it is due no sooner, and returns the unit. The card is due as a line (of the log) makes one due: where it was failing, it has failed since when it had, for no step of the card's succeeded here.
///
/// # Errors
///
/// [`Failure::Flow`] where the flow's store fails.
async fn made_due<F: flow_ports::Store>(
    flow: &F,
    unit: F::Unit,
    card: CardId,
    at: Time,
) -> Result<F::Unit, Failure> {
    let (unit, due) = flow.due_at(unit, card).await.map_err(Failure::Flow)?;
    let failing = flow.failing_since(unit, card).await;
    let (unit, since) = failing.map_err(Failure::Flow)?;
    let due = due.map_or(at, |due| due.min(at));
    let kept = match since {
        Some(since) => flow.keep_failing(unit, card, since, due).await,
        None => flow.keep_due(unit, card, Some(due)).await,
    };
    kept.map_err(Failure::Flow)
}

/// Returns the last arrival taken as the board numbers it.
///
/// # Errors
///
/// [`Failure::Flow`] where the store keeps a number that no arrival has.
pub(super) fn numbered(taken: Taken) -> Result<ArrivalNumber, Failure> {
    let number = taken.get();
    ArrivalNumber::new(number.get()).ok_or_else(|| {
        Failure::Flow(Flow::Corrupt(format!(
            "The last arrival taken, {number}, is past every arrival's number."
        )))
    })
}

/// Reads what `arrival` tells, and of which attempt. None where it is of a kind that this program does not know.
///
/// # Errors
///
/// [`Failure::Board`] where its body does not read, which the failure says by its number, and quotes nothing of.
fn read(arrival: &KeptArrival) -> Result<Option<(AttemptRef, Told)>, Failure> {
    let read = match &arrival.kind {
        Open::Known(kind) => told(*kind, &arrival.body),
        Open::Unknown(_) => return Ok(None),
    };
    read.map(Some).map_err(|_| {
        Failure::Board(board_application::Failure::Corrupt(format!(
            "The body of the arrival {} does not read.",
            arrival.number.get()
        )))
    })
}

/// Reads `body`, of an arrival of `kind`, through the published language's shape of it.
///
/// # Errors
///
/// The reader's, where the body is not of that shape.
fn told(kind: ArrivalKind, body: &str) -> serde_json::Result<(AttemptRef, Told)> {
    Ok(match kind {
        ArrivalKind::Claimed => {
            let ClaimedArrival {
                card,
                turn,
                attempt,
                pool,
                runner,
            } = serde_json::from_str(body)?;
            let line = AttemptClaimed {
                turn,
                attempt,
                pool,
                runner,
            };
            let attempt = AttemptRef {
                card,
                turn,
                attempt,
            };
            (attempt, Told::Claimed(line))
        }
        ArrivalKind::Gone => {
            let GoneArrival {
                card,
                turn,
                attempt,
                how,
            } = serde_json::from_str(body)?;
            let attempt = AttemptRef {
                card,
                turn,
                attempt,
            };
            (attempt, Told::Gone(how))
        }
        ArrivalKind::Return => {
            let ReturnArrival {
                card,
                turn,
                attempt,
                how,
            } = serde_json::from_str(body)?;
            let attempt = AttemptRef {
                card,
                turn,
                attempt,
            };
            (attempt, Told::Gone(Some(how)))
        }
    })
}

/// Returns the line that `told`, of `attempt`, owes the log of the card whose turn is `turn`, where it owes one.
fn owed(turn: &Turn, attempt: AttemptRef, told: Told) -> Option<TurnLine> {
    let (number, attempt) = (attempt.turn, attempt.attempt);
    let gone = match told {
        Told::Claimed(claimed) => return claim_line(turn, claimed).map(TurnLine::Claimed),
        Told::Gone(Some(how)) => lost_line(turn, number, attempt, how, None),
        Told::Gone(None) => gone_line(turn, number, attempt, Afterwards::Stopped, None),
    };
    gone.map(|line| match line {
        GoneLine::Lost(lost) => TurnLine::Lost(lost),
        GoneLine::Ended(ended) => TurnLine::Ended(ended),
    })
}

/// Writes `line` on `card`, whose run before it is `run`, as `platform`, and then moves the card for `begun` where that is its next step; returns the unit.
///
/// # Errors
///
/// As [`take_once`] fails where a line is written.
async fn written<B: Inbox>(
    board: &B,
    unit: B::Unit,
    judging: &Judging,
    platform: ActorId,
    card: &Card,
    run: Run,
    line: TurnLine,
) -> Result<B::Unit, Failure> {
    let (unit, card, entries) = line_told(board, unit, judging, platform, card, line).await?;
    let Some(card) = card else {
        return Ok(unit);
    };
    let Some(situation) = situation(&card, judging) else {
        return Ok(unit);
    };
    let run = entries.iter().fold(run, fold);
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    let to = match next_step(&run, &situation, at) {
        Step::Move {
            to,
            why: Why::Begun,
        } => to,
        Step::Move { to: _, why: _ }
        | Step::End {
            turn: _,
            attempt: _,
        }
        | Step::Stop {
            turn: _,
            attempt: _,
        }
        | Step::Wait { until: _ }
        | Step::HandOn { turn: _ }
        | Step::Retire
        | Step::Begin(_) => return Ok(unit),
    };
    let why = Why::Begun;
    let command = PlatformCommand::Move { to, why };
    moved(board, unit, judging, platform, &card, command).await
}
