// SPDX-License-Identifier: Apache-2.0
//! The engine takes the next arrival of an organisation's inbox: here what arrived for an attempt, in one unit with the lines that it owes the card's log; a delivery (of the forge) in `delivery`, and what tells of a consent in `consent`.

use access_application::Installations;
use board_application::{
    ArrivalNumber, Card, Inbox, Judging, KeptArrival, TurnLine, access, begin, finish, lines,
    next_arrival, now, take_arrival,
};
use flow_domain::{
    Afterwards, Attempt, GoneLine, KeptAttempt, LeaseNumber, Run, Step, Turn, claim_line,
    ended_line, fold, gone_line, heard_line, judge, lost_line,
};
use flow_ports::{Attempts, Effects, Failure as Flow, Taken};
use wire::Open;
use wire::board::{CardId, PlatformCommand, Seq, Why};
use wire::flow::{Arrived, AttemptArrival, AttemptClaimed, AttemptRef, AttemptStarted};

use super::stepping::{moved, told as line_told};
use super::{Dropped, Locked, consent, delivery, free, judged, locked, situation};
use crate::{EngineParts, Failure};

/// What one taking did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Taking {
    /// The inbox holds no arrival that is not taken.
    Nothing,
    /// The arrival of this number was taken, and what it owes is kept, or it owes nothing: what is told of an attempt owes the card's log, a delivery that names a pull the reading of the pulls of each card that holds a link to it, of whatever kind, and what tells of a consent that waits the binding of its installation.
    Taken(Taken),
    /// The next arrival was a delivery that brings no reading forward, for the reason given. It was taken, so that no other waits behind it.
    Dropped(Dropped),
    /// The next arrival, of this number, is of a kind that this program does not know: it is not taken, and every later one of the organisation waits behind it.
    Unknown(ArrivalNumber),
    /// Another unit holds the lock of the next arrival's card, for which the engine does not wait. Nothing was kept, and the arrival waits for a later look.
    PassedOver(CardId),
    /// The card of the next arrival, of this number, holds a line that a newer program wrote, so this program cannot read what the arrival owes it. It is not taken, and every later one of the organisation waits behind it, as behind one that is [`Taking::Unknown`].
    Newer(ArrivalNumber),
    /// The lease is no longer the engine's: a later one was claimed. Nothing of the unit was kept.
    Superseded,
    /// What the taking read before its unit was no longer so in it, so it acted by none of it: a policy was kept after each of its two reads of the policy in force; or it looked at a delivery, or at what tells of a consent, and the next arrival was another; or it looked at what is told of an attempt, and the next arrival was of neither. Nothing was kept, and the arrival waits for a later look.
    Overtaken,
}

