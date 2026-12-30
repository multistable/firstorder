// SPDX-License-Identifier: Apache-2.0
//! One beat of the engine's loop: hold the lease, read which organisations have work, and in each of them in turn, within its portion of the beat, take what arrived, follow the log and advance each card that is due, read first where its pulls are due a read and the forge is not resting; a beat that runs long renews its lease on the way.

use std::future::poll_fn;
use std::num::NonZeroU16;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::pin::pin;
use std::task::Poll;

use flow_application::{
    Advanced, ArrivalNumber, Engine, Failed, Failing, Failure, Following, InOrganisation, Lease,
    LeaseNumber, Look, Reading, Taking,
};
use wire::Time;
use wire::access::OrganisationId;
use wire::board::{CardId, Seq};

use crate::holding::{Holding, Unrenewed};
use crate::portion::{Portion, Rotation};

/// The most lines (of the log) that a beat follows, in every organisation together. The rest wait for the next beat, as the follow says that it left more.
pub const LINES_A_BEAT: NonZeroU16 = NonZeroU16::new(500).unwrap();

/// The most cards that a beat advances, in every organisation together, one step each, the earliest due first in each organisation, and the most arrivals that it takes, in every organisation together, which bounds the work of one beat; the rest wait for the next beat. A beat that runs late keeps nothing once its lease is another's, but the platform's actor of an organisation where access kept none, which is then the same for every engine: each other unit in which it writes for an organisation is fenced for the lease.
pub const CARDS_A_BEAT: NonZeroU16 = NonZeroU16::new(50).unwrap();

/// The most cards whose pulls a beat reads, in every organisation together, each in one asking of the forge, which bounds how long the forge holds up one beat; a card due a read past its organisation's portion of them is advanced as it stands, and is due again at once, for the next beat. A beat of slow readings may outlast the lease that it began with, since each asking waits for the forge up to its own bound, and so renews it between two cards; once the lease is another's, it keeps no more than [`CARDS_A_BEAT`] says of a beat that runs late.
pub const READS_A_BEAT: NonZeroU16 = NonZeroU16::new(10).unwrap();

/// How long, in seconds, the engine asks the forge nothing after an asking that the forge itself failed, where the forge named no time when it takes questions again: the rest, which bounds how often a forge that is away is asked, once a minute at most.
pub const REST_SECONDS: u32 = 60;

/// Returns when the forge's rest ends, after an asking at `at` that it failed, `failed`: at the time that the forge named, where it named one after `at`, and else [`REST_SECONDS`] after `at`, so that a limit whose named time has already passed rests the forge as one that named none.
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

/// What one beat did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Beat {
    /// Another engine's lease stands: this engine stands by, and did nothing more.
    StandsBy,
    /// The engine held `lease`, and worked in each organisation that had a portion of the beat, in turn, as `worked` says.
    Held {
        /// The lease that the beat held, renewed or claimed by it, as its last renewal left it: the engine's still, but where `unrenewed` says that it is gone, or the last of `worked` that it is another's.
        lease: Lease,
        /// Each organisation whose portion began, in order, with what the engine did there, or the failure that ended its portion: the engine's parts there were not given, or the follow or the read of its cards due failed. A taking, a follow, an advance or the keeping of a failure that finds the lease superseded ends the beat, so that no organisation follows it.
        worked: Vec<(OrganisationId, Result<Worked, NotWorked>)>,
        /// Why the engine could not renew its lease in the beat, where it could not, which ended the beat: no card and no organisation was taken up after it.
        unrenewed: Option<Unrenewed>,
    },
}

/// What the engine did in one organisation within its portion of a beat: it took what arrived, as `taken` says, followed the log, as `followed` says, and advanced each card that was due, in order, as `advanced` says. A taking or a follow that found the lease superseded advances nothing, and a beat that could not renew its lease advances none of the cards that it had not come to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Worked {
    /// Each arrival that the engine took, in order, or why it did not take the next, which is then the last.
    pub taken: Vec<Result<Taking, FailedTaking>>,
    /// The arrival that the engine set aside, since it failed to take it once too often: at most one, the one that it failed to take last.
    pub set_aside: Option<ArrivalNumber>,
    /// What the follow did: superseded too where a taking was, and no line followed where the beat could not renew its lease as it took the arrivals.
    pub followed: Following,
    /// Each card that the engine advanced, with what its advance answered, or its look where that failed; and each that it passed over with no look and no advance, since an advance before it found the head of the organisation's log busy.
    pub advanced: Vec<(CardId, Result<Advanced, NotAdvanced>)>,
    /// The card whose reading the forge itself failed, and why, which began the forge's rest: at most one a beat, whatever its organisation, since the beat asks nothing more until the rest ends.
    pub rested: Option<(CardId, Failed)>,
}

