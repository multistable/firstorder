// SPDX-License-Identifier: Apache-2.0
//! A stand-in for the engine's use cases: it answers each call as the test scripts it, a failure among the answers, and keeps the calls in their order, with landing over a stand-in forge that answers each card's pull as scripted; and one for the loop's ticks, with the stop that comes once they run out.

use std::collections::{BTreeMap, VecDeque};
use std::future::{Future, poll_fn, ready};
use std::num::{NonZeroU16, NonZeroU64};
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::Poll;

use firstorder_flow_processes::Ticks;
use flow_application::{
    Advanced, Engine, Failure, Following, Landing, Lease, LeaseNumber, Look, Read, Reading,
};
use landing_ports::Forge;
use serde_json::json;
use wire::board::{CardId, LinkAdded, LinkId, LinkKind, Target};
use wire::landing::{Account, ForgeFailure, PullFound, PullRef, PullState};
use wire::{Open, Time};

/// What the stand-in forge answers of each pull, as scripted, and the pulls of each asking, in order.
#[derive(Clone, Default)]
struct Pulls {
    /// What it answers of each pull; a pull not scripted is missing.
    answers: Arc<Mutex<BTreeMap<PullRef, Result<PullFound, ForgeFailure>>>>,
    /// The pulls of each asking, in order.
    asked: Arc<Mutex<Vec<Vec<PullRef>>>>,
}

impl Forge for Pulls {
    fn read(
        &self,
        pulls: &[PullRef],
    ) -> impl Future<Output = Vec<Result<PullFound, ForgeFailure>>> + Send {
        self.asked.lock().unwrap().push(pulls.to_vec());
        let answers = self.answers.lock().unwrap();
        ready(
            pulls
                .iter()
                .map(|pull| {
                    answers
                        .get(pull)
                        .cloned()
                        .unwrap_or(Err(ForgeFailure::Missing))
                })
                .collect(),
        )
    }
}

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

/// A call of a beat that a script makes fail, before any advance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    /// `hold`.
    Hold,
    /// `follow`.
    Follow,
    /// `due`.
    Due,
}

/// The stand-in: what each call answers, as scripted, and the calls made.
pub(crate) struct StandIn {
    /// What each `hold` answers, in order; the last answers every later one.
    holds: Mutex<VecDeque<Option<Lease>>>,
    /// The cards that each `due` answers.
    due: Vec<CardId>,
    /// The card whose advance fails, if one does.
    failing: Option<CardId>,
    /// The card whose advance finds the lease another's, if one does.
    superseding: Option<CardId>,
    /// The call that fails in each beat, in order, or none; a beat past the script fails in none.
    fails: Mutex<VecDeque<Option<Step>>>,
    /// The call that fails in the beat in flight, or none.
    failing_now: Mutex<Option<Step>>,
    /// The calls made, in order.
    calls: Mutex<Vec<Call>>,
    /// The card whose look fails, if one does.
    unlooked: Option<CardId>,
    /// The links of the kind `pull` that each card's look finds due a read; a card not here has none.
    links: BTreeMap<CardId, Vec<LinkAdded>>,
    /// The store's time that each look answers.
    at: Mutex<Time>,
    /// The stand-in forge, which landing reads.
    pulls: Pulls,
    /// Landing, over the stand-in forge.
    landing: Landing,
    /// What each advance was given of its card's pulls, with its card, in order.
    readings: Mutex<Vec<(CardId, Reading)>>,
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
        let pulls = Pulls::default();
        Self {
            holds: Mutex::new(holds.iter().copied().collect()),
            due: due.to_vec(),
            failing,
            superseding: None,
            fails: Mutex::new(VecDeque::new()),
            failing_now: Mutex::new(None),
            calls: Mutex::new(Vec::new()),
            unlooked: None,
            links: BTreeMap::new(),
            at: Mutex::new(at(0)),
            landing: Landing::new(pulls.clone()),
            pulls,
            readings: Mutex::new(Vec::new()),
        }
    }

    /// Returns the stand-in whose look at `card` fails.
    pub(crate) const fn unlooked_at(mut self, card: CardId) -> Self {
        self.unlooked = Some(card);
        self
    }

    /// Returns the stand-in whose card `card` holds the link numbered `n`, of the kind `pull`, to pull `n`, due a read, which the forge answers `answer`.
    pub(crate) fn pull(
        mut self,
        card: CardId,
        n: u32,
        answer: Result<PullFound, ForgeFailure>,
    ) -> Self {
        self.pulls.answers.lock().unwrap().insert(pull(n), answer);
        self.links.entry(card).or_default().push(LinkAdded {
            link: link(n),
            kind: LinkKind::pull(),
            target: Open::Known(Target::Address(pull(n).to_string())),
        });
        self
    }

    /// Sets the store's time that each look answers to `seconds` after the tests' first instant.
    pub(crate) fn at(&self, seconds: u32) {
        *self.at.lock().unwrap() = at(seconds);
    }

    /// Returns the pulls of each asking of the forge, in order.
    pub(crate) fn asked(&self) -> Vec<Vec<PullRef>> {
        self.pulls.asked.lock().unwrap().clone()
    }

    /// Returns what each advance was given of its card's pulls, with its card, in order, as whether it was read and when it may be read where it was not: `Ok(())` for a reading, and `Err(until)` for none.
    pub(crate) fn readings(&self) -> Vec<(CardId, Result<(), Option<Time>>)> {
        self.readings
            .lock()
            .unwrap()
            .iter()
            .map(|(card, reading)| {
                let read = match reading {
                    Reading::Read(_) => Ok(()),
                    Reading::Unread { until } => Err(*until),
                };
                (*card, read)
            })
            .collect()
    }

    /// Returns the stand-in whose advance of `card` finds the lease another's.
    pub(crate) const fn superseded_at(mut self, card: CardId) -> Self {
        self.superseding = Some(card);
        self
    }

    /// Returns the stand-in whose beats fail, in order, each at the call that `fails` gives, or at none.
    pub(crate) fn failing_in(self, fails: &[Option<Step>]) -> Self {
        *self.fails.lock().unwrap() = fails.iter().copied().collect();
        self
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

    /// Returns whether `step` fails in the beat in flight.
    fn fails(&self, step: Step) -> bool {
        *self.failing_now.lock().unwrap() == Some(step)
    }
}

