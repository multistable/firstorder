// SPDX-License-Identifier: Apache-2.0
//! The engine advances a card that is due: it writes what the beat's reading of its pulls owes the card's log, takes the one step that the flow decides of the card, where nothing holds it back, and keeps when the card is next due.

mod aside;
mod ordering;
mod signing;
mod stepping;
mod taking;

use std::num::NonZeroU16;

use board_application::{
    Act, Busy, Card, Decision, Gate as BoardGate, Judging, Locking, Read, Store, access, act,
    begin, finish, gate, in_effect, lines, lock_if_free, now, platform_moves_open, read_judging,
    still_in_force,
};
use flow_domain::{
    Decided, Gate, LeaseNumber, Looked, Run, Situation, Step, fold, next_read, next_step,
};
use flow_ports::{Attempts, Failure as Flow};
use landing_application::Failed;
use wire::Time;
use wire::access::Signatures;
use wire::board::{CardId, LinkId, Role, Why};
use wire::flow::{AttemptRef, Ending, TurnNumber};
use wire::landing::PullState;
use wire::policy::Stops;

use crate::look::due_links;
use crate::{EngineParts, Failure, Reading};

pub use aside::keep_untaken;
pub use taking::{Taking, take_once};

use stepping::Stepping;

/// What one advance of a card did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Advanced {
    /// The card was moved by the platform's move into `to`, for `why`, and is due at the time for its read, where a link of it is still due one, or at no time: the move's own line makes it due again.
    Moved {
        /// The role that the card entered.
        to: Role,
        /// The platform's code for the move.
        why: Why,
    },
    /// The card waits until `until`, or for a line (of the log) where none, and is next due at the earlier of that time and the time for its read, where a link of it is still due one.
    Waits {
        /// When it is next due.
        until: Option<Time>,
    },
    /// The card is closed and owes nothing: its run is retired, and the card is due at no time, whatever its links.
    Retired,
    /// The step was one of the card's turn, and was taken, as this says: the card is due at the time for its read, where a link of it is still due one, or at no time, since the step's own line makes it due again; but once the next attempt of a turn is offered, or its claim lapsed, which write no line, it is due as a wait is.
    Turned(Turned),
    /// Something holds the step back: it wrote no line of its own and changed nothing more of the card, which keeps the lines of the reading, and is due at the time for its read, where a link of it is still due one, or at no time.
    Left {
        /// The step.
        step: Step,
        /// What holds it back.
        why: Unable,
    },
    /// The card holds a line that a newer program wrote, of `kind` in the shape `v`, so this program reads nothing of it: nothing changed, and the card is due at no time.
    Newer {
        /// The line's kind.
        kind: String,
        /// The shape of its kind that the line was written in.
        v: NonZeroU16,
    },
    /// The policy in force states no board of the card's, so the board judges nothing of it: nothing changed, and the card is due at no time.
    Unjudged,
    /// The lease is no longer the engine's: a later one was claimed. Nothing of the unit was kept that found it so: where that was the unit that keeps an offer's signature, the step before it was kept, and the offer waits, unsigned, for the engine that has the lease.
    Superseded,
    /// A policy was kept after each of the advance's two reads of the policy in force, before its unit read it as the last kept, so it acted by neither: nothing was kept, and the card stays due as it was, for the next beat.
    Overtaken,
    /// Another unit holds the card's lock, for which the engine does not wait; or, where the loop answers it, another unit held the head of the organisation's log as an earlier card of the beat was advanced, and the loop never came to this one. Nothing was kept, and the card stays due, and failing since, as it was, for a later beat. It is no failure, and the loop tells it each time, apart from the failures.
    PassedOver,
}

/// What the engine did of a card's turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turned {
    /// The turn began, and this attempt of it, its first, is offered.
    Began(AttemptRef),
    /// The turn that runs goes on with this attempt, its next, which is offered: the one before is known to be gone.
    Offered(AttemptRef),
    /// The claim of this attempt, which its pool was last heard to hold fifteen minutes ago or more, lapsed: the attempt is asked to go.
    Lapsed(AttemptRef),
    /// The turn is stopping: this attempt of it, which a pool claimed, is asked to go.
    Stopping(AttemptRef),
    /// The turn whose attempt this is ended, stopped or past its limit.
    Ended(AttemptRef, Ending),
    /// The card is handed on, as the end of this turn owed.
    HandedOn(TurnNumber),
}

