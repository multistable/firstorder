// SPDX-License-Identifier: Apache-2.0
//! The effect that reads a card's pulls: whether the card owes it, and what the kind gives of its own, as [`Kind`] says: the card's lock, what a look at the card finds to ask the forge for, the one asking and the rest (of the forge) that it begins, what the reading owes the card's log, and the card's line of a reading whose tries have failed for an hour. A repeat of it is safe, since a read changes nothing at the forge, and a state that the log holds already is not written again.

use std::future::ready;

use board_application::{Act, Card, Judging, Read, Store, act, gate, lines, lock};
use flow_domain::{EffectKey, KeptEffect, Looked, Run, due_a_read, fold, next_read};
use flow_ports::{Effects, Failure as Flow};
use landing_application::{Asking, Failed, Landing};
use wire::Time;
use wire::board::{ActorId, CardId, LinkAdded, LinkId, LinkKind};
use wire::landing::PullState;
use wire::log::Event;

use super::kind::{Kind, Rest};
use crate::advance::{free, unwritten};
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
            Some(_) => effects.owe(unit, EffectKey::ReadPulls(card.id), at).await,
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

/// The kind (of an effect) that reads a card's pulls, of one card, over what it runs on in the card's organisation.
pub(super) struct ReadPulls<'a, B> {
    /// The card that owes the reading.
    card: CardId,
    /// The board's store, which holds the card and its log.
    board: &'a B,
    /// Landing, which asks the forge.
    landing: &'a Landing,
    /// The platform's actor, which the lines are written by.
    actor: ActorId,
}

impl<'a, B> ReadPulls<'a, B> {
    /// Returns the kind over `parts`, those of the organisation of `card`, which owes the reading.
    pub(super) fn over<F, T, E, A, S>(
        parts: &'a EngineParts<B, F, T, E, A, S>,
        card: CardId,
    ) -> Self {
        Self {
            card,
            board: &parts.board,
            landing: &parts.landing,
            actor: parts.actor,
        }
    }
}

/// What a look at a card that owes the reading of its pulls finds.
pub(super) struct Look {
    /// The card, as the unit that locked it read it, or as the unit's last line on it left it.
    card: Box<Card>,
    /// Its run, by its whole log.
    run: Run,
    /// Its links that are due a read, one at least, in the order of their ids: what a try of the reading asks the forge for.
    links: Vec<LinkAdded>,
}

impl Look {
    /// Returns what a look at `card`, whose run is `run`, finds: none where no link of it is due a read.
    fn at(card: Box<Card>, run: Run) -> Option<Self> {
        let links: Vec<LinkAdded> = due_links(&card, &run).cloned().collect();
        (!links.is_empty()).then_some(Self { card, run, links })
    }
}

