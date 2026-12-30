// SPDX-License-Identifier: Apache-2.0
//! The effect that reads a card's pulls: whether the card owes it, what its look finds to ask the forge for, and what the reading owes the card's log. A repeat of it is safe, since a read changes nothing at the forge, and a state that the log holds already is not written again.

use board_application::{Act, Card, Judging, Read, Store, act, gate, lines};
use flow_domain::{EffectKind, KeptEffect, Looked, Run, due_a_read, fold, next_read};
use flow_ports::{Effects, Failure as Flow};
use landing_application::{Asking, Failed};
use wire::Time;
use wire::board::{CardId, LinkAdded, LinkId, LinkKind};
use wire::landing::PullState;

use super::Rest;
use crate::advance::unwritten;
use crate::{EngineParts, Failure};

/// How long, in seconds, the engine asks the forge nothing after an asking that the forge itself failed, where the forge named no time when it takes questions again: the rest, which bounds how often a forge that is away is asked, once a minute at most.
pub const REST_SECONDS: u32 = 60;

/// Returns when the forge's rest ends, after an asking settled at `at` that it failed, `failed`: at the time that the forge named, where it named one after `at`, and else [`REST_SECONDS`] after `at`, so that a limit whose named time has already passed rests the forge as one that named none.
#[must_use]
pub fn rest_until(failed: Failed, at: Time) -> Time {
    match failed {
        Failed::Limited { until } if until > at => until,
        Failed::Limited { until: _ }
        | Failed::Refused
        | Failed::Unreachable
        | Failed::Unreadable => at.plus_seconds(REST_SECONDS),
    }
}

/// Returns the links of `card` that are due a read, by what `run` holds of each one's pull: its live links of the kind `pull`, as [`due_a_read`] says, in the order of their ids.
fn due_links<'a>(card: &'a Card, run: &'a Run) -> impl Iterator<Item = &'a LinkAdded> {
    let pull = LinkKind::pull();
    card.links
        .values()
        .filter(move |link| link.kind == pull && due_a_read(run, &link.link))
}

/// Keeps in `unit`, at its time `at`, whether `card`, whose run is `run`, owes the reading of its pulls, given `kept`, the effect that it owes: it owes one while a link of it is due a read. One owed anew is due at once; and one that waits for its time is due at once where the log holds no state yet of a link's pull, as of one added since the last reading. The unit has locked the effect.
///
/// # Errors
///
/// The store's failure, as it is.
pub(crate) async fn owe<E: Effects>(
    effects: &E,
    unit: E::Unit,
    card: &Card,
    run: &Run,
    kept: Option<&KeptEffect>,
    at: Time,
) -> Result<E::Unit, Flow> {
    let mut due = due_links(card, run).peekable();
    let Some(kept) = kept else {
        return match due.peek() {
            Some(_) => effects.owe(unit, card.id, EffectKind::ReadPulls, at).await,
            None => Ok(unit),
        };
    };
    if due.peek().is_none() {
        return effects.remove_effect(unit, kept).await;
    }
    let unread = due.any(|link| !run.pulls.contains_key(&link.link));
    match kept.hurried(at).filter(|_| unread) {
        Some(hurried) => effects.keep_effect(unit, &hurried).await,
        None => Ok(unit),
    }
}

/// Returns what a try of the reading asks the forge for: the links of `card` that are due a read, by its whole log, given `read`, what `unit` read of the card as it locked it. None of a card that the board does not hold, or that holds a line of a newer program's.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store fails.
pub(super) async fn look<B: Store>(
    board: &B,
    unit: B::Unit,
    card: CardId,
    read: Option<Read>,
) -> Result<(B::Unit, Vec<LinkAdded>), Failure> {
    let Some(held) = readable(read) else {
        return Ok((unit, Vec::new()));
    };
    let (unit, run) = folded(board, unit, card).await?;
    let links = due_links(&held, &run).cloned().collect();
    Ok((unit, links))
}