/// The failure that a scripted call answers: the flow's store busy.
pub(crate) const BUSY: Failure = Failure::Flow(flow_ports::Failure::Busy);

impl Engine for StandIn {
    fn hold(
        &self,
        mine: Option<LeaseNumber>,
    ) -> impl Future<Output = Result<Option<Lease>, Failure>> + Send {
        self.called(Call::Hold(mine));
        *self.failing_now.lock().unwrap() = self.fails.lock().unwrap().pop_front().flatten();
        if self.fails(Step::Hold) {
            return ready(Err(BUSY));
        }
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
        if self.fails(Step::Follow) {
            return ready(Err(BUSY));
        }
        ready(Ok(Following::Followed {
            lines: 0,
            more: false,
        }))
    }

    fn due(&self, limit: NonZeroU16) -> impl Future<Output = Result<Vec<CardId>, Failure>> + Send {
        self.called(Call::Due(limit));
        if self.fails(Step::Due) {
            return ready(Err(BUSY));
        }
        ready(Ok(self.due.clone()))
    }

    fn look(&self, card: CardId) -> impl Future<Output = Result<Look, Failure>> + Send {
        if self.unlooked == Some(card) {
            return ready(Err(BUSY));
        }
        ready(Ok(Look {
            links: self.links.get(&card).cloned().unwrap_or_default(),
            at: *self.at.lock().unwrap(),
        }))
    }

    fn read<'a>(&'a self, links: &'a [LinkAdded]) -> impl Future<Output = Read> + Send + 'a {
        self.landing.read(links)
    }

    fn advance(
        &self,
        lease: LeaseNumber,
        card: CardId,
        reading: &Reading,
    ) -> impl Future<Output = Result<Advanced, Failure>> + Send {
        self.called(Call::Advance(lease, card));
        self.readings.lock().unwrap().push((card, reading.clone()));
        if self.failing == Some(card) {
            return ready(Err(Failure::NoSuchCard(card)));
        }
        if self.superseding == Some(card) {
            return ready(Ok(Advanced::Superseded));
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

/// Returns the instant `seconds` after the tests' first: the start of 2027.
pub(crate) fn at(seconds: u32) -> Time {
    let first: Time = serde_json::from_value(json!("2027-01-01T00:00:00Z")).unwrap();
    first.plus_seconds(seconds)
}

/// Returns the pull `multistable/firstorder#n`.
pub(crate) fn pull(n: u32) -> PullRef {
    format!("multistable/firstorder#{n}").parse().unwrap()
}

/// Returns the link numbered `n`'s id.
fn link(n: u32) -> LinkId {
    format!("00000000-0000-0000-0000-0000000a{n:04}")
        .parse()
        .unwrap()
}

/// Returns the pull numbered `n` as found open.
pub(crate) fn open(n: u32) -> PullFound {
    PullFound {
        pull: pull(n),
        state: PullState::Open,
        draft: false,
        latest: "4b825dc642cb6eb9a060e54bf8d69288fbee4904".parse().unwrap(),
        branch: "reminder".parse().unwrap(),
        fork: false,
        author: Account::Person("ada".parse().unwrap()),
        text: "Card: FO-12".to_owned(),
    }
}

/// Returns the card whose id ends in `n`.
pub(crate) fn card(n: u32) -> CardId {
    CardId::from_str(&format!("00000000-0000-0000-0000-{n:012}")).unwrap()
}

/// A stand-in for the loop's ticks: each comes at once, without end or as many as given; past them, a tick that never comes, whose wait the stand-in's stop then ends.
pub(crate) struct Ticking {
    /// How many ticks are left to come, or none where they come without end.
    left: Option<usize>,
    /// Whether the loop has waited for a tick past the last.
    waited: Arc<AtomicBool>,
}

impl Ticking {
    /// Returns ticks that come at once, without end.
    pub(crate) fn always() -> Self {
        Self {
            left: None,
            waited: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Returns `count` ticks that come at once, then one that never comes.
    pub(crate) fn only(count: usize) -> Self {
        Self {
            left: Some(count),
            waited: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Returns a stop that comes once the loop waits for a tick past the last.
    pub(crate) fn stop(&self) -> impl Future<Output = ()> + use<> {
        let waited = Arc::clone(&self.waited);
        poll_fn(move |_| {
            if waited.load(Ordering::SeqCst) {
                Poll::Ready(())
            } else {
                Poll::Pending
            }
        })
    }
}

impl Ticks for Ticking {
    fn tick(&mut self) -> impl Future<Output = ()> + Send {
        let comes = match &mut self.left {
            None => true,
            Some(0) => false,
            Some(left) => {
                *left -= 1;
                true
            }
        };
        let waited = Arc::clone(&self.waited);
        poll_fn(move |context| {
            if comes {
                return Poll::Ready(());
            }
            // The first look wakes the loop once, so that it looks at its stop again; it never comes.
            if !waited.swap(true, Ordering::SeqCst) {
                context.waker().wake_by_ref();
            }
            Poll::Pending
        })
    }
}