/// The failure that ended an organisation's portion of a beat before any card of it was advanced, and what the engine had taken and followed there before it: what it took is kept, and what it did not take is told all the same, but where a policy was kept meanwhile, which nobody is told; and so is each unread line that it went past.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotWorked {
    /// What each taking answered, as [`Worked::taken`] says: none where the engine's parts in the organisation were not given.
    pub taken: Vec<Result<Taking, FailedTaking>>,
    /// The arrival that the engine set aside, as [`Worked::set_aside`] says, which is told all the same.
    pub set_aside: Option<ArrivalNumber>,
    /// The unread lines that the follow went past, as [`Following::Followed`] holds them: none where the follow itself failed, or was not come to.
    pub unread: Vec<(Seq, Option<CardId>)>,
    /// The failure to give the engine's parts in the organisation, to follow its log or to read its cards due.
    pub failure: Failure,
}

/// Why the taking of an organisation's next arrival failed, and why that was not kept, where it was to be: a unit of its own keeps each failure that no later try mends by itself, so that an arrival which keeps failing is set aside.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailedTaking {
    /// The failure of the taking, or that it panicked.
    pub failure: Failure,
    /// The failure of the unit that was to keep it: the taking's failure is then not counted, but where the connection was lost while that unit finished, which leaves it unknown whether the unit was kept. None where the unit did not fail, and where there was none, as where the taking's failure may pass by itself, or the policy in force does not read.
    pub unkept: Option<Failure>,
}

/// Why a card was not advanced, and what the engine kept of it: its look or its advance failed, or its step panicked, which keeps nothing itself, but that a connection lost, or a panic, while the advance's unit finishes leaves it unknown whether that unit was kept; and a unit of its own then kept the failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotAdvanced {
    /// The failure of the look or of the advance, or that the card's step panicked.
    pub failure: Failure,
    /// What keeping it answered: since when the card has failed, and the card is tried again after as long; or that the lease is another's, which ends the beat; or the failure of the unit that was to keep it, and the card stays due, and failing since, as it was, but where the connection was lost while that unit finished, which leaves it unknown whether the unit was kept.
    pub kept: Result<Failing, Failure>,
}

/// Beats once for the engine whose lease is numbered `mine`, or that has none, with the forge resting until `rest`, where it rests, and the organisations taking their portions in the order of `rotation`: holds the lease, and keeps in `mine` the lease that the hold answers, or none, however the beat ends, and what `mine` held where the hold itself fails; where it holds one, reads which organisations have work, and divides the beat among them. In each in turn, within its portion, it takes the arrivals in their order, before any card's step, then follows the log, then advances each card due, one step each. An arrival that is not taken, whatever the reason, a panic of its taking among them, holds back the later ones of its organisation until the next beat, and nothing else; where its taking failed for what no later try mends by itself, that is kept in a unit of its own, which sets aside one that keeps failing. Before each advance it looks at the card, and reads the pulls that are due a read, unless the forge rests by the look's time; a reading that the forge itself failed keeps in `rest` when the rest ends, as [`rest_until`] says, for every organisation, since they share one forge. A failed look or advance, or a step that panics, does not stop the others: it is kept in a unit of its own, so that the card is tried again later the longer it has failed, and never holds the others back for good. An advance that finds the head of the organisation's log busy is such a failure, and the rest of that organisation's cards are passed over in the beat, since each would wait for the same head in turn. A failure that ends one organisation's portion does not stop the other organisations'. Before each portion, each arrival and each card, the beat renews its lease where [`RENEW_SECONDS`](flow_application::RENEW_SECONDS) have gone since it last asked for it, by the runtime's clock; where it cannot, it ends there, answers why, and takes up nothing more, and `mine` keeps the lease where the renewal failed, and none where the lease no longer stood. All the portions together hold at most [`LINES_A_BEAT`] lines, [`CARDS_A_BEAT`] cards and [`READS_A_BEAT`] cards' readings.
///
/// # Errors
///
/// The failure of the hold, or of the read of which organisations have work, as it is: the beat ends there, and the next beat tries again, for the lease that `mine` keeps.
pub async fn beat<E: Engine>(
    engine: &E,
    mine: &mut Option<LeaseNumber>,
    rest: &mut Option<Time>,
    rotation: &mut Rotation,
) -> Result<Beat, Failure> {
    let held = Holding::of(engine, *mine).await?;
    *mine = held.as_ref().map(|holding| holding.lease.number);
    let Some(mut holding) = held else {
        return Ok(Beat::StandsBy);
    };
    let working = engine.organisations_with_work().await?;
    let mut worked = Vec::new();
    for (organisation, portion) in rotation.divide(&working) {
        if !holding.stands(engine).await {
            break;
        }
        rotation.takes(&organisation, portion);
        let did = work(engine, &organisation, &mut holding, portion, rest).await;
        let superseded = did.as_ref().is_ok_and(Worked::superseded);
        worked.push((organisation, did));
        if superseded {
            break;
        }
    }
    if holding.unrenewed == Some(Unrenewed::Gone) {
        *mine = None;
    }
    Ok(Beat::Held {
        lease: holding.lease,
        worked,
        unrenewed: holding.unrenewed,
    })
}

