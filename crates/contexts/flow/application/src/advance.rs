// SPDX-License-Identifier: Apache-2.0
//! The engine advances a card that is due: it takes the one step that the flow decides of the card, where nothing holds it back, and keeps when the card is next due, and whether it owes the reading of its pulls.

mod aside;
mod consent;
mod delivery;
mod filling;
mod ordering;
mod signing;
mod stepping;
mod taking;
mod unsigned;
mod why;

use std::num::NonZeroU16;

use board_application::{
    Busy, Card, Judging, Locking, Read, Store, access, begin, finish, lines, lock_if_free, now,
    read_judging, still_in_force,
};
use flow_domain::{EffectKey, KeptEffect, LeaseNumber, Run, Step, fold, judge};
use flow_ports::{Attempts, Effects, Failure as Flow};
use wire::Time;
use wire::access::Signatures;
use wire::board::{CardId, ConsultId, Role, Why};
use wire::flow::{AttemptRef, Ending, TurnNumber};

use crate::perform::owe;
use crate::{EngineParts, Failure};

pub use aside::keep_untaken;
pub use delivery::Dropped;
pub use taking::{Taking, take_once};
pub use unsigned::{Looking, make_unsigned_due};
pub use why::{CardCalls, CardParts};

use filling::situation;
use stepping::Stepping;

/// What one advance of a card did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Advanced {
    /// The card was moved by the platform's move into `to`, for `why`, and is due at no time: the move's own line makes it due again.
    Moved {
        /// The role that the card entered.
        to: Role,
        /// The platform's code for the move.
        why: Why,
    },
    /// The card waits until `until`, when it is next due, or for a line (of the log) where none; or, where its turn goes on and its next attempt found no pool, for its organisation's first one before. Where a pause came as that attempt was to be offered, `until` is the unit's own time, and the card is due at once.
    Waits {
        /// When it is next due.
        until: Option<Time>,
    },
    /// The card is closed and owes nothing: its run is retired, and the card is due at no time and owes no reading of its pulls, whatever its links.
    Retired,
    /// The step was one of the card's turn, and was taken, as this says: the card is due at no time, since the step's own line makes it due again; but once the next attempt of a turn is offered, or its claim lapsed, which write no line, it is due as a wait is.
    Turned(Turned),
    /// Something holds the step back: it wrote no line and changed nothing of the card, which is due at no time, but once its organisation has a pool where it had none, or is resumed where it was paused.
    Left {
        /// The step.
        step: Step,
        /// What holds it back.
        why: Unable,
    },
    /// The card holds a line that a newer program wrote, of `kind` in the shape `v`, so this program reads nothing of it: nothing changed, and the card is due at no time and owes no reading of its pulls.
    Newer {
        /// The line's kind.
        kind: String,
        /// The shape of its kind that the line was written in.
        v: NonZeroU16,
    },
    /// The policy in force states no board of the card's, so the board judges nothing of it: nothing changed, and the card is due at no time and owes no reading of its pulls.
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
    /// This consult of the card went unanswered: the turn that was begun for it ended and left it standing, or the pool that the card's offers go to has no slot for one.
    Unanswered(ConsultId),
    /// The card is handed on, as the end of this turn owed.
    HandedOn(TurnNumber),
}

/// What holds back the beginning of a turn, or of the next attempt of one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unable {
    /// The organisation is paused. The card is due again once it is resumed.
    Paused,
    /// The organisation has no pool. The card is due again once it has one.
    NoPool,
    /// An attempt of an earlier turn of the card is not known to be gone. The card is made due again as it is.
    AttemptStands,
}