/// What holds back the beginning of a turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unable {
    /// The organisation is paused.
    Paused,
    /// The organisation has no pool.
    NoPool,
    /// An attempt of an earlier turn of the card is not known to be gone. The card is made due again as it is.
    AttemptStands,
}

/// Advances `card` for the engine whose lease is numbered `lease`, on `parts`, those of the card's organisation, as its platform's actor, under the policy in force: the last that the board's store kept, which it reads first, as a door reads it for each request, with each person by the actor that access keeps for them, so that a policy kept since the engine started judges the advance. Then, in one unit that reads that policy as the last kept, the policy and the unit read once more where another was kept between the two, and fenced for that lease, with what the beat read of its pulls, `reading`, it locks the card and the card's attempts, folds every line of it into its run, writes the state that the reading owes the card's log of each link that the unit finds due a read and that the reading reached, as the platform's, and folds those lines too; fills its situation from the board's reading of the card, the board's offer of the platform's moves among it, and takes the step that the flow decides at the unit's time, where nothing holds it back. Where a link of the card is still due a read once those lines are folded, the card has a time for its read, as [`next_read`] says. A move of the platform's is sent as the platform's command, in the unit, on the card as the lines of the reading left it, and the card is due at the time for its read; a wait is due at the earlier of its own time and the time for its read; a retired run is due at no time, whatever its links; and any other step, taken or held back, is due at the time for its read. Each is due at no time where it has neither. One step a unit: a move's own line makes the card due again, and the next advance takes the next step. Where a policy was kept again between the second read and its unit, it acts by none, keeps nothing, and answers [`Advanced::Overtaken`]: the card stays due for the next beat. Where another unit holds the card's lock, it waits for none, keeps nothing, and answers [`Advanced::PassedOver`].
///
/// A turn begins with the offer of its first attempt, and goes on with that of its next once the one before is known to be gone, each with its work order, to the pool that [`Attempts::offer_to`] says. A claim that was not heard of for fifteen minutes lapses, which no line says: a card whose attempt a pool holds is due when that claim would lapse, and the look there marks it, or waits on where the claim was heard of since. A stop withdraws an offer that no pool claimed, which ends the turn, and asks a claimed attempt to go; the turn's limit ends it whatever became of its attempts; and a turn that ended lost or at its limit hands its card on. What holds the beginning of a turn back leaves it, and is answered so: [`Unable`] says which.
///
/// The work order of an offer that no pool claimed is signed by the engine's key once the unit is kept, in no unit, and its signature is kept in a second unit, fenced for the same lease: no claim finds the offer before. A card whose offer stands is due an hour before its order's last time at the latest, and the advance then writes the order anew, with a last time a day on, and signs it.
///
/// A card moves into working for `begun` as its turn's first claim is taken, in the unit of that claim, as [`take_once`] says; where it did not then, as where the board did not offer the move, it does here once the board does.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store fails, or access's as the board's store words the same case, or the store keeps no policy, or one that does not read; [`Failure::HeadBusy`] where another unit holds the head of the organisation's log for longer than the lock is waited for, as a line is written on the card; [`Failure::Flow`] where the flow's store fails, but for a later lease, which answers [`Advanced::Superseded`]; [`Failure::NoSuchCard`] where the board holds no card `card`, which only a due time kept wrongly names here; [`Failure::Refused`] where the board refuses a move that it offered in the same unit, which it cannot while its offer holds, since the move is sent as offered and the card stays locked from the offer's reading to the move; and [`Failure::NoSignature`] where the work order of an offer was not signed. That last leaves what the step kept, and so does a store that fails once the step's unit is kept; of any other, nothing of the unit is kept, but where the connection went while the unit finished, which leaves it unknown whether the unit was kept, as [`Store::finish`] says.
pub async fn advance<B, F, T, A, S>(
    parts: &EngineParts<B, F, T, A, S>,
    lease: LeaseNumber,
    card: CardId,
    reading: &Reading,
) -> Result<Advanced, Failure>
where
    B: Store,
    F: flow_ports::Store<Unit = B::Unit>,
    T: Attempts<Unit = B::Unit>,
    A: access::Store,
    S: Signatures,
{
    let (board, flow) = (&parts.board, &parts.flow);
    let judged = judged(board, &parts.access).await;
    let Some((judging, unit)) = judged.map_err(Failure::Board)? else {
        return Ok(Advanced::Overtaken);
    };
    let Some((unit, read)) = free(board, unit, card).await.map_err(Failure::Board)? else {
        return Ok(Advanced::PassedOver);
    };
    let attempts = parts.attempts.lock_attempts(unit, card).await;
    let (unit, kept) = attempts.map_err(Failure::Flow)?;
    let unit = match flow.fence(unit, lease).await {
        Ok(unit) => unit,
        Err(Flow::Superseded) => return Ok(Advanced::Superseded),
        Err(failure) => return Err(Failure::Flow(failure)),
    };
    let held = match locked(read, card)? {
        Locked::Card(held) => held,
        Locked::Left(advanced) => return left_alone(board, flow, unit, card, advanced).await,
    };
    let (unit, entries) = lines(board, unit, card).await.map_err(Failure::Board)?;
    let run = entries.iter().fold(Run::default(), fold);
    if situation(&held, &judging).is_none() {
        return left_alone(board, flow, unit, card, Advanced::Unjudged).await;
    }
    let due: Vec<LinkId> = due_links(&held, &run).map(|link| link.link).collect();
    let looked = looked(reading, &due);
    let (unit, held, run) = match owed(reading, &due, &run).as_slice() {
        [] => (unit, held, run),
        owed => {
            let found = Act::Found {
                card: &held,
                found: owed,
                actor: parts.actor,
            };
            let (unit, acted) = act(board, unit, &judging, found).await.map_err(unwritten)?;
            let acted = acted.map_err(Failure::Refused)?;
            let run = acted.entries.iter().fold(run, fold);
            (unit, acted.card.map_or(held, Box::new), run)
        }
    };
    let Some(situation) = situation(&held, &judging) else {
        return left_alone(board, flow, unit, card, Advanced::Unjudged).await;
    };
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    let read = due_links(&held, &run).next().map(|_| next_read(looked, at));
    let stepping = Stepping {
        parts,
        judging: &judging,
        card: &held,
        run: &run,
        kept: &kept,
        at,
    };
    let step = next_step(&run, &situation, at);
    let (unit, due, advanced) = stepping.take(unit, step, read).await?;
    let (unit, to_sign) = signing::settled(parts, unit, card, at, &kept, due).await?;
    finish(board, unit).await.map_err(Failure::Board)?;
    match to_sign {
        Some(to_sign) => signing::sign(parts, lease, to_sign, advanced).await,
        None => Ok(advanced),
    }
}

