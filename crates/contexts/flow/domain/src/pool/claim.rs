// SPDX-License-Identifier: Apache-2.0
//! A pool's claim of an attempt: whether it is known to have reached its pool, when it lapses once nothing is heard of it, when the runner (of a pool) that claims counts as silent, and when an attempt that was heard to run does, and what a `claim` of the pool makes of its attempts and of the offers (of an attempt) that wait for its slots.

use std::collections::BTreeSet;

use wire::access::Kind;
use wire::flow::{AttemptRef, Loss};
use wire::{Open, Time};

use crate::attempt::{Afterwards, Attempt, KeptAttempt};
use crate::pool::{Pause, Slots};
use crate::turn::Phase;

/// How many minutes after a claim was last heard of it lapses: longer than a turn gives the program before it stops by itself, so that the attempt has stopped by then.
pub const LAPSES_AFTER_MINUTES: u32 = 15;

/// How many minutes after a pool's active runner (of a pool) was last heard of it counts as silent, and an attempt after its turn host's last report. The one calls every half minute at most, so four of its calls are then missed; the other reports at least once a minute, so two of its reports are. A claim lapses later than that, since it asks an attempt to go, and this only tells a person that nothing starts, or that nothing is heard of what runs.
pub const SILENT_AFTER_MINUTES: u32 = 2;

/// Returns when a runner (of a pool), or an attempt, last heard of at `heard` is silent, unless it is heard of again before then.
pub(crate) fn silent_at(heard: Time) -> Time {
    heard.plus_seconds(SILENT_AFTER_MINUTES * 60)
}

/// Returns whether a runner (of a pool) last heard of at `heard` is silent at `now`.
pub(crate) fn silent(heard: Time, now: Time) -> bool {
    silent_at(heard) <= now
}

/// Whether a claimed attempt is listed: known to have reached its pool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Listing {
    /// No call of its pool has listed it, or returned it, since it was claimed.
    Unlisted,
    /// A call of its pool has listed it, or returned it.
    Listed,
}

/// Returns when a claim last heard of at `heard`, by a call of its pool or from its attempt, lapses, unless it is heard of again before then.
#[must_use]
pub fn lapses_at(heard: Time) -> Time {
    heard.plus_seconds(LAPSES_AFTER_MINUTES * 60)
}

/// An attempt that a pool claimed, as the store keeps it from then on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimedAttempt {
    /// The attempt, and where it is: claimed, started or leaving.
    pub kept: KeptAttempt,
    /// The kind of its turn's session, whose slot it takes.
    pub kind: Open<Kind>,
    /// Whether it is listed.
    pub listing: Listing,
}

/// An attempt that a call of its pool shows to be gone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GoneAttempt {
    /// The attempt.
    pub attempt: AttemptRef,
    /// What took it. None where it went as its stopping turn asked, for which no loss is written.
    pub how: Option<Loss>,
}

/// What a `claim` makes of its pool's attempts, and of the offers (of an attempt) that it finds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JudgedClaim {
    /// The offers (of an attempt) that the pool claims, each to hand out.
    pub claimed: Vec<AttemptRef>,
    /// The claims that never reached the pool, each to hand out again.
    pub again: Vec<AttemptRef>,
    /// The claimed attempts that the call names, each listed and heard of from now on.
    pub listed: Vec<AttemptRef>,
    /// The attempts that the pool is to remove since they were stopped, and after them each that the call names and that is no claimed attempt of the pool's, or is one no longer.
    pub stopped: Vec<AttemptRef>,
    /// The attempts that the pool is to remove since their claims lapsed.
    pub lapsed: Vec<AttemptRef>,
    /// The attempts that the call shows to be gone.
    pub gone: Vec<GoneAttempt>,
}

/// Returns the slots of `slots` that are free for a `claim` that names `named`, where the pool claimed `claimed`: of each kind of session, those that none of `claimed` takes, a leaving attempt, and one that is gone and still kept, among them. No slot is free for a call that names nothing, since its runner (of a pool) could not read what the pool holds, and so starts no claim.
#[must_use]
pub fn free_slots(slots: Slots, claimed: &[ClaimedAttempt], named: Option<&[AttemptRef]>) -> Slots {
    let mut free = Slots::default();
    if named.is_none() {
        return free;
    }
    for (kind, of) in slots.by_kind() {
        let known = Open::Known(kind);
        let taken = claimed.iter().filter(|one| one.kind == known).count();
        *free.of_mut(kind) = of.saturating_sub(u16::try_from(taken).unwrap_or(u16::MAX));
    }
    free
}

/// Judges a `claim` of the pool that claimed `claimed`: `named` is every attempt that the pool holds, or none where its runner (of a pool) could not read them all; `offered`, the offers (of an attempt) found for the slots that [`free_slots`] gives; and `pause`, the pause of the organisation, where one stands.
///
/// Each of `claimed` that the call does not name moves as [`Attempt::not_named`] says, and each that it names is listed, and is to be removed where it is leaving. Of a call that names nothing, no attempt moves and none is listed, and each leaving one is to be removed. While a pause stands nothing is handed out, a claim that never reached the pool among it, and the rest is judged as ever.
#[must_use]
pub fn judge_claim(
    claimed: &[ClaimedAttempt],
    offered: Vec<AttemptRef>,
    named: Option<&[AttemptRef]>,
    pause: Option<&Pause>,
) -> JudgedClaim {
    let mut judged = JudgedClaim::default();
    let mut unknown: BTreeSet<_> = named.unwrap_or_default().iter().copied().collect();
    for one in claimed {
        let attempt = one.kept.attempt;
        let is_named = unknown.remove(&attempt);
        if is_named {
            judged.listed.push(attempt);
        }
        if named.is_some() && !is_named {
            judged.take_not_named(one);
        } else if one.kept.is == Attempt::Leaving {
            match one.kept.phase() {
                Phase::Stopping => judged.stopped.push(attempt),
                Phase::Going => judged.lapsed.push(attempt),
            }
        }
    }
    judged.stopped.extend(unknown);
    if pause.is_some() {
        judged.again.clear();
    } else {
        judged.claimed = offered;
    }
    judged
}

impl JudgedClaim {
    /// Takes what becomes of `one`, which the call does not name among the attempts that the pool holds.
    fn take_not_named(&mut self, one: &ClaimedAttempt) {
        let attempt = one.kept.attempt;
        match one.kept.is.not_named(one.listing, one.kept.phase()) {
            Afterwards::Is(_) | Afterwards::Withdrawn => {}
            Afterwards::HandedAgain => self.again.push(attempt),
            Afterwards::Gone(how) => self.gone.push(GoneAttempt {
                attempt,
                how: Some(how),
            }),
            Afterwards::Stopped => self.gone.push(GoneAttempt { attempt, how: None }),
        }
    }
}