/// Advances `card` for the engine whose lease is numbered `lease`, on `parts`, those of the card's organisation, as its platform's actor, under the policy in force: the last that the board's store kept, which it reads first, as a door reads it for each request, with each person by the actor that access keeps for them, so that a policy kept since the engine started judges the advance. Then, in one unit that reads that policy as the last kept, the policy and the unit read once more where another was kept between the two, and fenced for that lease, it locks the card, the effect that reads its pulls and the card's attempts, folds every line of it into its run, fills its situation from the board's reading of the card, the board's offer of the platform's moves among it, and from whether the organisation is paused, and takes the step that the flow decides at the unit's time, where nothing holds it back. A move of the platform's is sent as the platform's command, in the unit; a wait is due at its own time; and a retired run, as any other step, taken or held back, is due at no time, but for what an offer that stands asks, as below. It asks the forge nothing: where a link of the card is due a read, as [`due_a_read`](flow_domain::due_a_read) says, and its run is not retired, the unit leaves the card owing the reading of its pulls, an effect that [`perform`](crate::perform) performs, due at once where the card owed none before or where the log holds no state yet of a link's pull; and else it leaves it owing none. One step a unit: a move's own line makes the card due again, and the next advance takes the next step. Where a policy was kept again between the second read and its unit, it acts by none, keeps nothing, and answers [`Advanced::Overtaken`]: the card stays due for the next beat. Where another unit holds the card's lock, it waits for none, keeps nothing, and answers [`Advanced::PassedOver`].
///
/// A turn begins with the offer of its first attempt, and goes on with that of its next once the one before is known to be gone, each with its work order, to the pool that [`Attempts::offer_to`] says. A claim that was not heard of for fifteen minutes lapses, which no line says: a card whose attempt a pool holds is due when that claim would lapse, and the look there marks it, or waits on where the claim was heard of since. A stop withdraws an offer that no pool claimed, which ends the turn, and asks a claimed attempt to go; the turn's limit ends it whatever became of its attempts; where the last turn's end owes its card's hand-on, as [`judge`] alone decides, the card is handed on; and where the turn that a consult began ended and the consult stands still, or the pool that it would be offered to has no slot for one, the consult goes unanswered. What holds the beginning of a turn back leaves it, and is answered so: [`Unable`] says which.
///
/// The work order of an offer that no pool claimed is signed by the engine's key once the unit is kept, in no unit, and its signature is kept in a second unit, fenced for the same lease: no claim finds the offer before. A card whose offer stands is due an hour before its order's last time at the latest, and the advance then writes the order anew, with a last time a day on, and signs it.
///
/// A card moves into working for `begun` as its turn's first claim is taken, in the unit of that claim, as [`take_once`] says; where it did not then, as where the board did not offer the move, it does here once the board does.
///
/// An offer that finds no pool is told to the store, at the unit's time, and the card is then due once its organisation has one, as [`Store::await_pool`](flow_ports::Store::await_pool) says, whatever time it is due at. A turn's beginning that a pause of the organisation keeps back is told so too, and the card is then due once the engine follows the line that resumes it, as [`Store::await_resume`](flow_ports::Store::await_resume) says. A pause stops the card's turn that goes, as a hold of turns on the card does, and the line that says so names the pause's own line as its cause, as it names the line that put such a hold on the card; any other stop names none. Where a pause comes only as that turn's next attempt is to be offered, the attempt is kept back and the card is due at once: the next advance stops the turn, or offers the attempt where the organisation was resumed by then.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store fails, or access's, by access's own code, in a unit of the board's, or the store keeps no policy, or one that does not read; [`Failure::HeadBusy`] where another unit holds the head of the organisation's log for longer than the lock is waited for, as a line is written on the card; [`Failure::Flow`] where the flow's store fails, but for a later lease, which answers [`Advanced::Superseded`]; [`Failure::NoSuchCard`] where the board holds no card `card`, which only a due time kept wrongly names here; [`Failure::Refused`] where the board refuses a move that it offered in the same unit, which it cannot while its offer holds, since the move is sent as offered and the card stays locked from the offer's reading to the move; and [`Failure::NoSignature`] where the work order of an offer was not signed. That last leaves what the step kept, and so does a store that fails once the step's unit is kept; of any other, nothing of the unit is kept, but where the connection went while the unit finished, which leaves it unknown whether the unit was kept, as [`Store::finish`] says.
pub async fn advance<B, F, T, E, A, S>(
    parts: &EngineParts<B, F, T, E, A, S>,
    lease: LeaseNumber,
    card: CardId,
) -> Result<Advanced, Failure>
where
    B: Store,
    F: flow_ports::Store<Unit = B::Unit>,
    T: Attempts<Unit = B::Unit>,
    E: Effects<Unit = B::Unit>,
    A: access::Store,
    S: Signatures,
{
    let (board, flow, effects) = (&parts.board, &parts.flow, &parts.effects);
    let judged = judged(board, &parts.access).await;
    let Some((judging, unit)) = judged.map_err(Failure::Board)? else {
        return Ok(Advanced::Overtaken);
    };
    let Some((unit, read)) = free(board, unit, card).await.map_err(Failure::Board)? else {
        return Ok(Advanced::PassedOver);
    };
    let effect = effects.lock_effect(unit, EffectKey::ReadPulls(card)).await;
    let (unit, reading) = effect.map_err(Failure::Flow)?;
    let attempts = parts.attempts.lock_attempts(unit, card).await;
    let (unit, kept) = attempts.map_err(Failure::Flow)?;
    let unit = match flow.fence(unit, lease).await {
        Ok(unit) => unit,
        Err(Flow::Superseded) => return Ok(Advanced::Superseded),
        Err(failure) => return Err(Failure::Flow(failure)),
    };
    let held = match locked(read, card)? {
        Locked::Card(held) => held,
        Locked::Left(advanced) => return left_alone(parts, unit, card, reading, advanced).await,
    };
    let (unit, entries) = lines(board, unit, card).await.map_err(Failure::Board)?;
    let run = entries.iter().fold(Run::default(), fold);
    let paused = parts.attempts.pause_line(unit).await;
    let (unit, paused) = paused.map_err(Failure::Flow)?;
    let Some(situation) = situation(&held, &judging, paused) else {
        return left_alone(parts, unit, card, reading, Advanced::Unjudged).await;
    };
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    let stepping = Stepping {
        parts,
        judging: &judging,
        card: &held,
        run: &run,
        kept: &kept,
        at,
    };
    let step = judge(&run, &situation, at).step;
    let retires = step == Step::Retire;
    let (unit, due, advanced) = stepping.take(unit, step).await?;
    let (unit, to_sign) = signing::settled(parts, unit, card, at, &kept, due).await?;
    let unit = if retires {
        disowned(effects, unit, reading.as_ref()).await?
    } else {
        let owed = owe(effects, unit, &held, &run, reading.as_ref(), at).await;
        owed.map_err(Failure::Flow)?
    };
    finish(board, unit).await.map_err(Failure::Board)?;
    match to_sign {
        Some(to_sign) => signing::sign(parts, lease, to_sign, advanced).await,
        None => Ok(advanced),
    }
}