impl Worked {
    /// Returns the portion that `failure` ended after the engine did this, before it advanced any card.
    fn ended(self, failure: Failure) -> NotWorked {
        NotWorked {
            taken: self.taken,
            set_aside: self.set_aside,
            unread: self.followed.unread(),
            failure,
        }
    }

    /// Returns whether the engine found its lease another's: at a taking or the follow, at the last advance, or as it kept the last failure.
    fn superseded(&self) -> bool {
        let last = self.advanced.last();
        self.followed == Following::Superseded
            || last.is_some_and(|(_, answer)| match answer {
                Ok(advanced) => *advanced == Advanced::Superseded,
                Err(why) => why.kept == Ok(Failing::Superseded),
            })
    }
}

/// Works in `organisation` for the lease that `holding` holds, within `portion`: takes what arrived, follows its log, then looks at each of its cards due, reads its pulls where they are due a read and the forge does not rest until `rest`, and advances it; a look or an advance that fails, or a step that panics, is kept before the next card is looked at. After an advance that found the head of the organisation's log busy, the cards left are passed over, none looked at. A lease that `holding` could not renew leaves the cards that were not come to.
///
/// # Errors
///
/// The failure to give the engine's parts in the organisation, to follow or to read the cards due, as it is, with what was taken, and which unread lines were followed, before it.
async fn work<E: Engine>(
    engine: &E,
    organisation: &OrganisationId,
    holding: &mut Holding,
    portion: Portion,
    rest: &mut Option<Time>,
) -> Result<Worked, NotWorked> {
    // A renewal keeps the lease's number.
    let lease = holding.lease.number;
    let within = engine.in_organisation(organisation).await;
    let within = within.map_err(|failure| NotWorked {
        taken: Vec::new(),
        set_aside: None,
        unread: Vec::new(),
        failure,
    })?;
    let (taken, set_aside) = take(engine, &within, holding, portion.cards).await;
    let followed = if taken.last() == Some(&Ok(Taking::Superseded)) {
        Following::Superseded
    } else if holding.unrenewed.is_some() {
        Following::Followed {
            lines: 0,
            more: false,
            unread: Vec::new(),
        }
    } else {
        match within.follow(lease, portion.lines).await {
            Ok(followed) => followed,
            Err(failure) => {
                return Err(NotWorked {
                    taken,
                    set_aside,
                    unread: Vec::new(),
                    failure,
                });
            }
        }
    };
    let mut worked = Worked {
        taken,
        set_aside,
        followed,
        advanced: Vec::new(),
        rested: None,
    };
    if worked.followed == Following::Superseded || holding.unrenewed.is_some() {
        return Ok(worked);
    }
    let due = match within.due(portion.cards).await {
        Ok(due) => due,
        Err(failure) => return Err(worked.ended(failure)),
    };
    let mut reads = portion.reads;
    let mut due = due.into_iter();
    while let Some(card) = due.next() {
        if !holding.stands(engine).await {
            break;
        }
        let step = step(&within, lease, card, rest, &mut reads, &mut worked.rested);
        let answer = match caught(step).await {
            Ok(advanced) => Ok(advanced),
            Err(failure) => Err(NotAdvanced {
                failure,
                kept: within.keep_failure(lease, card).await,
            }),
        };
        let failed = answer.as_ref().err().map(|why| &why.failure);
        let head_busy = failed == Some(&Failure::HeadBusy);
        worked.advanced.push((card, answer));
        if worked.superseded() {
            break;
        }
        if head_busy {
            // Each would wait for the same head, for as long, and hold up the organisations after this one.
            let left = due.by_ref().map(|card| (card, Ok(Advanced::PassedOver)));
            worked.advanced.extend(left);
        }
    }
    Ok(worked)
}

