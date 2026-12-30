// SPDX-License-Identifier: Apache-2.0
//! The stand-in for the engine's use cases in one organisation, on the script that the cell's shares.

use std::future::{Future, ready};
use std::num::NonZeroU16;
use std::sync::Arc;

use flow_application::{
    Advanced, ArrivalNumber, Asking, Failing, Failure, Following, InOrganisation, Landing,
    LeaseNumber, Look, Reading, Taking,
};
use wire::access::OrganisationId;
use wire::board::{CardId, LinkAdded};

use super::{BUSY, Call, Part, Script, Step, after};

/// The stand-in in one organisation.
pub(crate) struct Within {
    /// The script, which the cell's shares.
    pub(super) script: Arc<Script>,
    /// The organisation.
    pub(super) organisation: OrganisationId,
}

impl InOrganisation for Within {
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

    fn look(&self, card: CardId) -> impl Future<Output = Result<Look, Failure>> + Send {
        self.script.panics(Part::Look, card);
        if self.script.unlooked == Some(card) {
            return ready(Err(BUSY));
        }
        ready(Ok(Look {
            links: self.script.links.get(&card).cloned().unwrap_or_default(),
            at: *self.script.at.lock().unwrap(),
        }))
    }

    fn read<'a>(&'a self, links: &'a [LinkAdded]) -> impl Future<Output = Asking> + Send + 'a {
        let landing = Landing::new(self.script.forge.clone());
        async move {
            let mut held = self.script.links.iter();
            if let Some((card, _)) = held.find(|(_, held)| held.as_slice() == links) {
                self.script.panics(Part::Read, *card);
            }
            landing.read(links).await
        }
    }

    fn advance(
        &self,
        lease: LeaseNumber,
        card: CardId,
        reading: &Reading,
    ) -> impl Future<Output = Result<Advanced, Failure>> + Send {
        self.script
            .called(Some(&self.organisation), Call::Advance(lease, card));
        self.script
            .readings
            .lock()
            .unwrap()
            .push((card, reading.clone()));
        self.script.panics(Part::Advance, card);
        let takes = self.script.taking.get(&card).copied();
        after(takes, self.script.advanced(card))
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
