// SPDX-License-Identifier: Apache-2.0
//! A stand-in for the engine's use cases: it answers each call as the test scripts it, and keeps the calls in their order.

use std::collections::VecDeque;
use std::future::{Future, ready};
use std::num::{NonZeroU16, NonZeroU64};
use std::str::FromStr;
use std::sync::Mutex;

use flow_application::{Advanced, Engine, Failure, Following, Lease, LeaseNumber};
use serde_json::json;
use wire::Time;
use wire::board::CardId;

/// A call that the loop made of the engine, with what it gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Call {
    /// `hold`, for the lease numbered as given, or none.
    Hold(Option<LeaseNumber>),
    /// `follow`, for the lease, at most the lines given.
    Follow(LeaseNumber, NonZeroU16),
    /// `due`, at most the cards given.
    Due(NonZeroU16),
    /// `advance` of the card, for the lease.
    Advance(LeaseNumber, CardId),
}

/// The stand-in: what each call answers, as scripted, and the calls made.
pub(crate) struct StandIn {
    /// What each `hold` answers, in order; the last answers every later one.
    holds: Mutex<VecDeque<Option<Lease>>>,
    /// The cards that each `due` answers.
    due: Vec<CardId>,
    /// The card whose advance fails, if one does.
    failing: Option<CardId>,
    /// The calls made, in order.
    calls: Mutex<Vec<Call>>,
}

impl Call {
    /// Returns whether the call is a `hold`.
    pub(crate) const fn is_hold(self) -> bool {
        match self {
            Self::Hold(_) => true,
            Self::Follow(_, _) | Self::Due(_) | Self::Advance(_, _) => false,
        }
    }

    /// Returns whether the call is an `advance`.
    pub(crate) const fn is_advance(self) -> bool {
        match self {
            Self::Advance(_, _) => true,
            Self::Hold(_) | Self::Follow(_, _) | Self::Due(_) => false,
        }
    }
}

impl StandIn {
    /// Returns a stand-in whose holds answer `holds`, in order, whose cards due are `due`, and whose advance of `failing` fails.
    pub(crate) fn new(holds: &[Option<Lease>], due: &[CardId], failing: Option<CardId>) -> Self {
        Self {
            holds: Mutex::new(holds.iter().copied().collect()),
            due: due.to_vec(),
            failing,
            calls: Mutex::new(Vec::new()),
        }
    }

    /// Returns the calls made, in order.
    pub(crate) fn calls(&self) -> Vec<Call> {
        self.calls.lock().unwrap().clone()
    }

    /// Returns how many beats began: how many holds were asked.
    pub(crate) fn beats(&self) -> usize {
        self.calls().iter().filter(|call| call.is_hold()).count()
    }

    /// Keeps `call`.
    fn called(&self, call: Call) {
        self.calls.lock().unwrap().push(call);
    }
}

impl Engine for StandIn {
    fn hold(
        &self,
        mine: Option<LeaseNumber>,
    ) -> impl Future<Output = Result<Option<Lease>, Failure>> + Send {
        self.called(Call::Hold(mine));
        let mut holds = self.holds.lock().unwrap();
        let answer = if holds.len() > 1 {
            holds.pop_front()
        } else {
            holds.front().copied()
        };
        ready(Ok(answer.flatten()))
    }

    fn follow(
        &self,
        lease: LeaseNumber,
        limit: NonZeroU16,
    ) -> impl Future<Output = Result<Following, Failure>> + Send {
        self.called(Call::Follow(lease, limit));
        ready(Ok(Following::Followed {
            lines: 0,
            more: false,
        }))
    }

    fn due(&self, limit: NonZeroU16) -> impl Future<Output = Result<Vec<CardId>, Failure>> + Send {
        self.called(Call::Due(limit));
        ready(Ok(self.due.clone()))
    }

    fn advance(
        &self,
        lease: LeaseNumber,
        card: CardId,
    ) -> impl Future<Output = Result<Advanced, Failure>> + Send {
        self.called(Call::Advance(lease, card));
        if self.failing == Some(card) {
            return ready(Err(Failure::NoSuchCard(card)));
        }
        ready(Ok(Advanced::Retired))
    }
}

/// Returns the lease numbered `n`.
pub(crate) fn lease(n: u64) -> Lease {
    let until: Time = serde_json::from_value(json!("2027-01-01T00:00:45Z")).unwrap();
    Lease {
        number: LeaseNumber::new(NonZeroU64::new(n).unwrap()),
        until,
    }
}

/// Returns the card whose id ends in `n`.
pub(crate) fn card(n: u32) -> CardId {
    CardId::from_str(&format!("00000000-0000-0000-0000-{n:012}")).unwrap()
}