/// Returns the failure of an act on the card whose lock the unit holds, `failure`: a busy store is a busy head of the organisation's log, since the unit has its connection and the card's lock already, and the head's is the one lock that an act still waits for.
pub(crate) fn unwritten(failure: board_application::Failure) -> Failure {
    match failure {
        board_application::Failure::Busy(Busy::NotGiven) => Failure::HeadBusy,
        failure @ (board_application::Failure::Busy(Busy::NumberTaken | Busy::Overtaken)
        | board_application::Failure::Lost
        | board_application::Failure::Raced
        | board_application::Failure::Misused(_)
        | board_application::Failure::Unread(_)
        | board_application::Failure::Corrupt(_)
        | board_application::Failure::AnotherStore {
            code: _,
            sentence: _,
        }) => Failure::Board(failure),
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

/// Returns the policy in force, read as a door reads it, and a unit begun that reads it as the last kept, so that an advance, a taking, the unit that begins a try of an effect, the one that settles it, or whoever makes a pool, acts by the policy that its unit holds. Where a policy was kept between the read and the unit, the unit is dropped and both are read once more; none where one was kept again between the second read and its unit, and its caller acts by neither. The policy is read outside the unit, so that the unit never asks the store for a second connection while it holds its first.
///
/// # Errors
///
/// The board's store's failure, or access's, by access's own code, in a unit of the board's.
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
pub(crate) async fn free<B: Store>(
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

/// Leaves `card` alone in `unit`, due at no time and owing no reading of its pulls, `reading`, keeps the unit, and answers `advanced`.
///
/// # Errors
///
/// [`Failure::Board`] or [`Failure::Flow`] where a store fails.
async fn left_alone<B, F, T, E, A, S>(
    parts: &EngineParts<B, F, T, E, A, S>,
    unit: B::Unit,
    card: CardId,
    reading: Option<KeptEffect>,
    advanced: Advanced,
) -> Result<Advanced, Failure>
where
    B: Store,
    F: flow_ports::Store<Unit = B::Unit>,
    E: Effects<Unit = B::Unit>,
{
    let kept = parts.flow.keep_due(unit, card, None).await;
    let unit = kept.map_err(Failure::Flow)?;
    let unit = disowned(&parts.effects, unit, reading.as_ref()).await?;
    let finished = finish(&parts.board, unit).await;
    finished.map_err(Failure::Board)?;
    Ok(advanced)
}

/// Removes `effect` in `unit`, where the card owes it, since it owes it no more.
///
/// # Errors
///
/// [`Failure::Flow`] where the store fails.
async fn disowned<E: Effects>(
    effects: &E,
    unit: E::Unit,
    effect: Option<&KeptEffect>,
) -> Result<E::Unit, Failure> {
    match effect {
        Some(effect) => effects.remove_effect(unit, effect).await,
        None => Ok(unit),
    }
    .map_err(Failure::Flow)
}

#[cfg(test)]
mod tests;
