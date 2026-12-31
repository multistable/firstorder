// SPDX-License-Identifier: Apache-2.0
//! The effect that reads a card's pulls: whether the card owes it, what a look at the card finds to ask the forge for, and what the reading owes the card's log. A repeat of it is safe, since a read changes nothing at the forge, and a state that the log holds already is not written again.

use board_application::{Act, Card, Judging, Read, Store, act, gate, lines};
use flow_domain::{EffectKind, KeptEffect, Looked, Run, due_a_read, fold, next_read};
use flow_ports::{Effects, Failure as Flow};
use landing_application::{Asking, Failed};
use wire::Time;
use wire::board::{CardId, LinkAdded, LinkId, LinkKind};
use wire::landing::PullState;

use crate::advance::unwritten;
use crate::{EngineParts, Failure};

/// How long, in seconds, the engine asks the forge nothing after an asking that the forge itself failed, where the forge named no time when it takes questions again: the rest, which bounds how often a forge that is away is asked, once a minute at most.
pub const REST_SECONDS: u32 = 60;

/// Returns when the forge's rest ends, after an asking that it failed, `failed`, and that came back by `at`: at the time that the forge named, where it named one after `at`, and else [`REST_SECONDS`] after `at`, so that a limit whose named time has already passed rests the forge as one that named none.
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

/// What a look at a card that owes the reading of its pulls finds.
pub(super) struct Look {
    /// The card, as the unit that locked it read it.
    pub(super) card: Box<Card>,
    /// Its run, by its whole log.
    run: Run,
    /// Its links that are due a read, one at least, in the order of their ids: what a try of the reading asks the forge for.
    pub(super) links: Vec<LinkAdded>,
}

/// Judges by `judging`, the policy in force, whether a card owes the reading of its pulls, given `read`, what `unit` read of the card as it locked it: it does while a link of it is due a read, by its whole log. None where it owes none, as of a card that the board does not hold, that holds a line of a newer program's, or whose board the policy does not state. The unit that begins a try asks this before the forge is asked, and the unit that settles the try asks it again, so that the two never judge apart.
///
/// It does not ask whether the card is closed. One that is owes its reading until the advance that retires its run, and a read of its pulls costs a question alone.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store fails.
pub(super) async fn look<B: Store>(
    board: &B,
    unit: B::Unit,
    judging: &Judging,
    read: Option<Read>,
) -> Result<(B::Unit, Option<Look>), Failure> {
    let Some(card) = readable(read).filter(|card| gate(card, judging).is_some()) else {
        return Ok((unit, None));
    };
    let (unit, run) = folded(board, unit, card.id).await?;
    let links: Vec<LinkAdded> = due_links(&card, &run).cloned().collect();
    let look = Look { card, run, links };
    Ok((unit, (!look.links.is_empty()).then_some(look)))
}

/// What a try of the reading brought back, to be recorded in the unit that settles the try, at the unit's time.
pub(super) struct Recording<'a, B, F, T, E, A, S> {
    /// The engine's parts in the card's organisation.
    pub(super) parts: &'a EngineParts<B, F, T, E, A, S>,
    /// The policy in force.
    pub(super) judging: &'a Judging,
    /// The try.
    pub(super) tried: &'a KeptEffect,
    /// What the forge answered.
    pub(super) asking: &'a Asking,
    /// When the forge's rest ends, where the forge itself failed the asking.
    pub(super) rests: Option<Time>,
    /// The unit's time.
    pub(super) at: Time,
}

impl<B: Store, F, T, E, A, S> Recording<'_, B, F, T, E, A, S> {
    /// Writes in `unit`, as the platform's, the line of the state that the reading owes the card's log of each link that is due a read now and that it reached, given `read`, what the unit read of the card as it locked it; and returns the card as those lines left it with the effect as the try leaves it, or none where the card owes it no more: where [`look`] finds so, or where no link of it is due a read once those lines are written.
    ///
    /// # Errors
    ///
    /// [`Failure::HeadBusy`] where another unit holds the head of the organisation's log for longer than the lock is waited for; [`Failure::Board`] where the board's store fails; and [`Failure::Refused`] where the board refuses a line, which it does with none of these.
    pub(super) async fn keep(
        &self,
        unit: B::Unit,
        read: Option<Read>,
    ) -> Result<(B::Unit, Option<(Box<Card>, KeptEffect)>), Failure> {
        let board = &self.parts.board;
        let (unit, look) = look(board, unit, self.judging, read).await?;
        let Some(Look { card, run, links }) = look else {
            return Ok((unit, None));
        };
        let due: Vec<LinkId> = links.iter().map(|link| link.link).collect();
        let owed = self.owed(&due, &run);
        let (unit, card, run) = if owed.is_empty() {
            (unit, card, run)
        } else {
            let found = Act::Found {
                card: &card,
                found: &owed,
                actor: self.parts.actor,
            };
            let acted = act(board, unit, self.judging, found).await;
            let (unit, acted) = acted.map_err(unwritten)?;
            let acted = acted.map_err(Failure::Refused)?;
            let run = acted.entries.iter().fold(run, fold);
            (unit, acted.card.map_or(card, Box::new), run)
        };
        if due_links(&card, &run).next().is_none() {
            return Ok((unit, None));
        }
        let next = next_read(*self.tried, self.looked(&due), self.at);
        Ok((unit, Some((card, next))))
    }

    /// Returns the state that the reading owes the card's log of each of `due` that it reached, given what `run` holds of its pull, in the order of `due`.
    fn owed(&self, due: &[LinkId], run: &Run) -> Vec<(LinkId, PullState)> {
        due.iter()
            .filter(|link| self.asking.reached(link))
            .filter_map(|link| Some((*link, self.asking.owed(link, run.pulls.get(link))?)))
            .collect()
    }

    /// Returns what the reading is, judged against `due`, the links that the unit finds due a read.
    fn looked(&self, due: &[LinkId]) -> Looked {
        match self.rests {
            Some(rests) => Looked::Failed { rests },
            None if due.iter().all(|link| self.asking.reached(link)) => Looked::Reached,
            None => Looked::Short,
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