/// Returns the failure of an act on the card whose lock the unit holds, `failure`: a busy store is a busy head of the organisation's log, since the unit has its connection and the card's lock already, and the head's is the one lock that an act still waits for.
fn unwritten(failure: board_application::Failure) -> Failure {
    match failure {
        board_application::Failure::Busy(Busy::NotGiven) => Failure::HeadBusy,
        failure @ (board_application::Failure::Busy(Busy::NumberTaken)
        | board_application::Failure::Lost
        | board_application::Failure::Raced
        | board_application::Failure::Misused(_)
        | board_application::Failure::Unread(_)
        | board_application::Failure::Corrupt(_)) => Failure::Board(failure),
    }
}

/// The card that the lock read, or the answer of one that this program reads nothing of.
#[derive(Debug, PartialEq)]
enum Locked {
    /// The card, as the board reads it.
    Card(Box<Card>),
    /// The answer of a card that holds a line of a newer program's.
    Left(Advanced),
}

/// Returns the policy in force, read as a door reads it, and a unit begun that reads it as the last kept, so that an advance, a taking, or whoever makes a pool, acts by the policy that its unit holds. Where a policy was kept between the read and the unit, the unit is dropped and both are read once more; none where one was kept again between the second read and its unit, and its caller acts by neither. The policy is read outside the unit, so that the unit never asks the store for a second connection while it holds its first.
///
/// # Errors
///
/// The board's store's failure, or access's as the board's store words the same case.
pub(crate) async fn judged<B: Store, A: access::Store>(
    board: &B,
    access: &A,
) -> Result<Option<(Judging, B::Unit)>, board_application::Failure> {
    for _ in 0..2 {
        let judging = read_judging(board, access).await?;
        let unit = begin(board).await?;
        let (unit, in_force) = still_in_force(board, unit, &judging).await?;
        if in_force {
            return Ok(Some((judging, unit)));
        }
    }
    Ok(None)
}

