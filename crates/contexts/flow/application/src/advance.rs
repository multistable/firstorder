// SPDX-License-Identifier: Apache-2.0
//! The engine advances a card that is due: it writes what the beat's reading of its pulls owes the card's log, takes the one step that the flow decides of the card, where the program can take it, and keeps when the card is next due.

use std::num::NonZeroU16;

use board_application::{
    Act, Card, Decision, Gate as BoardGate, Judging, Read, Store, act, begin, finish, gate,
    in_effect, lines, lock, now, platform_moves_open,
};
use flow_domain::{
    Decided, Gate, LeaseNumber, Looked, Run, Situation, Step, due_a_read, fold, next_read,
    next_step,
};
use flow_ports::Failure as Flow;
use landing_application::Failed;
use wire::Time;
use wire::board::{ActorId, CardId, LinkId, LinkKind, PlatformCommand, Role, Why};
use wire::landing::PullState;
use wire::policy::{Stops, Tags};

use crate::{Failure, Reading};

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
    /// The step is one that the program cannot take yet: it wrote no line of its own and changed nothing more of the card, which keeps the lines of the reading, and is due at the time for its read, where a link of it is still due one, or at no time.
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

/// Advances `card` for the engine whose lease is numbered `lease`, in one unit fenced for that lease, with what the beat read of its pulls, `reading`: locks the card, folds every line of it into its run, writes the state that the reading owes the card's log of each link that the unit finds due a read and that the reading reached, as the platform's, and folds those lines too; fills its situation from the board's reading of the card, the board's offer of the platform's moves among it, and takes the step that the flow decides at the unit's time, where the program can take it. Where a link of the card is still due a read once those lines are folded, the card has a time for its read, as [`next_read`] says. A move of the platform's is sent as the platform's command, in the unit, on the card as the lines of the reading left it, and the card is due at the time for its read; a wait is due at the earlier of its own time and the time for its read; a retired run is due at no time, whatever its links; and a step that the program cannot take is due at the time for its read. Each is due at no time where it has neither. One step a unit: a move's own line makes the card due again, and the next advance takes the next step.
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
    reading: &Reading,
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
    if situation(&held, platform).is_none() {
        return left_alone(board, flow, unit, card, Advanced::Unjudged).await;
    }
    let due = due_links(&held, &run);
    let looked = looked(reading, &due);
    let (unit, held, run) = match owed(reading, &due, &run).as_slice() {
        [] => (unit, held, run),
        owed => {
            let found = Act::Found {
                card: &held,
                found: owed,
                actor: platform.actor,
            };
            let (unit, acted) = act(board, unit, platform.judging, found)
                .await
                .map_err(Failure::Board)?;
            let acted = acted.map_err(Failure::Refused)?;
            let run = acted.entries.iter().fold(run, fold);
            (unit, acted.card.map_or(held, Box::new), run)
        }
    };
    let Some(situation) = situation(&held, platform) else {
        return left_alone(board, flow, unit, card, Advanced::Unjudged).await;
    };
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    let read = (!due_links(&held, &run).is_empty()).then(|| next_read(looked, at));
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
            (unit, read, Advanced::Moved { to, why })
        }
        Step::Wait { until } => (unit, earliest(until, read), Advanced::Waits { until }),
        Step::Retire => (unit, None, Advanced::Retired),
        Step::Stop {
            turn: _,
            attempt: _,
        }
        | Step::Begin(_) => (unit, read, left(step, Unable::NoRunner)),
        Step::HandOn { turn: _ } => (unit, read, left(step, Unable::NoHandOn)),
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

/// Returns the links of `card` that are due a read, by what `run` holds of each one's pull: its live links of the kind `pull`, as [`due_a_read`] says.
fn due_links(card: &Card, run: &Run) -> Vec<LinkId> {
    let pull = LinkKind::pull();
    card.links
        .values()
        .filter(|link| link.kind == pull && due_a_read(run, &link.link))
        .map(|link| link.link)
        .collect()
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

/// Returns the earlier of `one` and `other`, either where the other is none.
fn earliest(one: Option<Time>, other: Option<Time>) -> Option<Time> {
    match (one, other) {
        (Some(one), Some(other)) => Some(one.min(other)),
        (one, None) => one,
        (None, other) => other,
    }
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
