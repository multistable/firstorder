// SPDX-License-Identifier: Apache-2.0
//! A stand-in for the engine's use cases, in the cell and in each of its organisations: it answers each call as the test scripts it, a failure among the answers, and keeps the calls in their order.

use std::collections::{BTreeMap, VecDeque};
use std::future::{Future, ready};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use flow_application::{
    Advanced, ArrivalNumber, Engine, Failing, Failure, KeptEffect, Lease, LeaseNumber, Looking,
    Performed, Rest, Taking,
};
use tokio::time;
use wire::Time;
use wire::access::OrganisationId;
use wire::board::CardId;

pub(crate) use self::call::Call;
pub(crate) use self::values::{
    acme, advanced, at, back, card, each, effect, handed, held, lease, not_advanced, organisation,
    owes, settled, worked,
};
use self::within::Within;

mod call;
mod values;
mod within;

/// A call of a beat, but an advance and an effect's performing, that a script makes fail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    /// `hold`.
    Hold,
    /// `organisations_followed`.
    Places,
    /// `organisations_with_work`.
    Working,
    /// `in_organisation`.
    Within,
    /// `follow`.
    Follow,
    /// `due`.
    Due,
    /// `owed`.
    Owed,
}

/// What the engine does for a card that a script makes panic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    /// `advance`.
    Advance,
    /// `perform`, of the card's effect.
    Perform,
    /// `keep_untried`, of the card's effect.
    Untried,
}

/// An effect that a script has an organisation owe, due from the start and again after each try.
struct Owing {
    /// The organisation.
    organisation: OrganisationId,
    /// The effect.
    effect: KeptEffect,
    /// What performing it answers.
    answer: Result<Performed, Failure>,
    /// How long performing it takes, by the runtime's paused clock.
    takes: Duration,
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
    /// The organisations where an engine has a place, in which the engine looks once under each lease.
    places: Vec<OrganisationId>,
    /// What each look answers, in order, each with how long it takes by that clock; one past them has looked, at once.
    looking: Mutex<VecDeque<(Result<Looking, Failure>, Duration)>>,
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
    /// How many failed beats each asking for a lease that the engine had was given, a `hold` or a `renew`, in order.
    failed_beats: Mutex<Vec<u32>>,
    /// What the engine does for a card that panics, with the card, if anything does.
    panicking: Option<(Part, CardId)>,
    /// The effects owed, in the order that they are due.
    owing: Vec<Owing>,
    /// The cards whose effects' every try begins a rest of the forge, each with the rest.
    resting: Vec<(CardId, Rest)>,
    /// What keeping that an effect failed answers, or none where it never comes back.
    untried: Option<Result<(), Failure>>,
    /// The store's time, by which the forge rests or does not.
    at: Mutex<Time>,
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
            places: Vec::new(),
            looking: Mutex::default(),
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
            failed_beats: Mutex::default(),
            panicking: None,
            owing: Vec::new(),
            resting: Vec::new(),
            untried: Some(Ok(())),
            at: Mutex::new(at(0)),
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

    /// Returns the stand-in in which `part`, for `card`, panics.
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

    /// Returns the stand-in in which `organisation` owes one more effect, due after those before it: the effect of card `n`, as [`effect`] numbers it, whose performing answers `answer` after `seconds`, by the runtime's paused clock.
    pub(crate) fn owing(
        self,
        organisation: &OrganisationId,
        n: u32,
        answer: Result<Performed, Failure>,
        seconds: u64,
    ) -> Self {
        self.scripted(|script| {
            script.owing.push(Owing {
                organisation: organisation.clone(),
                effect: effect(n),
                answer,
                takes: Duration::from_secs(seconds),
            });
        })
    }

    /// Returns the stand-in in which every try of card `n`'s effect begins `rest`, before it ends, fails, panics or is cut.
    pub(crate) fn resting(self, n: u32, rest: Rest) -> Self {
        self.scripted(|script| script.resting.push((card(n), rest)))
    }

    /// Returns the stand-in that answers `kept` where it is to keep that an effect failed.
    pub(crate) fn untried(self, kept: Result<(), Failure>) -> Self {
        self.scripted(|script| script.untried = Some(kept))
    }

    /// Sets the store's time to `seconds` after the tests' first instant.
    pub(crate) fn at(&self, seconds: u32) {
        *self.script.at.lock().unwrap() = at(seconds);
    }

    /// Returns the cards whose effects were performed, in order.
    pub(crate) fn tried(&self) -> Vec<CardId> {
        let calls = self.calls().into_iter();
        calls.filter_map(Call::performed).collect()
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

    /// Returns how many failed beats each asking for a lease that the engine had was given, a `hold` or a `renew`, in order.
    pub(crate) fn failed_beats(&self) -> Vec<u32> {
        self.script.failed_beats.lock().unwrap().clone()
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

    /// Returns whether the forge rests, where it rests until `rest`, by the script's time.
    fn rests(&self, rest: Option<Time>) -> bool {
        rest.is_some_and(|ends| *self.at.lock().unwrap() < ends)
    }

    /// Panics where `part`, for `card`, is scripted to.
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
        mine: Option<(LeaseNumber, u32)>,
    ) -> impl Future<Output = Result<Option<Lease>, Failure>> + Send {
        let mine = mine.map(|(number, failed_beats)| {
            self.script.failed_beats.lock().unwrap().push(failed_beats);
            number
        });
        self.script.called(None, Call::Hold(mine));
        after(self.script.asking, self.script.held())
    }

    fn renew(
        &self,
        lease: LeaseNumber,
        failed_beats: u32,
    ) -> impl Future<Output = Result<Option<Lease>, Failure>> + Send {
        self.script.failed_beats.lock().unwrap().push(failed_beats);
        self.script.called(None, Call::Renew(lease));
        let renewed = self.script.renewing.clone();
        let answer = renewed.unwrap_or_else(|| Ok(Some(values::lease(lease.get().get()))));
        after(self.script.asking, answer)
    }

    fn give_back(&self, lease: LeaseNumber) -> impl Future<Output = Result<(), Failure>> + Send {
        self.script.called(None, Call::GiveBack(lease));
        ready(self.script.giving_back.clone())
    }

    /// The call is kept where a test scripts a place, or that the call fails, and not where no engine has one.
    fn organisations_followed(
        &self,
    ) -> impl Future<Output = Result<Vec<OrganisationId>, Failure>> + Send {
        let fails = self.script.fails(Step::Places);
        if fails || !self.script.places.is_empty() {
            self.script.called(None, Call::Places);
        }
        ready(if fails {
            Err(BUSY)
        } else {
            Ok(self.script.places.clone())
        })
    }

    /// Each organisation that a script gives has work, but, while the forge rests, by the script's time, one that has no card due and owes an effect.
    fn organisations_with_work(
        &self,
        rest: Option<Time>,
    ) -> impl Future<Output = Result<Vec<OrganisationId>, Failure>> + Send {
        self.script.called(None, Call::Working);
        if self.script.fails(Step::Working) {
            return ready(Err(BUSY));
        }
        let rests = self.script.rests(rest);
        let waits = |id: &OrganisationId| {
            let mut owing = self.script.owing.iter();
            rests && owing.any(|owing| owing.organisation == *id)
        };
        let due = self.script.due.iter();
        let working = due.filter(|(id, cards)| !cards.is_empty() || !waits(id));
        ready(Ok(working.map(|(id, _)| id.clone()).collect()))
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
