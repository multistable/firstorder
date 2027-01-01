// SPDX-License-Identifier: Apache-2.0
//! The stand-in for the engine's use cases in one organisation, on the script that the cell's shares.

use std::future::{Future, pending, ready};
use std::num::NonZeroU16;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use flow_application::{
    Advanced, ArrivalNumber, EffectId, EffectKey, Failing, Failure, Following, InOrganisation,
    KeptEffect, LeaseNumber, Looking, Performed, Rest, Taking,
};
use tokio::time;
use wire::Time;
use wire::access::OrganisationId;
use wire::board::CardId;

use super::{BUSY, Call, Part, Script, StandIn, Step, after};

/// The stand-in in one organisation.
pub(crate) struct Within {
    /// The script, which the cell's shares.
    pub(super) script: Arc<Script>,
    /// The organisation.
    pub(super) organisation: OrganisationId,
}

impl StandIn {
    /// Returns the stand-in where an engine has a place in each of `places`, and whose looks there answer `answers`, in order, each after `seconds`, by which it moves the runtime's paused clock, and then that they looked.
    pub(crate) fn placed(
        self,
        places: &[OrganisationId],
        answers: &[Result<Looking, Failure>],
        seconds: u64,
    ) -> Self {
        let takes = Duration::from_secs(seconds);
        let looking = answers.iter().map(|answer| (answer.clone(), takes));
        self.scripted(|script| {
            script.places = places.to_vec();
            script.looking = Mutex::new(looking.collect());
        })
    }

    /// Returns the stand-in in which keeping that an effect failed never comes back.
    pub(crate) fn never_untried(self) -> Self {
        self.scripted(|script| script.untried = None)
    }
}

impl InOrganisation for Within {
    fn make_unsigned_due(
        &self,
        lease: LeaseNumber,
    ) -> impl Future<Output = Result<Looking, Failure>> + Send {
        self.script
            .called(Some(&self.organisation), Call::Look(lease));
        let next = self.script.looking.lock().unwrap().pop_front();
        let (answer, takes) = next.map_or((Ok(Looking::Looked), None), |(answer, takes)| {
            (answer, Some(takes))
        });
        after(takes, answer)
    }

    /// The call is kept where a test scripts what it answers, or that it panics, and not where the inbox is empty.
    fn take(&self, lease: LeaseNumber) -> impl Future<Output = Result<Taking, Failure>> + Send {
        let next = self.script.arrivals.lock().unwrap().pop_front();
        let panics = self.script.takings_panic;
        if panics || next.is_some() {
            self.script
                .called(Some(&self.organisation), Call::Take(lease));
        }
        let (answer, takes) = next.map_or((Ok(Taking::Nothing), None), |(answer, takes)| {
            (answer, Some(takes))
        });
        async move {
            assert!(!panics, "the script makes a taking panic");
            after(takes, answer).await
        }
    }

    fn keep_untaken(
        &self,
        lease: LeaseNumber,
    ) -> impl Future<Output = Result<Option<ArrivalNumber>, Failure>> + Send {
        self.script
            .called(Some(&self.organisation), Call::Untaken(lease));
        ready(self.script.untaken.clone())
    }

    fn follow(
        &self,
        lease: LeaseNumber,
        limit: NonZeroU16,
    ) -> impl Future<Output = Result<Following, Failure>> + Send {
        self.script
            .called(Some(&self.organisation), Call::Follow(lease, limit));
        let answer = if self.script.fails(Step::Follow) {
            Err(BUSY)
        } else if self.script.superseding_in.as_ref() == Some(&self.organisation) {
            Ok(Following::Superseded)
        } else {
            Ok(Following::Followed {
                lines: 0,
                more: false,
                unread: Vec::new(),
            })
        };
        after(self.script.following, answer)
    }

    fn due(&self, limit: NonZeroU16) -> impl Future<Output = Result<Vec<CardId>, Failure>> + Send {
        self.script
            .called(Some(&self.organisation), Call::Due(limit));
        if self.script.fails(Step::Due) {
            return ready(Err(BUSY));
        }
        let mut due = self.script.due[&self.organisation].clone();
        due.truncate(limit.get().into());
        ready(Ok(due))
    }

    fn advance(
        &self,
        lease: LeaseNumber,
        card: CardId,
    ) -> impl Future<Output = Result<Advanced, Failure>> + Send {
        self.script
            .called(Some(&self.organisation), Call::Advance(lease, card));
        let takes = self.script.taking.get(&card).copied();
        async move {
            self.script.panics(Part::Advance, card);
            after(takes, self.script.advanced(card)).await
        }
    }

    /// The call is kept where a test has an organisation owe an effect, and not where none does. None is due while the forge rests, by the script's time.
    fn owed(
        &self,
        limit: NonZeroU16,
        rest: Option<Time>,
    ) -> impl Future<Output = Result<Vec<KeptEffect>, Failure>> + Send {
        if !self.script.owing.is_empty() {
            self.script
                .called(Some(&self.organisation), Call::Owed(limit));
        }
        if self.script.fails(Step::Owed) {
            return ready(Err(BUSY));
        }
        let rests = self.script.rests(rest);
        let mine = |owing: &&super::Owing| !rests && owing.organisation == self.organisation;
        let owed = self.script.owing.iter().filter(mine);
        let most = owed.take(limit.get().into());
        ready(Ok(most.map(|owing| owing.effect).collect()))
    }

    /// The try writes the rest that it began, where a script says one, before all else that it does. The runtime's paused clock moves by itself as the call waits, so that a caller that waits less cuts it.
    fn perform(
        &self,
        effect: EffectId,
        rest: &mut Option<Rest>,
    ) -> impl Future<Output = Result<Performed, Failure>> + Send {
        let mut owing = self.script.owing.iter();
        let owing = owing.find(|owing| owing.effect.id == effect).unwrap();
        let EffectKey::ReadPulls(card) = owing.effect.key;
        self.script
            .called(Some(&self.organisation), Call::Perform(effect, card));
        let resting = self.script.resting.iter();
        let mut began = resting.filter(move |(rested, _)| *rested == card);
        async move {
            *rest = began.next().map(|(_, rest)| *rest);
            self.script.panics(Part::Perform, card);
            if !owing.takes.is_zero() {
                time::sleep(owing.takes).await;
            }
            owing.answer.clone()
        }
    }

    fn keep_untried(&self, effect: EffectId) -> impl Future<Output = Result<(), Failure>> + Send {
        self.script
            .called(Some(&self.organisation), Call::Untried(effect));
        let mut owing = self.script.owing.iter();
        let owing = owing.find(|owing| owing.effect.id == effect).unwrap();
        let EffectKey::ReadPulls(card) = owing.effect.key;
        async move {
            self.script.panics(Part::Untried, card);
            match self.script.untried.clone() {
                Some(kept) => kept,
                None => pending().await,
            }
        }
    }

    fn keep_failure(
        &self,
        lease: LeaseNumber,
        card: CardId,
    ) -> impl Future<Output = Result<Failing, Failure>> + Send {
        self.script
            .called(Some(&self.organisation), Call::Keep(lease, card));
        ready(self.script.keeping.clone())
    }
}
