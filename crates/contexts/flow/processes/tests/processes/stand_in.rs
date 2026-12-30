// SPDX-License-Identifier: Apache-2.0
//! A stand-in for the engine's use cases, in the cell and in each of its organisations: it answers each call as the test scripts it, a failure among the answers, and keeps the calls in their order, and reads each card's pulls through landing, over landing's stand-in for the forge, as scripted.

use std::collections::{BTreeMap, VecDeque};
use std::future::{Future, ready};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use flow_application::testing::Scripted;
pub(crate) use flow_application::testing::pull;
use flow_application::{
    Advanced, ArrivalNumber, Engine, Failing, Failure, Lease, LeaseNumber, Reading, Taking,
};
use tokio::time;
use wire::access::OrganisationId;
use wire::board::{CardId, LinkAdded, LinkId, LinkKind, Target};
use wire::landing::{ForgeFailure, PullFound, PullRef};
use wire::{Open, Time};

pub(crate) use self::call::Call;
pub(crate) use self::values::{
    acme, advanced, at, card, each, held, lease, not_advanced, open, organisation, worked,
};
use self::within::Within;

mod call;
mod values;
mod within;

/// A call of a beat that a script makes fail, before any advance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    /// `hold`.
    Hold,
    /// `organisations_with_work`.
    Working,
    /// `in_organisation`.
    Within,
    /// `follow`.
    Follow,
    /// `due`.
    Due,
}

/// A part of a card's step that a script makes panic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    /// `look`.
    Look,
    /// `read`.
    Read,
    /// `advance`.
    Advance,
}

/// The stand-in of the cell, whose organisations are those that have work, and the one that each of them gives.
pub(crate) struct StandIn {
    /// The script, which the stand-in in each organisation shares.
    script: Arc<Script>,
}

/// What each call answers, as scripted, and the calls made.
struct Script {
    /// What each `hold` answers, in order; the last answers every later one.
    holds: Mutex<VecDeque<Option<Lease>>>,
    /// What each `renew` answers, or the lease that it is asked for where none is scripted.
    renewing: Option<Result<Option<Lease>, Failure>>,
    /// What each `give_back` answers.
    giving_back: Result<(), Failure>,
    /// How long the advance of a card takes, by the runtime's paused clock; a card not here takes no time.
    taking: BTreeMap<CardId, Duration>,
    /// How long each asking for the lease takes, a `hold` or a `renew`, by that clock, or none where it takes no time.
    asking: Option<Duration>,
    /// How long each `follow` takes, by that clock, or none where it takes no time.
    following: Option<Duration>,
    /// What each taking answers, in order, each with how long it takes by that clock; one past them finds nothing left.
    arrivals: Mutex<VecDeque<(Result<Taking, Failure>, Duration)>>,
    /// What keeping that a taking failed answers: the arrival set aside, or none.
    untaken: Result<Option<ArrivalNumber>, Failure>,
    /// Whether every taking panics once it is polled.
    takings_panic: bool,
    /// The organisations that have work, each with the cards that its `due` answers, as many as it is asked for at most.
    due: BTreeMap<OrganisationId, Vec<CardId>>,
    /// The organisation in which the engine's use cases are not given, if one is.
    shut: Option<OrganisationId>,
    /// The card whose advance fails, if one does, and with what.
    failing: Option<(CardId, Failure)>,
    /// What keeping any card's failure answers.
    keeping: Result<Failing, Failure>,
    /// The card whose advance answers other than that its run is retired, and what it answers, if one does.
    answering: Option<(CardId, Advanced)>,
    /// The organisation in which the follow finds the lease another's, if one does.
    superseding_in: Option<OrganisationId>,
    /// The call that fails in each beat, in order, or none; a beat past the script fails in none.
    fails: Mutex<VecDeque<Option<Step>>>,
    /// The call that fails in the beat in flight, or none.
    failing_now: Mutex<Option<Step>>,
    /// The calls made, in order, each with its organisation where it was made in one.
    calls: Mutex<Vec<(Option<OrganisationId>, Call)>>,
    /// The card whose look fails, if one does.
    unlooked: Option<CardId>,
    /// The part of a card's step that panics, with its card, if one does.
    panicking: Option<(Part, CardId)>,
    /// The links of the kind `pull` that each card's look finds due a read; a card not here has none.
    links: BTreeMap<CardId, Vec<LinkAdded>>,
    /// The store's time that each look answers.
    at: Mutex<Time>,
    /// Landing's stand-in for the forge, which answers each pull as scripted, missing where it is not, and keeps each asking.
    forge: Scripted,
    /// What each advance was given of its card's pulls, with its card, in order.
    readings: Mutex<Vec<(CardId, Reading)>>,
}

