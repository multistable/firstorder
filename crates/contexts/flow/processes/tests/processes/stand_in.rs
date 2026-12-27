// SPDX-License-Identifier: Apache-2.0
//! A stand-in for the engine's use cases, in the cell and in each of its organisations: it answers each call as the test scripts it, a failure among the answers, and keeps the calls in their order, and reads each card's pulls through landing, over landing's stand-in for the forge, as scripted.

use std::collections::{BTreeMap, VecDeque};
use std::future::{Future, ready};
use std::num::{NonZeroU16, NonZeroU64};
use std::sync::{Arc, Mutex};

use firstorder_flow_processes::{Beat, NotAdvanced, Worked};
pub(crate) use flow_application::testing::pull;
use flow_application::testing::{Scripted, found};
use flow_application::{
    Advanced, Asking, Engine, Failing, Failure, Following, InOrganisation, Landing, Lease,
    LeaseNumber, Look, Reading,
};
use serde_json::json;
use wire::access::OrganisationId;
use wire::board::{CardId, LinkAdded, LinkId, LinkKind, Target};
use wire::landing::{ForgeFailure, PullFound, PullRef, PullState};
use wire::{Open, Time};

/// A call that the loop made of the engine, with what it gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Call {
    /// `hold`, for the lease numbered as given, or none.
    Hold(Option<LeaseNumber>),
    /// `organisations_with_work`.
    Working,
    /// `follow`, for the lease, at most the lines given.
    Follow(LeaseNumber, NonZeroU16),
    /// `due`, at most the cards given.
    Due(NonZeroU16),
    /// `advance` of the card, for the lease.
    Advance(LeaseNumber, CardId),
    /// `keep_failure` of the card, for the lease.
    Keep(LeaseNumber, CardId),
}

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

/// The stand-in of the cell, whose organisations are those that have work, and the one that each of them gives.
pub(crate) struct StandIn {
    /// The script, which the stand-in in each organisation shares.
    script: Arc<Script>,
}

/// The stand-in in one organisation.
pub(crate) struct Within {
    /// The script, which the cell's shares.
    script: Arc<Script>,
    /// The organisation.
    organisation: OrganisationId,
}

/// What each call answers, as scripted, and the calls made.
struct Script {
    /// What each `hold` answers, in order; the last answers every later one.
    holds: Mutex<VecDeque<Option<Lease>>>,
    /// The organisations that have work, each with the cards that its `due` answers, as many as it is asked for at most.
    due: BTreeMap<OrganisationId, Vec<CardId>>,
    /// The organisation in which the engine's use cases are not given, if one is.
    shut: Option<OrganisationId>,
    /// The card whose advance fails, if one does.
    failing: Option<CardId>,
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
    /// The links of the kind `pull` that each card's look finds due a read; a card not here has none.
    links: BTreeMap<CardId, Vec<LinkAdded>>,
    /// The store's time that each look answers.
    at: Mutex<Time>,
    /// Landing's stand-in for the forge, which answers each pull as scripted, missing where it is not, and keeps each asking.
    forge: Scripted,
    /// What each advance was given of its card's pulls, with its card, in order.
    readings: Mutex<Vec<(CardId, Reading)>>,
}

impl Call {
    /// Returns whether the call is a `hold`.
    pub(crate) const fn is_hold(self) -> bool {
        match self {
            Self::Hold(_) => true,
            Self::Working
            | Self::Follow(_, _)
            | Self::Due(_)
            | Self::Advance(_, _)
            | Self::Keep(_, _) => false,
        }
    }

    /// Returns whether the call is an `advance`.
    pub(crate) const fn is_advance(self) -> bool {
        match self {
            Self::Advance(_, _) => true,
            Self::Hold(_)
            | Self::Working
            | Self::Follow(_, _)
            | Self::Due(_)
            | Self::Keep(_, _) => false,
        }
    }
}