/// Takes the next arrival of the organisation's inbox, past the last that the engine took, for the engine whose lease is numbered `lease`, on `parts`, those of the organisation, as its platform's actor. A delivery (of the forge) brings forward the reading of the pulls of each card that holds a link, of whatever kind, to the pull that it names, in one unit fenced for that lease, by no policy and with no line. What tells of a consent that waits leaves it owing the binding of its installation, in such a unit, by no policy and with no line too. What is told of an attempt is taken so: in one unit, fenced for that lease, it locks the arrival's card and the card's attempts, writes the line that the arrival owes the card's log, where it owes one, marks the arrival taken, and moves on what the engine has taken: all of it is kept, or none.
///
/// A claim writes its line once. Where the line leaves the platform's move for `begun` as the card's next step, as a turn's first claim does, the card makes that move in the same unit. An attempt that was heard to run writes that once, as [`heard_line`] judges. An attempt that is gone writes its loss or its turn's end, as [`lost_line`] and [`gone_line`] judge, and [`ended_line`] where what ran it says that it has ended, or nothing where the log says already that it is gone; and only then is it removed from the attempts, so that its turn's next can be offered. A turn whose attempt the store keeps as stopped ends stopped by that, though the log does not say yet that the turn is stopping, as where a report of an attempt of a paused organisation marked it before the engine came; where one is removed and nothing is written, no line makes the card due, so the card is due at once, since its next turn may have waited for the attempt to go, and has failed since when it had. What it had spent is what its last report said, which the store keeps on it, or more where its end says more: so a loss that its pool or its runner (of a pool) told, neither of which says it, names that too, and a turn's end counts it, once, whoever tells first that the attempt is gone. An attempt that never reported and says no end names none. The line that an end says that its session read is held here against the last that the program knows the attempt was given, where the card is locked and its lines are read.
///
/// The policy in force judges what the unit writes, read as [`advance`](crate::advance) reads it: before the unit, and once more where a policy was kept between the two, so that the unit never asks the store for a second connection while it holds its first. A look in a unit of its own comes before, and finds whether anything arrived that this program knows, and what: where nothing did, that look is all that the taking does, and no policy is read.
///
/// An arrival whose card is on a board that the policy in force does not state is taken as any other, but that the card makes no move. One that is not taken, for whatever reason, is the next at the next look: this skips none, and one that keeps failing is set aside by [`keep_untaken`](crate::keep_untaken) alone.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store fails, or access's, by access's own code, in a unit of the board's, or the store keeps no policy, or one that does not read, or where the arrival's body does not read; [`Failure::Access`] where access's store fails as a consent is read, or keeps none that the arrival names; [`Failure::HeadBusy`] where another unit holds the head of the organisation's log for longer than the lock is waited for; [`Failure::Flow`] where the flow's store fails, but for a later lease, which answers [`Taking::Superseded`]; [`Failure::NoSuchCard`] where the board holds no card that the arrival names; and [`Failure::Refused`] where the board refuses the line, or the move that it offered, and it refuses neither. Nothing of the unit is kept then, but where the connection went while the unit finished, which leaves it unknown whether the unit was kept.
pub async fn take_once<B, F, T, E, A, S>(
    parts: &EngineParts<B, F, T, E, A, S>,
    lease: LeaseNumber,
) -> Result<Taking, Failure>
where
    B: Inbox,
    F: flow_ports::Store<Unit = B::Unit>,
    T: Attempts<Unit = B::Unit>,
    E: Effects<Unit = B::Unit>,
    A: Installations<Unit = B::Unit>,
{
    let board = &parts.board;
    let unit = begin(board).await.map_err(Failure::Board)?;
    let (unit, Some(next)) = next(board, &parts.flow, unit).await? else {
        return Ok(Taking::Nothing);
    };
    let Some(arrived) = read(&next)? else {
        return Ok(Taking::Unknown(next.number));
    };
    // The look ends here, so that what the taking reads next it reads while it holds no other connection.
    finish(board, unit).await.map_err(Failure::Board)?;
    // Each is boxed, so that a beat's future, which holds this one, stays small.
    match arrived {
        Arrived::Delivery(delivery) => {
            Box::pin(delivery::taken(parts, lease, next.number, &delivery)).await
        }
        Arrived::Consent(told) => {
            Box::pin(consent::taken(parts, lease, next.number, told.consent)).await
        }
        Arrived::Attempt(_) => Box::pin(attempt_taken(parts, lease)).await,
    }
}

/// Takes the next arrival, which the look found to tell of an attempt, by the policy in force, as [`take_once`] says.
///
/// # Errors
///
/// As [`take_once`] fails once its look ended.
async fn attempt_taken<B, F, T, E, A, S>(
    parts: &EngineParts<B, F, T, E, A, S>,
    lease: LeaseNumber,
) -> Result<Taking, Failure>
where
    B: Inbox,
    F: flow_ports::Store<Unit = B::Unit>,
    T: Attempts<Unit = B::Unit>,
    A: access::Store,
{
    let judged = judged(&parts.board, &parts.access).await;
    let Some((judging, unit)) = judged.map_err(Failure::Board)? else {
        return Ok(Taking::Overtaken);
    };
    taken_by(parts, &judging, lease, unit).await
}