/// Locks `card` in `unit` where no other unit holds its lock, and returns the unit with what the lock read, none where the board holds no such card. None, the unit dropped, where another unit holds the lock: it waits for no other.
///
/// # Errors
///
/// The board's store's failure, never one for a lock that another unit holds.
async fn free<B: Store>(
    board: &B,
    unit: B::Unit,
    card: CardId,
) -> Result<Option<(B::Unit, Option<Read>)>, board_application::Failure> {
    Ok(match lock_if_free(board, unit, card).await? {
        Locking::Locked(unit, read) => Some((unit, Some(read))),
        Locking::NoCard(unit) => Some((unit, None)),
        Locking::Elsewhere(_) => None,
    })
}

/// Returns what the lock of `card` read, `read`: the card, or the answer of a card that holds a line of a newer program's.
///
/// # Errors
///
/// [`Failure::NoSuchCard`] where the board holds no card `card`.
fn locked(read: Option<Read>, card: CardId) -> Result<Locked, Failure> {
    match read {
        None => Err(Failure::NoSuchCard(card)),
        Some(Read::Newer { board: _, kind, v }) => Ok(Locked::Left(Advanced::Newer { kind, v })),
        Some(Read::Card(held)) => Ok(Locked::Card(held)),
    }
}

/// Leaves `card` alone in `unit`, due at no time, keeps the unit, and answers `advanced`.
///
/// # Errors
///
/// [`Failure::Board`] or [`Failure::Flow`] where a store fails.
async fn left_alone<B, F>(
    board: &B,
    flow: &F,
    unit: B::Unit,
    card: CardId,
    advanced: Advanced,
) -> Result<Advanced, Failure>
where
    B: Store,
    F: flow_ports::Store<Unit = B::Unit>,
{
    let unit = flow
        .keep_due(unit, card, None)
        .await
        .map_err(Failure::Flow)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    Ok(advanced)
}

/// Returns what `reading` is, judged against `due`, the links that the unit finds due a read.
fn looked(reading: &Reading, due: &[LinkId]) -> Looked {
    match reading {
        Reading::Unread { until } => Looked::Unread { until: *until },
        Reading::Read(read) => match read.failed() {
            Some(failed) => Looked::Failed {
                named: match failed {
                    Failed::Limited { until } => Some(until),
                    Failed::Refused | Failed::Unreachable | Failed::Unreadable => None,
                },
            },
            None if due.iter().all(|link| read.reached(link)) => Looked::Reached,
            None => Looked::Short,
        },
    }
}

/// Returns the state that `reading` owes the card's log of each of `due` that it reached, given what `run` holds of its pull, in the order of `due`.
fn owed(reading: &Reading, due: &[LinkId], run: &Run) -> Vec<(LinkId, PullState)> {
    match reading {
        Reading::Unread { until: _ } => Vec::new(),
        Reading::Read(read) => due
            .iter()
            .filter(|link| read.reached(link))
            .filter_map(|link| Some((*link, read.owed(link, run.pulls.get(link))?)))
            .collect(),
    }
}

/// Returns the situation of `card` as the board reads it under the policy in force, `judging`: its role, its holder, whether it is closed, whether a tag in effect on it holds its turns, by the hold that the policy writes of it, its decision, its word on the gate, and the platform's moves that the board offers on it. None where the policy states no board of the card's.
fn situation(card: &Card, judging: &Judging) -> Option<Situation> {
    let gate = match gate(card, judging)? {
        BoardGate::Gated => Gate::Gated,
        BoardGate::Ungated => Gate::Ungated,
        BoardGate::Untyped => Gate::Untyped,
    };
    let decided = match card.decision {
        Decision::Awaited => Decided::Awaited,
        Decision::Accepted { brief_revision: _ } => Decided::Yes,
        Decision::Declined => Decided::No,
    };
    let turns_held = in_effect(card.tags.values(), &judging.tags)
        .any(|(_, declared)| declared.hold.is_some_and(|hold| hold.what == Stops::Turns));
    Some(Situation {
        role: card.role.clone(),
        holder: card.holder.clone(),
        closed: card.closed.is_some(),
        turns_held,
        decided,
        gate,
        offered: platform_moves_open(card),
    })
}

#[cfg(test)]
mod tests;