impl StandIn {
    /// Returns a stand-in whose holds answer `holds`, in order, where the organisation [`acme`] alone has work, whose cards due are `due`, and whose advance of `failing` fails, which is kept as failing since the tests' first instant.
    pub(crate) fn new(holds: &[Option<Lease>], due: &[CardId], failing: Option<CardId>) -> Self {
        let script = Script {
            holds: Mutex::new(holds.iter().copied().collect()),
            renewing: None,
            giving_back: Ok(()),
            taking: BTreeMap::new(),
            asking: None,
            following: None,
            arrivals: Mutex::default(),
            untaken: Ok(None),
            takings_panic: false,
            due: BTreeMap::from([(acme(), due.to_vec())]),
            shut: None,
            failing: failing.map(|card| (card, Failure::NoSuchCard(card))),
            keeping: Ok(Failing::Since(at(0))),
            answering: None,
            superseding_in: None,
            fails: Mutex::new(VecDeque::new()),
            failing_now: Mutex::new(None),
            calls: Mutex::new(Vec::new()),
            unlooked: None,
            panicking: None,
            links: BTreeMap::new(),
            at: Mutex::new(at(0)),
            forge: Scripted::default(),
            readings: Mutex::new(Vec::new()),
        };
        Self {
            script: Arc::new(script),
        }
    }

    /// Returns a stand-in whose holds answer lease 1, where each of `due` has work, with its cards due.
    pub(crate) fn among(due: impl IntoIterator<Item = (OrganisationId, Vec<CardId>)>) -> Self {
        Self::new(&[Some(lease(1))], &[], None)
            .scripted(|script| script.due = due.into_iter().collect())
    }

    /// Returns the stand-in with its script changed by `change`, before a call is made of it.
    fn scripted(mut self, change: impl FnOnce(&mut Script)) -> Self {
        change(Arc::get_mut(&mut self.script).unwrap());
        self
    }

    /// Returns the stand-in that gives no use case in `organisation`.
    pub(crate) fn shut_in(self, organisation: OrganisationId) -> Self {
        self.scripted(|script| script.shut = Some(organisation))
    }

    /// Returns the stand-in whose look at `card` fails.
    pub(crate) fn unlooked_at(self, card: CardId) -> Self {
        self.scripted(|script| script.unlooked = Some(card))
    }

    /// Returns the stand-in in which `part` of the step of `card` panics.
    pub(crate) fn panicking_at(self, part: Part, card: CardId) -> Self {
        self.scripted(|script| script.panicking = Some((part, card)))
    }

    /// Returns the stand-in whose advance of `card` fails.
    pub(crate) fn failing_at(self, card: CardId) -> Self {
        self.failing_with(card, Failure::NoSuchCard(card))
    }

    /// Returns the stand-in whose advance of `card` fails with `failure`.
    pub(crate) fn failing_with(self, card: CardId, failure: Failure) -> Self {
        self.scripted(|script| script.failing = Some((card, failure)))
    }

    /// Returns the stand-in whose every renewal of a lease answers `renewed`.
    pub(crate) fn renewing(self, renewed: Result<Option<Lease>, Failure>) -> Self {
        self.scripted(|script| script.renewing = Some(renewed))
    }

    /// Returns the stand-in whose every give-back of a lease fails with `failure`.
    pub(crate) fn not_giving_back(self, failure: Failure) -> Self {
        self.scripted(|script| script.giving_back = Err(failure))
    }

    /// Returns the stand-in whose advance of `card` takes `seconds`, by which it moves the runtime's paused clock.
    pub(crate) fn taking(self, card: CardId, seconds: u64) -> Self {
        self.scripted(|script| {
            script.taking.insert(card, Duration::from_secs(seconds));
        })
    }

    /// Returns the stand-in whose every hold and every renewal of a lease takes `seconds`, by which it moves the runtime's paused clock.
    pub(crate) fn asking_takes(self, seconds: u64) -> Self {
        self.scripted(|script| script.asking = Some(Duration::from_secs(seconds)))
    }

