// SPDX-License-Identifier: Apache-2.0
//! The calls: the effects (an act owed outside) that the engine performs beside its beat, each in a task of its own, at most [`CALLS_AT_ONCE`] at once. A beat hands them out and waits for none, so that an outside that is slow, or that never answers, puts off no card's step and no renewal of the lease.

use std::collections::VecDeque;
use std::num::NonZeroU16;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use flow_application::{
    EffectId, EffectKey, Failure, InOrganisation, KeptEffect, LEASE_SECONDS, Performed,
    RENEW_SECONDS, Rest, TRY_SECONDS,
};
use tokio::task::{self, JoinError, JoinSet};
use tokio::time::{self, Instant};
use wire::Time;
use wire::access::OrganisationId;

use crate::beat::caught;

/// The most calls that the engine makes at once, in every organisation together and of every kind, which its beats divide among the organisations. The engine's connections to the database bound it, 10 by the driver's default, which nothing of the program sets: the beat has one unit at a time, and so has each call, which has none while it asks the outside, so that nine units run at one moment at the most. But a unit that ended, or that was dropped, gives its connection back a round trip later, or, where it was dropped as it waited for a lock, once that wait has ended, and its call may have begun its next by then. So where many calls begin or settle a try at one moment, the beat may wait that long for a connection behind them, and never for the outside that one of them asks.
pub const CALLS_AT_ONCE: NonZeroU16 = NonZeroU16::new(8).unwrap();

/// How many seconds the unit that keeps why no try of an effect could begin has, before the call cuts it: more than it waits for the one lock that it takes, and few beside a try's [`TRY_SECONDS`]. Past them its connection is taken for lost, since one whose other end is gone may never say so: the call's room is free then, and its effect may be handed out again.
pub const KEEP_SECONDS: u32 = 10;

/// An effect that the engine performed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tried {
    /// The effect, by its key, which names the card or the consent that owes it.
    pub effect: EffectKey,
    /// What became of it, or why performing it failed, which keeps nothing of the card or of the consent.
    pub became: Result<Performed, FailedTry>,
    /// The forge's rest that its try began, whatever became of the try after that.
    pub rest: Option<Rest>,
}

/// Why performing an effect failed, and why that was not kept, where it was to be: a unit of its own keeps a failure that came before a try began, so that an effect which keeps failing holds back no other; one that came after is its try's, whose row says when the effect is due again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailedTry {
    /// The failure, or that performing the effect panicked.
    pub failure: Failure,
    /// The failure of the unit that was to keep it, or that it panicked: the effect then stays due as it was, but where the connection was lost while that unit finished, which leaves it unknown whether the unit was kept. One that has not ended once [`KEEP_SECONDS`] have gone is cut, and is told as one whose connection was lost. None where the unit did not fail, whether or not it had something to keep.
    pub unkept: Option<Failure>,
}

/// A call that came back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Back {
    /// The organisation that owes the effect.
    pub organisation: OrganisationId,
    /// The effect, by its row's id.
    pub effect: EffectId,
    /// The effect, by its key, with what became of it.
    pub tried: Tried,
    /// Whether it makes its organisation quiet: it is the last to come back of the effects that one beat handed out there, none of them finished, and that beat finished nothing else there.
    pub(crate) quiets: bool,
}

/// A hand-out by a beat that finished nothing else in the organisation, which each effect of it carries until one of them finishes.
#[derive(Clone, Copy)]
struct Alone {
    /// Its number, which no other hand-out of the engine's has.
    hand_out: u64,
    /// When the lease of that beat ran out, by the store's time.
    until: Time,
}

/// An effect that runs in a task of its own.
struct Handed {
    /// The task.
    task: task::Id,
    /// The organisation that owes the effect.
    organisation: OrganisationId,
    /// The effect, as its row was read before it was handed out.
    effect: KeptEffect,
    /// Its hand-out, where nothing that the beat did in the organisation is known to have finished, another effect of that hand-out among it.
    alone: Option<Alone>,
}

