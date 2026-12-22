// SPDX-License-Identifier: Apache-2.0
//! The engine advances a card that is due: it takes the one step that the flow decides of the card, where the program can take it, and keeps when the card is next due.

use std::num::NonZeroU16;

use board_application::{
    Act, Card, Decision, Gate as BoardGate, Judging, Read, Store, act, begin, finish, gate,
    in_effect, lines, lock, now, platform_moves_open,
};
use flow_domain::{Decided, Gate, LeaseNumber, Run, Situation, Step, fold, next_step};
use flow_ports::Failure as Flow;
use wire::Time;
use wire::board::{ActorId, CardId, PlatformCommand, Role, Why};
use wire::policy::{Stops, Tags};

use crate::Failure;

/// What the platform acts under as the engine advances a card: its actor, and the policy in force as its caller holds it.
#[derive(Clone, Copy, Debug)]
pub struct Platform<'a> {
    /// The platform's actor, which the platform's moves are made by.
    pub actor: ActorId,
    /// The policy that judges the platform's commands and reads the card's gate and tags.
    pub judging: &'a Judging,
    /// The policy's declared tags as written, whose holds say whether a tag stops the card's turns.
    pub tags: &'a Tags,
}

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
    /// The card waits, and is next due at `until`, or at no time where it waits for a line (of the log).
    Waits {
        /// When it is next due.
        until: Option<Time>,
    },
    /// The card is closed and owes nothing: its run is retired, and the card is due at no time.
    Retired,
    /// The step is one that the program cannot take yet: nothing of the card changed, no line was written, and the card is due at no time.
    Left {
        /// The step.
        step: Step,
        /// Why the program cannot take it.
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
    /// The lease is no longer the engine's: a later one was claimed. Nothing of the unit was kept.
    Superseded,
}

/// Why the program cannot take a step yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unable {
    /// No runner runs turns: stopping a turn and beginning one are its.
    NoRunner,
    /// Nothing writes the flow's own lines yet, and handing a card on is one.
    NoHandOn,
}

/// Advances `card` for the engine whose lease is numbered `lease`, in one unit fenced for that lease: locks the card, folds every line of it into its run, fills its situation from the board's reading of the card, the board's offer of the platform's moves among it, and takes the step that the flow decides at the unit's time, where the program can take it. A move of the platform's is sent as the platform's command, in the unit; a wait keeps its time as the card's due time; any other step leaves the card due at no time. One step a unit: a move's own line makes the card due again, and the next advance takes the next step.
///
/// No slot is free for a card while no runner runs, so no card moves into working for `begun`: a step that the program cannot take is left, and answered so.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store fails; [`Failure::Flow`] where the flow's store fails, but for a later lease, which answers [`Advanced::Superseded`]; [`Failure::NoSuchCard`] where the board holds no card `card`, which only a due time kept wrongly names; and [`Failure::Refused`] where the board refuses a move that it offered in the same unit, which it cannot while its offer holds, since the move is sent as offered and the card stays locked from the offer's reading to the move. Nothing of the unit is kept then.
pub async fn advance<B, F>(
    board: &B,
    flow: &F,
    platform: Platform<'_>,
    lease: LeaseNumber,
    card: CardId,
) -> Result<Advanced, Failure>
where
    B: Store,
    F: flow_ports::Store<Unit = B::Unit>,
{
    let unit = begin(board).await.map_err(Failure::Board)?;
    let (unit, read) = lock(board, unit, card).await.map_err(Failure::Board)?;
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
    let Some(situation) = situation(&held, platform) else {
        return left_alone(board, flow, unit, card, Advanced::Unjudged).await;
    };
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    let step = next_step(&run, &situation, at);
    let (unit, due, advanced) = match step {
        Step::Move { to, why } => {
            let moving = Act::Platform {
                card: &held,
                command: PlatformCommand::Move { to, why },
                actor: platform.actor,
            };
            let (unit, acted) = act(board, unit, platform.judging, moving)
                .await
                .map_err(Failure::Board)?;
            acted.map_err(Failure::Refused)?;
            (unit, None, Advanced::Moved { to, why })
        }
        Step::Wait { until } => (unit, until, Advanced::Waits { until }),
        Step::Retire => (unit, None, Advanced::Retired),
        Step::Stop {
            turn: _,
            attempt: _,
        }
        | Step::Begin(_) => (unit, None, left(step, Unable::NoRunner)),
        Step::HandOn { turn: _ } => (unit, None, left(step, Unable::NoHandOn)),
    };
    let unit = flow
        .keep_due(unit, card, due)
        .await
        .map_err(Failure::Flow)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    Ok(advanced)
}

/// The card that the lock read, or the answer of one that this program reads nothing of.
#[derive(Debug, PartialEq)]
enum Locked {
    /// The card, as the board reads it.
    Card(Box<Card>),
    /// The answer of a card that holds a line of a newer program's.
    Left(Advanced),
}

/// Returns what the lock of `card` read, `read`: the card, or the answer of a card that holds a line of a newer program's.
///
/// # Errors
///
/// [`Failure::NoSuchCard`] where the board holds no card `card`.
fn locked(read: Option<Read>, card: CardId) -> Result<Locked, Failure> {
    match read {
        None => Err(Failure::NoSuchCard(card)),
        Some(Read::Newer { kind, v }) => Ok(Locked::Left(Advanced::Newer { kind, v })),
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

/// Returns the answer of `step`, left since the program cannot take it, for `why`.
const fn left(step: Step, why: Unable) -> Advanced {
    Advanced::Left { step, why }
}

/// Returns the situation of `card` as the board reads it under the policy that `platform` holds: its role, its holder, whether a tag in effect on it stops its turns, its decision, its word on the gate, and the platform's moves that the board offers on it. No slot is free while no runner runs. None where the policy states no board of the card's.
fn situation(card: &Card, platform: Platform<'_>) -> Option<Situation> {
    let gate = match gate(card, platform.judging)? {
        BoardGate::Gated => Gate::Gated,
        BoardGate::Ungated => Gate::Ungated,
        BoardGate::Untyped => Gate::Untyped,
    };
    let decided = match card.decision {
        Decision::Awaited => Decided::Awaited,
        Decision::Accepted { brief_revision: _ } => Decided::Yes,
        Decision::Declined => Decided::No,
    };
    let turns_held = in_effect(card.tags.values(), &platform.judging.tags).any(|(name, _)| {
        platform
            .tags
            .tag
            .get(name)
            .and_then(|tag| tag.hold)
            .is_some_and(|hold| hold.what == Stops::Turns)
    });
    Some(Situation {
        role: card.role.clone(),
        holder: card.holder.clone(),
        turns_held,
        decided,
        gate,
        offered: platform_moves_open(card),
        slot_free: false,
    })
}

#[cfg(test)]
mod tests;