impl<B: Store> Kind for ReadPulls<'_, B> {
    type Unit = B::Unit;
    /// What the lock read of the card, none where the board holds no such card.
    type Held = Option<Read>;
    type Look = Look;
    type Answer = Asking;

    async fn hold_if_free(
        &self,
        unit: B::Unit,
    ) -> Result<Option<(B::Unit, Option<Read>)>, Failure> {
        let freed = free(self.board, unit, self.card).await;
        freed.map_err(Failure::Board)
    }

    async fn hold(&self, unit: B::Unit) -> Result<(B::Unit, Option<Read>), Failure> {
        let locked = lock(self.board, unit, self.card).await;
        locked.map_err(Failure::Board)
    }

    /// A read changes nothing at the forge, so the card owes it as it did.
    fn unsettled(
        &self,
        unit: B::Unit,
        held: Option<Read>,
    ) -> impl Future<Output = Result<(B::Unit, Option<Read>), Failure>> + Send {
        ready(Ok((unit, held)))
    }

    /// A card owes the reading while a link of it is due a read, by its whole log. None where it owes none, as of a card that the board does not hold, that holds a line of a newer program's, or whose board the policy does not state.
    ///
    /// It does not ask whether the card is closed. One that is owes its reading until the advance that retires its run, and a read of its pulls costs a question alone.
    async fn look(
        &self,
        unit: B::Unit,
        judging: &Judging,
        held: Option<Read>,
    ) -> Result<(B::Unit, Option<Look>), Failure> {
        let Some(card) = readable(held).filter(|card| gate(card, judging).is_some()) else {
            return Ok((unit, None));
        };
        let (unit, run) = folded(self.board, unit, card.id).await?;
        Ok((unit, Look::at(card, run)))
    }

    async fn call(&self, look: Look) -> Asking {
        self.landing.read(&look.links).await
    }

    fn rest(asking: &Asking, at: Time) -> Option<Rest> {
        let failed = asking.failed()?;
        Some(Rest {
            failed,
            until: rest_until(failed, at),
        })
    }

    /// Writes, as the platform's, the line of the state that the reading owes the card's log of each link that the look found due a read and that it reached. The card owes the reading no more where no link of it is due a read once those lines are written. The board refuses none of these lines.
    async fn record(
        &self,
        unit: B::Unit,
        judging: &Judging,
        look: Look,
        tried: &KeptEffect,
        asking: &Asking,
        at: Time,
    ) -> Result<(B::Unit, Option<(Look, KeptEffect)>), Failure> {
        let Look { card, run, links } = look;
        let due: Vec<LinkId> = links.iter().map(|link| link.link).collect();
        let owed = owed(asking, &due, &run);
        let (unit, card, run) = if owed.is_empty() {
            (unit, card, run)
        } else {
            let found = Act::Found {
                card: &card,
                found: &owed,
                actor: self.actor,
            };
            let acted = act(self.board, unit, judging, found).await;
            let (unit, acted) = acted.map_err(unwritten)?;
            let acted = acted.map_err(Failure::Refused)?;
            let run = acted.entries.iter().fold(run, fold);
            (unit, acted.card.map_or(card, Box::new), run)
        };
        let next = next_read(*tried, looked(asking, &due, at), at);
        Ok((unit, Look::at(card, run).map(|look| (look, next))))
    }

    /// Writes, as the platform's, the line (of the log) that the failure at `at` owes the card, as [`KeptEffect::told`] says, where the card's log does not hold it already, so that each time from which the reading fails is told once. The log is read only where a line is owed. The board refuses none of these lines.
    async fn tell(
        &self,
        unit: B::Unit,
        judging: &Judging,
        look: &Look,
        effect: &KeptEffect,
        at: Time,
    ) -> Result<B::Unit, Failure> {
        let Some(line) = effect.told(at) else {
            return Ok(unit);
        };
        let card = &look.card;
        let read = lines(self.board, unit, card.id).await;
        let (unit, entries) = read.map_err(Failure::Board)?;
        let told = Event::EffectFailed(line.clone());
        if entries.iter().any(|entry| entry.event == told) {
            return Ok(unit);
        }
        let telling = Act::EffectFailed {
            card,
            failed: &line,
            actor: self.actor,
        };
        let acted = act(self.board, unit, judging, telling).await;
        let (unit, acted) = acted.map_err(unwritten)?;
        acted.map_err(Failure::Refused)?;
        Ok(unit)
    }
}

/// Returns the state that the reading which found `asking` owes the card's log of each of `due` that it reached, given what `run` holds of its pull, in the order of `due`.
fn owed(asking: &Asking, due: &[LinkId], run: &Run) -> Vec<(LinkId, PullState)> {
    due.iter()
        .filter(|link| asking.reached(link))
        .filter_map(|link| Some((*link, asking.owed(link, run.pulls.get(link))?)))
        .collect()
}

/// Returns what the reading which found `asking` is, judged at `at` against `due`, the links that the unit finds due a read.
fn looked(asking: &Asking, due: &[LinkId], at: Time) -> Looked {
    match asking.failed() {
        Some(failed) => Looked::Failed {
            rests: rest_until(failed, at),
        },
        None if due.iter().all(|link| asking.reached(link)) => Looked::Reached,
        None => Looked::Short,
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