/// The engine's calls in flight, and what they leave it, which its loop keeps from one beat to the next: each effect that runs in a task, by its row's id, so that no beat hands out a second time one whose try has not begun; each that came back; when the rest (of the forge) ends that one of them began; and whether the engine was told to stop, from when on nothing is handed out. Empty as the engine starts. To drop it ends each task where it stands, as a program that dies would, and the effect's row says what was kept.
///
/// It is the loop's alone, and a task reaches none of it: what a task learns, a rest among it, the loop takes back with it, as a beat hands out more and as it waits between two beats.
#[derive(Default)]
pub(crate) struct Calls {
    /// The tasks. One that began no try brings back none.
    running: JoinSet<Option<Tried>>,
    /// What each task performs, in the order that they were handed out.
    handed: Vec<Handed>,
    /// Those that came back while a beat worked, in the order that they came, for the loop to tell.
    came: VecDeque<Back>,
    /// How many times a beat has handed effects out.
    hand_outs: u64,
    /// When the forge's rest ends: the latest end of those that a call began.
    rest: Option<Time>,
    /// When the engine was told to stop, once it was.
    stopped: Arc<OnceLock<Instant>>,
}

impl Calls {
    /// Returns the next call that came back, in the order that they came, once there is one, or none where no call is in flight. Nothing is lost where the wait is dropped.
    pub(crate) async fn back(&mut self) -> Option<Back> {
        loop {
            if let Some(back) = self.came.pop_front() {
                return Some(back);
            }
            let joined = self.running.join_next_with_id().await?;
            self.keep(joined);
        }
    }

    /// Returns when the forge's rest ends, by the calls that came back, or none where none of them began one. It holds back each effect whose kind waits for it, and nothing else that the engine does.
    pub(crate) const fn rest(&self) -> Option<Time> {
        self.rest
    }

    /// Takes back every call that has come back by now, and waits for none: each makes room for another, and the rest that it began holds from here on.
    pub(crate) fn take_back(&mut self) {
        while let Some(joined) = self.running.try_join_next_with_id() {
            self.keep(joined);
        }
    }

    /// Returns how many more calls there is room for.
    pub(crate) fn room(&self) -> u16 {
        CALLS_AT_ONCE.get().saturating_sub(count(&self.handed))
    }

    /// Returns how many calls of `organisation` are in flight.
    pub(crate) fn of(&self, organisation: &OrganisationId) -> u16 {
        let its = self.handed.iter();
        count(its.filter(|handed| handed.organisation == *organisation))
    }

    /// Returns whether a call performs the effect of the row `effect`.
    pub(crate) fn performs(&self, effect: EffectId) -> bool {
        self.handed.iter().any(|handed| handed.effect.id == effect)
    }

    /// Returns where the loop keeps when the engine was told to stop: from then on nothing is handed out, by a beat in flight among them.
    pub(crate) fn stopped(&self) -> Arc<OnceLock<Instant>> {
        Arc::clone(&self.stopped)
    }

    /// Hands each of `owed`, effects that `organisation` owes and that no call performs, to a task that performs it by `within`, and returns their keys, in order, or none where the engine was told to stop. Before its first unit (of the store) a task looks once whether `ends` has come, when the lease of the engine ends by the runtime's clock, and comes to nothing where it has. `until` is when that lease runs out by the store's time, where the beat finished nothing else in the organisation.
    pub(crate) fn hand_out<W: InOrganisation + 'static>(
        &mut self,
        within: &Arc<W>,
        organisation: &OrganisationId,
        owed: Vec<KeptEffect>,
        ends: Instant,
        until: Option<Time>,
    ) -> Vec<EffectKey> {
        if self.stopped.get().is_some() {
            return Vec::new();
        }
        self.hand_outs += 1;
        let hand_out = self.hand_outs;
        let alone = until.map(|until| Alone { hand_out, until });
        let mut keys = Vec::new();
        for effect in owed {
            let calling = called(Arc::clone(within), effect, ends);
            self.handed.push(Handed {
                task: self.running.spawn(calling).id(),
                organisation: organisation.clone(),
                effect,
                alone,
            });
            keys.push(effect.key);
        }
        keys
    }

    /// Ends each call that is still in flight, and returns its organisation and its effect, in the order that they were handed out.
    pub(crate) fn left(self) -> Vec<(OrganisationId, KeptEffect)> {
        let left = self.handed.into_iter();
        left.map(|handed| (handed.organisation, handed.effect))
            .collect()
    }

    /// Keeps what a task brought back, `joined`, for the loop to tell, and the rest that it began, where that ends after the one that is kept. Of a task that began no try, nothing is kept. One that panicked outside what [`caught`] holds is a try that failed so, as any that panics.
    fn keep(&mut self, joined: Result<(task::Id, Option<Tried>), JoinError>) {
        let (task, brought) = match joined {
            Ok((task, tried)) => (task, Ok(tried)),
            Err(ended) => (ended.id(), Err(Failure::Panicked)),
        };
        let Some(index) = self.handed.iter().position(|handed| handed.task == task) else {
            return;
        };
        let handed = self.handed.remove(index);
        let tried = match brought {
            Ok(Some(tried)) => tried,
            Ok(None) => return,
            Err(failure) => Tried {
                effect: handed.effect.key,
                became: Err(FailedTry {
                    failure,
                    unkept: None,
                }),
                rest: None,
            },
        };
        self.rest = self.rest.max(tried.rest.map(|began| began.until));
        let quiets = handed.alone.is_some_and(|alone| self.quiets(alone, &tried));
        self.came.push_back(Back {
            organisation: handed.organisation,
            effect: handed.effect.id,
            tried,
            quiets,
        });
    }

    /// Returns whether `tried`, which came back of the hand-out `alone`, makes its organisation quiet: it waits still, no other effect of that hand-out finished, and none of them is in flight any more. Where it finished, none of them makes the organisation quiet, which this keeps.
    fn quiets(&mut self, alone: Alone, tried: &Tried) -> bool {
        let handed = self.handed.iter_mut();
        let mut others = handed.filter(|other| {
            let its = other.alone.map(|its| its.hand_out);
            its == Some(alone.hand_out)
        });
        if finished(tried, alone.until) {
            for other in others {
                other.alone = None;
            }
            return false;
        }
        others.next().is_none()
    }
}