impl StandIn {
    /// Returns a stand-in whose holds answer `holds`, in order, where the organisation [`acme`] alone has work, whose cards due are `due`, and whose advance of `failing` fails, which is kept as failing since the tests' first instant.
    pub(crate) fn new(holds: &[Option<Lease>], due: &[CardId], failing: Option<CardId>) -> Self {
        let script = Script {
            holds: Mutex::new(holds.iter().copied().collect()),
            due: BTreeMap::from([(acme(), due.to_vec())]),
            shut: None,
            failing,
            keeping: Ok(Failing::Since(at(0))),
            answering: None,
            superseding_in: None,
            fails: Mutex::new(VecDeque::new()),
            failing_now: Mutex::new(None),
            calls: Mutex::new(Vec::new()),
            unlooked: None,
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

    /// Returns the stand-in whose advance of `card` fails.
    pub(crate) fn failing_at(self, card: CardId) -> Self {
        self.scripted(|script| script.failing = Some(card))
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
            .filter(|(_, call)| match call {
                Call::Follow(_, _) => true,
                Call::Hold(_)
                | Call::Working
                | Call::Due(_)
                | Call::Advance(_, _)
                | Call::Keep(_, _) => false,
            })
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

    /// Returns whether `step` fails in the beat in flight.
    fn fails(&self, step: Step) -> bool {
        *self.failing_now.lock().unwrap() == Some(step)
    }
}

/// The failure that a scripted call answers: the flow's store busy.
pub(crate) const BUSY: Failure = Failure::Flow(flow_ports::Failure::Busy);

impl Engine for StandIn {
    type Within = Within;

    fn hold(
        &self,
        mine: Option<LeaseNumber>,
    ) -> impl Future<Output = Result<Option<Lease>, Failure>> + Send {
        let script = &self.script;
        script.called(None, Call::Hold(mine));
        *script.failing_now.lock().unwrap() = script.fails.lock().unwrap().pop_front().flatten();
        if script.fails(Step::Hold) {
            return ready(Err(BUSY));
        }
        let mut holds = script.holds.lock().unwrap();
        let answer = if holds.len() > 1 {
            holds.pop_front()
        } else {
            holds.front().copied()
        };
        ready(Ok(answer.flatten()))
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

impl InOrganisation for Within {
    fn follow(
        &self,
        lease: LeaseNumber,
        limit: NonZeroU16,
    ) -> impl Future<Output = Result<Following, Failure>> + Send {
        self.script
            .called(Some(&self.organisation), Call::Follow(lease, limit));
        if self.script.fails(Step::Follow) {
            return ready(Err(BUSY));
        }
        if self.script.superseding_in.as_ref() == Some(&self.organisation) {
            return ready(Ok(Following::Superseded));
        }
        ready(Ok(Following::Followed {
            lines: 0,
            more: false,
        }))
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
        async move { landing.read(links).await }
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
        if self.script.failing == Some(card) {
            return ready(Err(Failure::NoSuchCard(card)));
        }
        if let Some((of, answer)) = &self.script.answering
            && *of == card
        {
            return ready(Ok(answer.clone()));
        }
        ready(Ok(Advanced::Retired))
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

/// Returns the organisation's id `text`.
pub(crate) fn organisation(text: &str) -> OrganisationId {
    text.parse().unwrap()
}

/// Returns the id of the organisation that has work where a test names none.
pub(crate) fn acme() -> OrganisationId {
    organisation("acme")
}

/// Returns what the engine did in each organisation, in order, in the beat that answered `beaten`.
pub(crate) fn each(
    beaten: Result<Beat, Failure>,
) -> Vec<(OrganisationId, Result<Worked, Failure>)> {
    match beaten {
        Ok(Beat::Held { lease: _, worked }) => worked,
        Ok(Beat::StandsBy) => panic!("the engine stood by"),
        Err(failure) => panic!("the beat failed: {failure:?}"),
    }
}

/// Returns what the engine did in the one organisation that had a portion of the beat that answered `beaten`.
pub(crate) fn worked(beaten: Result<Beat, Failure>) -> Worked {
    let [(_, did)] = <[_; 1]>::try_from(each(beaten)).unwrap();
    did.unwrap()
}

/// Returns why a card was not advanced, `failure`, kept as failing since the tests' first instant, as the stand-in keeps it where a test scripts nothing else.
pub(crate) fn not_advanced(failure: Failure) -> NotAdvanced {
    NotAdvanced {
        failure,
        kept: Ok(Failing::Since(at(0))),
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

/// The number past which the links' ids are numbered, so that a link's id never meets a card's.
const LINKS: u128 = 0xa_0000;

/// Returns the link numbered `n`'s id, past [`LINKS`].
fn link(n: u32) -> LinkId {
    LinkId::numbered(LINKS + u128::from(n))
}

/// Returns the pull numbered `n` as found open.
pub(crate) fn open(n: u32) -> PullFound {
    found(n, PullState::Open)
}

/// Returns the card whose id is numbered `n`.
pub(crate) fn card(n: u32) -> CardId {
    CardId::numbered(n.into())
}