/// Takes the organisation's arrivals in their order for the lease that `holding` holds, by `within`, at most `most` of them, and stops at the first that is not taken; returns what each taking answered, but that nothing was left, with the arrival that was set aside, where one was. A taking that failed is kept, unless its failure may pass by itself, as a busy store's, and is answered with why it was not kept, where that failed. A lease that `holding` could not renew takes no more.
async fn take<E: Engine>(
    engine: &E,
    within: &E::Within,
    holding: &mut Holding,
    most: NonZeroU16,
) -> (Vec<Result<Taking, FailedTaking>>, Option<ArrivalNumber>) {
    let (mut taken, mut set_aside) = (Vec::new(), None);
    for _ in 0..most.get() {
        if !holding.stands(engine).await {
            break;
        }
        let took = match caught(within.take(holding.lease.number)).await {
            Ok(taking) => Ok(taking),
            Err(failure) => {
                let unkept = if failure.may_pass() {
                    None
                } else {
                    match within.keep_untaken(holding.lease.number).await {
                        Ok(aside) => {
                            set_aside = aside;
                            None
                        }
                        Err(unkept) => Some(unkept),
                    }
                };
                Err(FailedTaking { failure, unkept })
            }
        };
        let last = match &took {
            Ok(Taking::Nothing) => break,
            Ok(Taking::Taken(_)) => false,
            Ok(
                Taking::Unknown(_)
                | Taking::PassedOver(_)
                | Taking::Newer(_)
                | Taking::Superseded
                | Taking::Overtaken,
            )
            | Err(_) => true,
        };
        taken.push(took);
        if last {
            break;
        }
    }
    (taken, set_aside)
}

/// Returns what `step`, a card's step or a taking, answers, polled in place, with no task of its own.
///
/// # Errors
///
/// The failure of the step, as it is, or [`Failure::Panicked`] where the step panicked.
async fn caught<T>(step: impl Future<Output = Result<T, Failure>>) -> Result<T, Failure> {
    let mut step = pin!(step);
    poll_fn(|context| {
        // A step that panicked is never polled again, and is dropped before the loop goes on, so that its unit keeps nothing where the database was not yet asked to keep it; where it was, it is unknown whether the unit was kept. It borrowed plain values of the loop, each whole at every moment, and the engine's use cases in the organisation, through which it reaches the stores and the forge: they are lent to be read alone, and what a unit held goes with the unit.
        let polled = catch_unwind(AssertUnwindSafe(|| step.as_mut().poll(context)));
        polled.unwrap_or(Poll::Ready(Err(Failure::Panicked)))
    })
    .await
}

/// Takes the step of `card` for the lease numbered `lease`: looks at it, reads its pulls where they are due a read, the forge does not rest until `rest` and `reads`, what is left of its organisation's readings, are not spent, and advances it. A reading spends one of `reads`; one that the forge itself failed is kept in `rested`, and its rest's end in `rest`.
///
/// # Errors
///
/// The failure of the look or of the advance, as it is.
async fn step<W: InOrganisation>(
    within: &W,
    lease: LeaseNumber,
    card: CardId,
    rest: &mut Option<Time>,
    reads: &mut u16,
    rested: &mut Option<(CardId, Failed)>,
) -> Result<Advanced, Failure> {
    let look = within.look(card).await?;
    let reading = if let Some(unread) = unread(&look, *rest, *reads) {
        unread
    } else {
        *reads -= 1;
        let read = within.read(&look.links).await;
        if let Some(failed) = read.failed() {
            *rest = Some(rest_until(failed, look.at));
            *rested = Some((card, failed));
        }
        Reading::Read(read)
    };
    within.advance(lease, card, &reading).await
}

/// Returns the reading of a card that `look` found, where this beat does not read it: unread, to be read at once, where the look found no link of it due a read, or `reads`, what is left of its organisation's readings, are spent; unread until the end of the forge's rest, `rest`, where that is after the look's time. None where the beat reads it now.
fn unread(look: &Look, rest: Option<Time>, reads: u16) -> Option<Reading> {
    if look.links.is_empty() {
        return Some(Reading::Unread { until: None });
    }
    if let Some(end) = rest.filter(|end| look.at < *end) {
        return Some(Reading::Unread { until: Some(end) });
    }
    (reads == 0).then_some(Reading::Unread { until: None })
}