    /// Returns the stand-in whose every follow takes `seconds`, by which it moves the runtime's paused clock.
    pub(crate) fn following_takes(self, seconds: u64) -> Self {
        self.scripted(|script| script.following = Some(Duration::from_secs(seconds)))
    }

    /// Returns the stand-in whose takings answer `answers`, in order, each after `seconds`, by which it moves the runtime's paused clock.
    pub(crate) fn arrived(self, answers: &[Result<Taking, Failure>], seconds: u64) -> Self {
        let takes = Duration::from_secs(seconds);
        let arrivals = answers.iter().map(|answer| (answer.clone(), takes));
        self.scripted(|script| script.arrivals = Mutex::new(arrivals.collect()))
    }

    /// Returns the stand-in that answers `kept` where it is to keep that a taking failed.
    pub(crate) fn untaken(self, kept: Result<Option<ArrivalNumber>, Failure>) -> Self {
        self.scripted(|script| script.untaken = kept)
    }

    /// Returns the stand-in whose every taking panics.
    pub(crate) fn panicking_as_it_takes(self) -> Self {
        self.scripted(|script| script.takings_panic = true)
    }

    /// Returns the stand-in that answers `kept` where it is to keep a card's failure.
    pub(crate) fn keeping(self, kept: Result<Failing, Failure>) -> Self {
        self.scripted(|script| script.keeping = kept)
    }

    /// Returns the stand-in whose card `card` holds the link numbered `n`, of the kind `pull`, to pull `n`, due a read, which the forge answers `answer`.
    pub(crate) fn pull(
        self,
        card: CardId,
        n: u32,
        answer: Result<PullFound, ForgeFailure>,
    ) -> Self {
        self.scripted(|script| {
            script.forge.script(pull(n), answer);
            script.links.entry(card).or_default().push(LinkAdded {
                link: link(n),
                kind: LinkKind::pull(),
                target: Open::Known(Target::Address(pull(n).to_string())),
            });
        })
    }

    /// Sets the store's time that each look answers to `seconds` after the tests' first instant.
    pub(crate) fn at(&self, seconds: u32) {
        *self.script.at.lock().unwrap() = at(seconds);
    }

    /// Returns the pulls of each asking of the forge, in order.
    pub(crate) fn asked(&self) -> Vec<Vec<PullRef>> {
        self.script.forge.asked()
    }

    /// Returns what each advance was given of its card's pulls, with its card, in order, as whether it was read and when it may be read where it was not: `Ok(())` for a reading, and `Err(until)` for none.
    pub(crate) fn readings(&self) -> Vec<(CardId, Result<(), Option<Time>>)> {
        self.script
            .readings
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
    pub(crate) fn superseded_at(self, card: CardId) -> Self {
        self.scripted(|script| script.answering = Some((card, Advanced::Superseded)))
    }

    /// Returns the stand-in whose advance of `card` passes it over.
    pub(crate) fn passing_over(self, card: CardId) -> Self {
        self.scripted(|script| script.answering = Some((card, Advanced::PassedOver)))
    }

    /// Returns the stand-in whose follow in `organisation` finds the lease another's.
    pub(crate) fn superseded_in(self, organisation: OrganisationId) -> Self {
        self.scripted(|script| script.superseding_in = Some(organisation))
    }

    /// Returns the stand-in whose beats fail, in order, each at the call that `fails` gives, or at none.
    pub(crate) fn failing_in(self, fails: &[Option<Step>]) -> Self {
        *self.script.fails.lock().unwrap() = fails.iter().copied().collect();
        self
    }

    /// Returns the calls made, in order.
    pub(crate) fn calls(&self) -> Vec<Call> {
        let calls = self.script.calls.lock().unwrap();
        calls.iter().map(|(_, call)| *call).collect()
    }

    /// Returns the calls made in an organisation, in order, each with its organisation.
    pub(crate) fn calls_within(&self) -> Vec<(OrganisationId, Call)> {
        let calls = self.script.calls.lock().unwrap();
        calls
            .iter()
            .filter_map(|(organisation, call)| organisation.clone().map(|it| (it, *call)))
            .collect()
    }

    /// Returns the organisations in which the engine followed the log, in order: one for each portion that began.
    pub(crate) fn followed(&self) -> Vec<OrganisationId> {
        let calls = self.calls_within().into_iter();
        calls
            .filter(|(_, call)| call.is_follow())
            .map(|(organisation, _)| organisation)
            .collect()
    }

    /// Returns how many beats began: how many holds were asked.
    pub(crate) fn beats(&self) -> usize {
        self.calls().iter().filter(|call| call.is_hold()).count()
    }
}

impl Script {
    /// Keeps `call`, made in `organisation` where one is given.
    fn called(&self, organisation: Option<&OrganisationId>, call: Call) {
        self.calls
            .lock()
            .unwrap()
            .push((organisation.cloned(), call));
    }