/// Returns how many `each` holds, or the most that the number holds where they are more.
fn count(each: impl IntoIterator) -> u16 {
    u16::try_from(each.into_iter().count()).unwrap_or(u16::MAX)
}

/// Performs `effect`, by `within`, as [`tried`] does, where the lease of its engine has not ended by `ends`; else it begins no try, and the effect stays due for the engine that has the lease. The lease is looked at once, before the first unit (of the store); from there on the effect's row holds the call, whoever has the lease.
async fn called<W: InOrganisation>(
    within: Arc<W>,
    effect: KeptEffect,
    ends: Instant,
) -> Option<Tried> {
    if Instant::now() >= ends {
        return None;
    }
    Some(tried(&*within, &effect).await)
}

/// Performs `effect`, by `within`, in no longer than a try of it may take, by the runtime's clock, and answers what became of it, with the forge's rest that its try began before it ended, failed, panicked or was cut. One that takes longer is cut there, and is answered as late, though the unit that settles its try may have been kept as it was cut: the row says which. A failure of it, a panic among them, is kept in a unit of its own where it came before a try began. That unit is cut once [`KEEP_SECONDS`] have gone, and is answered as one that lost its connection.
async fn tried<W: InOrganisation>(within: &W, effect: &KeptEffect) -> Tried {
    let most = Duration::from_secs(TRY_SECONDS.into());
    let mut rest = None;
    let trying = time::timeout(most, caught(within.perform(effect.id, &mut rest)));
    let became = match trying.await.unwrap_or(Ok(Performed::Late)) {
        Ok(performed) => Ok(performed),
        Err(failure) => {
            let most = Duration::from_secs(KEEP_SECONDS.into());
            let keeping = time::timeout(most, caught(within.keep_untried(effect.id)));
            let lost = Err(Failure::Flow(flow_ports::Failure::Lost));
            Err(FailedTry {
                failure,
                unkept: keeping.await.unwrap_or(lost).err(),
            })
        }
    };
    Tried {
        effect: effect.key,
        became,
        rest,
    }
}

/// Returns whether the effect that `tried` says waits no more, where the lease of the beat that handed it out ran out at `until`. One that is due again within [`RENEW_SECONDS`] of that lease's last renewal waits still, as where another unit held its card's lock, so that no try of it began: what fails, and what comes round, is due later than that. So does one that found the head of its organisation's log busy, since whatever else is due there waits for the same head.
fn finished(tried: &Tried, until: Time) -> bool {
    match &tried.became {
        Ok(Performed::Again { at }) => at.plus_seconds(LEASE_SECONDS - RENEW_SECONDS) >= until,
        Ok(Performed::Settled | Performed::Late | Performed::Overtaken) => true,
        Err(FailedTry { failure, unkept }) => unkept.is_none() && *failure != Failure::HeadBusy,
    }
}