/// What a try of the reading brought back, to be recorded in the unit that settles the try, at the unit's time.
pub(super) struct Recording<'a, B, F, T, E, A> {
    /// The engine's parts in the card's organisation.
    pub(super) parts: &'a EngineParts<B, F, T, E, A>,
    /// The policy in force.
    pub(super) judging: &'a Judging,
    /// The try.
    pub(super) tried: &'a KeptEffect,
    /// What the forge answered.
    pub(super) asking: &'a Asking,
    /// The unit's time.
    pub(super) at: Time,
}

impl<B: Store, F, T, E, A> Recording<'_, B, F, T, E, A> {
    /// Writes in `unit`, as the platform's, the line of the state that the reading owes the card's log of each link that is due a read now and that it reached, given `read`, what the unit read of the card as it locked it; and returns the effect as the try leaves it, with the rest that a failed asking begins, or none where the card owes it no more: where no link of it is due a read once those lines are written, or where the card is not to be read, as one on a board that the policy in force does not state.
    ///
    /// # Errors
    ///
    /// [`Failure::HeadBusy`] where another unit holds the head of the organisation's log for longer than the lock is waited for; [`Failure::Board`] where the board's store fails; and [`Failure::Refused`] where the board refuses a line, which it does with none of these.
    pub(super) async fn keep(
        &self,
        unit: B::Unit,
        read: Option<Read>,
    ) -> Result<(B::Unit, Option<(KeptEffect, Option<Rest>)>), Failure> {
        let board = &self.parts.board;
        let Some(held) = readable(read).filter(|held| gate(held, self.judging).is_some()) else {
            return Ok((unit, None));
        };
        let (unit, run) = folded(board, unit, held.id).await?;
        let due: Vec<LinkId> = due_links(&held, &run).map(|link| link.link).collect();
        let owed = self.owed(&due, &run);
        let (unit, held, run) = if owed.is_empty() {
            (unit, held, run)
        } else {
            let found = Act::Found {
                card: &held,
                found: &owed,
                actor: self.parts.actor,
            };
            let acted = act(board, unit, self.judging, found).await;
            let (unit, acted) = acted.map_err(unwritten)?;
            let acted = acted.map_err(Failure::Refused)?;
            let run = acted.entries.iter().fold(run, fold);
            (unit, acted.card.map_or(held, Box::new), run)
        };
        if due_links(&held, &run).next().is_none() {
            return Ok((unit, None));
        }
        let (looked, rest) = self.looked(&due);
        Ok((unit, Some((next_read(*self.tried, looked, self.at), rest))))
    }

    /// Returns the state that the reading owes the card's log of each of `due` that it reached, given what `run` holds of its pull, in the order of `due`.
    fn owed(&self, due: &[LinkId], run: &Run) -> Vec<(LinkId, PullState)> {
        due.iter()
            .filter(|link| self.asking.reached(link))
            .filter_map(|link| Some((*link, self.asking.owed(link, run.pulls.get(link))?)))
            .collect()
    }

    /// Returns what the reading is, judged against `due`, the links that the unit finds due a read, with the rest that it begins where the forge itself failed it.
    fn looked(&self, due: &[LinkId]) -> (Looked, Option<Rest>) {
        match self.asking.failed() {
            Some(failed) => {
                let until = rest_until(failed, self.at);
                let rest = Rest { failed, until };
                (Looked::Failed { rests: until }, Some(rest))
            }
            None if due.iter().all(|link| self.asking.reached(link)) => (Looked::Reached, None),
            None => (Looked::Short, None),
        }
    }
}

/// Returns the card that a lock read, `read`, or none where the board holds no such card, or where the card holds a line of a newer program's, of which this program reads nothing.
fn readable(read: Option<Read>) -> Option<Box<Card>> {
    match read? {
        Read::Card(held) => Some(held),
        Read::Newer {
            board: _,
            kind: _,
            v: _,
        } => None,
    }
}

/// Folds every line of `card`, which `unit` has locked, into its run.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store fails.
async fn folded<B: Store>(
    board: &B,
    unit: B::Unit,
    card: CardId,
) -> Result<(B::Unit, Run), Failure> {
    let (unit, entries) = lines(board, unit, card).await.map_err(Failure::Board)?;
    Ok((unit, entries.iter().fold(Run::default(), fold)))
}

#[cfg(test)]
mod tests;