/// Takes the next arrival in `unit`, which reads the policy of `judging` as the last kept, as [`take_once`] says. The look found one, which only an engine of a later lease can have taken since.
///
/// # Errors
///
/// As [`take_once`] fails in its unit.
async fn taken_by<B, F, T, E, A, S>(
    parts: &EngineParts<B, F, T, E, A, S>,
    judging: &Judging,
    lease: LeaseNumber,
    unit: B::Unit,
) -> Result<Taking, Failure>
where
    B: Inbox,
    F: flow_ports::Store<Unit = B::Unit>,
    T: Attempts<Unit = B::Unit>,
{
    let (board, flow, attempts) = (&parts.board, &parts.flow, &parts.attempts);
    let (unit, Some(next)) = next(board, flow, unit).await? else {
        return Ok(Taking::Nothing);
    };
    let (arrival, last) = (next.number, Taken::new(next.number.get()));
    let told = match read(&next)? {
        Some(Arrived::Attempt(told)) => told,
        Some(Arrived::Delivery(_) | Arrived::Consent(_)) => return Ok(Taking::Overtaken),
        None => return Ok(Taking::Unknown(arrival)),
    };
    let attempt = told.attempt_ref();
    let card = attempt.card;
    let Some((unit, held)) = free(board, unit, card).await.map_err(Failure::Board)? else {
        return Ok(Taking::PassedOver(card));
    };
    let held = match locked(held, card)? {
        Locked::Card(held) => held,
        Locked::Left(_) => return Ok(Taking::Newer(arrival)),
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
    let unit = take_arrival(board, unit, arrival).await;
    let mut unit = unit.map_err(Failure::Board)?;
    let kept = kept.iter().find(|kept| kept.attempt == attempt);
    let gone = match &told {
        AttemptArrival::Ended(_) | AttemptArrival::Gone(_) | AttemptArrival::Return(_) => {
            kept.is_some_and(|kept| kept.is != Attempt::Offered)
        }
        AttemptArrival::Claimed(_) | AttemptArrival::Started(_) => false,
    };
    let line = owed(&run, told, kept);
    let unmarked = gone && line.is_none();
    if let Some(line) = line {
        unit = written(parts, unit, judging, &held, run, line).await?;
    }
    if gone {
        let removed = attempts.remove_gone(unit, attempt).await;
        unit = removed.map_err(Failure::Flow)?;
    }
    if unmarked {
        let due = flow.make_due(unit, &[card], at).await;
        unit = due.map_err(Failure::Flow)?;
    }
    let unit = flow.take_to(unit, last).await.map_err(Failure::Flow)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    Ok(Taking::Taken(last))
}

/// Returns the organisation's next arrival in `unit`, the first past the last that the engine took, or set aside, or none where the inbox holds none, and the unit. An arrival that was set aside is next again only once a person moved what the engine has taken back to before it. It locks nothing.
///
/// # Errors
///
/// [`Failure::Board`] or [`Failure::Flow`] where a store fails.
pub(super) async fn next<B, F>(
    board: &B,
    flow: &F,
    unit: B::Unit,
) -> Result<(B::Unit, Option<KeptArrival>), Failure>
where
    B: Inbox,
    F: flow_ports::Store<Unit = B::Unit>,
{
    let (unit, taken) = flow.taken(unit).await.map_err(Failure::Flow)?;
    let past = taken.map(numbered).transpose()?;
    let next = next_arrival(board, unit, past).await;
    next.map_err(Failure::Board)
}

/// Returns the last arrival taken as the board numbers it.
///
/// # Errors
///
/// [`Failure::Flow`] where the store keeps a number that no arrival has.
fn numbered(taken: Taken) -> Result<ArrivalNumber, Failure> {
    let number = taken.get();
    ArrivalNumber::new(number.get()).ok_or_else(|| {
        Failure::Flow(Flow::Corrupt(format!(
            "The last arrival taken, {number}, is past every arrival's number."
        )))
    })
}

/// Reads what `arrival` tells, through the published language's shape of its kind. None where it is of a kind that this program does not know.
///
/// # Errors
///
/// [`Failure::Board`] where its body does not read, which the failure says by its number, and quotes nothing of.
fn read(arrival: &KeptArrival) -> Result<Option<Arrived>, Failure> {
    let read = match &arrival.kind {
        Open::Known(kind) => kind.arrived(&arrival.body),
        Open::Unknown(_) => return Ok(None),
    };
    read.map(Some).map_err(|_| {
        Failure::Board(board_application::Failure::Corrupt(format!(
            "The body of the arrival {} does not read.",
            arrival.number.get()
        )))
    })
}

/// Returns the line that `told` owes the log of the card whose run is `run`, where it owes one: `kept` is the attempt that it tells of, where the store keeps it still.
fn owed(run: &Run, told: AttemptArrival, kept: Option<&KeptAttempt>) -> Option<TurnLine> {
    let turn = &run.turn;
    let AttemptRef {
        card: _,
        turn: number,
        attempt,
    } = told.attempt_ref();
    let gone = match told {
        AttemptArrival::Claimed(claimed) => {
            let claimed = AttemptClaimed {
                turn: number,
                attempt,
                pool: claimed.pool,
                runner: claimed.runner,
            };
            return claim_line(turn, claimed).map(TurnLine::Claimed);
        }
        AttemptArrival::Started(_) => {
            let heard = AttemptStarted {
                turn: number,
                attempt,
            };
            return heard_line(turn, heard).map(TurnLine::Heard);
        }
        AttemptArrival::Ended(ended) => ended_line(turn, &ended, kept, given(run)),
        AttemptArrival::Gone(gone) => match gone.how {
            Some(how) => lost_line(turn, number, attempt, how, kept),
            None => gone_line(turn, number, attempt, Afterwards::Stopped, kept),
        },
        AttemptArrival::Return(returned) => lost_line(turn, number, attempt, returned.how, kept),
    };
    gone.map(|line| match line {
        GoneLine::Lost(lost) => TurnLine::Lost(lost),
        GoneLine::Ended(ended) => TurnLine::Ended(ended),
    })
}

/// Returns the last line (of the log) that the program knows was given to the attempt that `run` has running: the start of its turn, which was begun on the lines before it. A read of the card tells its turn a later one, of which nothing is kept. None where no turn runs, whose attempts owe no line.
fn given(run: &Run) -> Option<Seq> {
    match &run.turn {
        Turn::Running(running) => Some(running.start),
        Turn::Settled(_) => None,
    }
}

/// Writes `line` on `card`, whose run before it is `run`, as the platform's actor of `parts`, and then moves the card for `begun` where that is its next step, and never where the policy of `judging` states no board of the card's, nor while the organisation is paused, whose pause stops the turn first; returns the unit.
///
/// # Errors
///
/// As [`take_once`] fails where a line is written.
async fn written<B: Inbox, F, T: Attempts<Unit = B::Unit>, E, A, S>(
    parts: &EngineParts<B, F, T, E, A, S>,
    unit: B::Unit,
    judging: &Judging,
    card: &Card,
    run: Run,
    line: TurnLine,
) -> Result<B::Unit, Failure> {
    let (board, platform) = (&parts.board, parts.actor);
    let (unit, card, entries) = line_told(board, unit, judging, platform, card, line).await?;
    let Some(card) = card else {
        return Ok(unit);
    };
    let paused = parts.attempts.pause_line(unit).await;
    let (unit, paused) = paused.map_err(Failure::Flow)?;
    let Some(situation) = situation(&card, judging, paused) else {
        return Ok(unit);
    };
    let run = entries.iter().fold(run, fold);
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    let to = match judge(&run, &situation, at).step {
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
            cause: _,
        }
        | Step::Wait { until: _ }
        | Step::Unanswered { consult: _ }
        | Step::HandOn { turn: _ }
        | Step::Retire
        | Step::Begin(_) => return Ok(unit),
    };
    let why = Why::Begun;
    let command = PlatformCommand::Move { to, why };
    moved(board, unit, judging, platform, &card, command).await
}