    /// Begins a beat, and returns what its hold answers.
    fn held(&self) -> Result<Option<Lease>, Failure> {
        *self.failing_now.lock().unwrap() = self.fails.lock().unwrap().pop_front().flatten();
        if self.fails(Step::Hold) {
            return Err(BUSY);
        }
        let mut holds = self.holds.lock().unwrap();
        let answer = if holds.len() > 1 {
            holds.pop_front()
        } else {
            holds.front().copied()
        };
        Ok(answer.flatten())
    }

    /// Returns whether `step` fails in the beat in flight.
    fn fails(&self, step: Step) -> bool {
        *self.failing_now.lock().unwrap() == Some(step)
    }

    /// Panics where `part` of the step of `card` is scripted to.
    fn panics(&self, part: Part, card: CardId) {
        assert!(
            self.panicking != Some((part, card)),
            "the script makes {part:?} of {card} panic"
        );
    }

    /// Returns what the advance of `card` answers.
    fn advanced(&self, card: CardId) -> Result<Advanced, Failure> {
        match (&self.failing, &self.answering) {
            (Some((of, failure)), _) if *of == card => Err(failure.clone()),
            (_, Some((of, answer))) if *of == card => Ok(answer.clone()),
            (Some(_) | None, Some(_) | None) => Ok(Advanced::Retired),
        }
    }
}

/// Returns `answer` once `takes` has gone, by which it moves the runtime's paused clock, or at once where it is none.
async fn after<T>(takes: Option<Duration>, answer: T) -> T {
    if let Some(takes) = takes {
        time::advance(takes).await;
    }
    answer
}

/// The failure that a scripted call answers: the flow's store busy.
pub(crate) const BUSY: Failure = Failure::Flow(flow_ports::Failure::Busy);

impl Engine for StandIn {
    type Within = Within;

    fn hold(
        &self,
        mine: Option<LeaseNumber>,
    ) -> impl Future<Output = Result<Option<Lease>, Failure>> + Send {
        self.script.called(None, Call::Hold(mine));
        after(self.script.asking, self.script.held())
    }

    fn renew(
        &self,
        lease: LeaseNumber,
    ) -> impl Future<Output = Result<Option<Lease>, Failure>> + Send {
        self.script.called(None, Call::Renew(lease));
        let renewed = self.script.renewing.clone();
        let answer = renewed.unwrap_or_else(|| Ok(Some(values::lease(lease.get().get()))));
        after(self.script.asking, answer)
    }

    fn give_back(&self, lease: LeaseNumber) -> impl Future<Output = Result<(), Failure>> + Send {
        self.script.called(None, Call::GiveBack(lease));
        ready(self.script.giving_back.clone())
    }

    fn organisations_with_work(
        &self,
    ) -> impl Future<Output = Result<Vec<OrganisationId>, Failure>> + Send {
        self.script.called(None, Call::Working);
        if self.script.fails(Step::Working) {
            return ready(Err(BUSY));
        }
        ready(Ok(self.script.due.keys().cloned().collect()))
    }

    fn in_organisation(
        &self,
        organisation: &OrganisationId,
    ) -> impl Future<Output = Result<Within, Failure>> + Send {
        if self.script.fails(Step::Within) || self.script.shut.as_ref() == Some(organisation) {
            return ready(Err(BUSY));
        }
        ready(Ok(Within {
            script: Arc::clone(&self.script),
            organisation: organisation.clone(),
        }))
    }
}

/// The number past which the links' ids are numbered, so that a link's id never meets a card's.
const LINKS: u128 = 0xa_0000;

/// Returns the link numbered `n`'s id, past [`LINKS`].
fn link(n: u32) -> LinkId {
    LinkId::numbered(LINKS + u128::from(n))
}
