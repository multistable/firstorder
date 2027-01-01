// SPDX-License-Identifier: Apache-2.0
//! One beat of the engine's loop: hold the lease, look for the offers (of an attempt) that no engine signed where the lease was claimed since the last look, read which organisations have work, and in each of them in turn, within its portion of the beat, take what arrived, follow the log, advance each card that is due and perform each effect that is due, but for those that wait while the forge rests; a beat that runs long renews its lease on the way.

use std::future::poll_fn;
use std::num::NonZeroU16;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::pin::pin;
use std::task::Poll;
use std::time::Duration;

use flow_application::{
    Advanced, ArrivalNumber, EffectKey, Engine, Failing, Failure, Following, InOrganisation,
    KeptEffect, Lease, LeaseNumber, Performed, Rest, TRY_SECONDS, Taking,
};
use tokio::time;
use wire::Time;
use wire::access::OrganisationId;
use wire::board::{CardId, Seq};

use crate::holding::{Holding, Unrenewed};
use crate::looks::Looks;
use crate::portion::{Portion, Rotation};

/// The most lines (of the log) that a beat follows, in every organisation together. The rest wait for the next beat, as the follow says that it left more.
pub const LINES_A_BEAT: NonZeroU16 = NonZeroU16::new(500).unwrap();

/// The most cards that a beat advances, in every organisation together, one step each, the earliest due first in each organisation, and the most arrivals that it takes, in every organisation together, which bounds the work of one beat; the rest wait for the next beat. A beat that runs late keeps nothing once its lease is another's, but the platform's actor of an organisation where access kept none, which is then the same for every engine: each other unit in which it writes for an organisation is fenced for the lease, or begins or settles a try of an effect, or keeps that none could begin, which the effect's row holds and the lease does not.
pub const CARDS_A_BEAT: NonZeroU16 = NonZeroU16::new(50).unwrap();

/// The most effects that a beat performs, in every organisation together and of every kind, which bounds how long the outside holds up one beat; one past its organisation's portion of them stays due, for the next beat. Each is one call of the outside at the most, as the reading of a card's pulls is one asking of the forge. A beat of slow calls may outlast the lease that it began with, since each waits for the outside up to its own bound, and so renews it between two of them; once the lease is another's, it takes up none.
pub const EFFECTS_A_BEAT: NonZeroU16 = NonZeroU16::new(10).unwrap();

/// What one beat did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Beat {
    /// Another engine's lease stands: this engine stands by, and did nothing more.
    StandsBy,
    /// The engine held `lease`, and worked in each organisation that had a portion of the beat, in turn, as `worked` says.
    Held {
        /// The lease that the beat held, renewed or claimed by it, as its last renewal left it: the engine's still, but where `unrenewed` says that it is gone, or the last of `worked` that it is another's.
        lease: Lease,
        /// First each organisation in which the engine failed to look for the offers (of an attempt) that no engine signed, in order, with that failure alone; then each organisation whose portion began, in order, one of those before among them, with what the engine did there, or the failure that ended its portion: the engine's parts there were not given, or the follow or the read of its cards due failed. A taking, a follow, an advance or the keeping of a failure that finds the lease superseded ends the beat, so that no organisation follows it.
        worked: Vec<(OrganisationId, Result<Worked, NotWorked>)>,
        /// Why the engine could not renew its lease in the beat, where it could not, which ended the beat: no card and no organisation was taken up after it.
        unrenewed: Option<Unrenewed>,
    },
}

/// An effect that the engine performed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tried {
    /// The effect, by its key, which names the card that owes it.
    pub effect: EffectKey,
    /// What became of it, or why performing it failed, which keeps nothing of the card.
    pub became: Result<Performed, FailedTry>,
    /// The forge's rest that its try began, whatever became of the try after that.
    pub rest: Option<Rest>,
}

/// Why performing an effect failed, and why that was not kept, where it was to be: a unit of its own keeps a failure that came before a try began, so that an effect which keeps failing holds back no other; one that came after is its try's, whose row says when the effect is due again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailedTry {
    /// The failure, or that performing the effect panicked.
    pub failure: Failure,
    /// The failure of the unit that was to keep it: the effect then stays due as it was, but where the connection was lost while that unit finished, which leaves it unknown whether the unit was kept. None where the unit did not fail, whether or not it had something to keep.
    pub unkept: Option<Failure>,
}

/// What the engine did in one organisation within its portion of a beat: it took what arrived, as `taken` says, followed the log, as `followed` says, advanced each card that was due, in order, as `advanced` says, and performed each effect that was due then, in order, as `performed` says. A taking or a follow that found the lease superseded advances nothing, and a beat that could not renew its lease takes up none of the cards and of the effects that it had not come to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Worked {
    /// Each arrival that the engine took, in order, a delivery that brought nothing forward among them, or why it did not take the next, which is then the last.
    pub taken: Vec<Result<Taking, FailedTaking>>,
    /// The arrival that the engine set aside, since it failed to take it once too often: at most one, the one that it failed to take last.
    pub set_aside: Option<ArrivalNumber>,
    /// What the follow did: superseded too where a taking was, and no line followed where the beat could not renew its lease as it took the arrivals.
    pub followed: Following,
    /// Each card that the engine advanced, with what its advance answered; and each that it passed over with no advance, since an advance before it found the head of the organisation's log busy.
    pub advanced: Vec<(CardId, Result<Advanced, NotAdvanced>)>,
    /// Each effect that the engine performed, in order: the last is the one whose try began the forge's rest, where one did, at most one in an organisation's portion, which ends its effects there, and one a beat, since those that ask so wait until the rest ends. Or why the effects due were not read.
    pub performed: Result<Vec<Tried>, Failure>,
}

/// The failure that ended an organisation's portion of a beat before any card of it was advanced, or of the look there for the offers (of an attempt) that no engine signed, and what the engine had taken and followed there before it: what it took is kept, and what it did not take is told all the same, but where a policy was kept meanwhile, which nobody is told; and so is each unread line that it went past.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotWorked {
    /// What each taking answered, as [`Worked::taken`] says: none where the engine's parts in the organisation were not given.
    pub taken: Vec<Result<Taking, FailedTaking>>,
    /// The arrival that the engine set aside, as [`Worked::set_aside`] says, which is told all the same.
    pub set_aside: Option<ArrivalNumber>,
    /// The unread lines that the follow went past, as [`Following::Followed`] holds them: none where the follow itself failed, or was not come to.
    pub unread: Vec<(Seq, Option<CardId>)>,
    /// The failure to give the engine's parts in the organisation, to look there, to follow its log or to read its cards due.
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

/// Why a card was not advanced, and what the engine kept of it: its advance failed, or panicked, which keeps nothing itself, but that a connection lost, or a panic, while the advance's unit finishes leaves it unknown whether that unit was kept; and a unit of its own then kept the failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotAdvanced {
    /// The failure of the advance, or that it panicked.
    pub failure: Failure,
    /// What keeping it answered: since when the card has failed, and the card is tried again after as long; or that the lease is another's, which ends the beat; or the failure of the unit that was to keep it, and the card stays due, and failing since, as it was, but where the connection was lost while that unit finished, which leaves it unknown whether the unit was kept.
    pub kept: Result<Failing, Failure>,
}

/// Beats once for the engine whose lease is numbered `mine`, or that has none, none of whose beats before it failed, and that has looked in no organisation under that lease, with the forge resting until `rest`, where it rests, and the organisations taking their portions in the order of `rotation`: holds the lease, and keeps in `mine` the lease that the hold answers, or none, however the beat ends, and what `mine` held where the hold itself fails; where it holds one, looks in each organisation where an engine has a place for the offers (of an attempt) that no engine signed, at most [`LOOKS_A_BEAT`](crate::LOOKS_A_BEAT) of them, and makes their cards due, then reads which organisations have work, and divides the beat among them. In each in turn, within its portion, it takes the arrivals in their order, before any card's step, then follows the log, then advances each card due, one step each, and then performs each effect due. An arrival that is not taken, whatever the reason, a panic of its taking among them, holds back the later ones of its organisation until the next beat, and nothing else; where its taking failed for what no later try mends by itself, that is kept in a unit of its own, which sets aside one that keeps failing. An effect is performed for no lease, in no longer than a try of it may take, [`TRY_SECONDS`]: what it brings back later is kept nowhere. None that waits for the forge's rest is while the forge rests by the store's time, in which an organisation that owes such effects alone has no work either; one whose try the forge itself failed keeps in `rest` when the rest ends, whatever became of the try after that, for every organisation, since they share one forge. One that fails, or panics, is answered so, stops no other but where it found the head of the organisation's log busy, and says nothing of its card; where it did before a try began, that is kept in a unit of its own, so that the effect is tried again later the longer it has failed, and never holds the others back for good. A failed advance, or one that panics, does not stop the others: it is kept in a unit of its own, so that the card is tried again later the longer it has failed, and never holds the others back for good. An advance that finds the head of the organisation's log busy is such a failure, and the rest of that organisation's cards are passed over in the beat, and its effects left due, since each would wait for the same head in turn. A failure that ends one organisation's portion, or its look, does not stop the other organisations'. Before each look, each portion, each arrival, each card and each effect, the beat renews its lease where [`RENEW_SECONDS`](flow_application::RENEW_SECONDS) have gone since it last asked for it, by the runtime's clock; where it cannot, it ends there, answers why, and takes up nothing more, and `mine` keeps the lease where the renewal failed, and none where the lease no longer stood. All the portions together hold at most [`LINES_A_BEAT`] lines, [`CARDS_A_BEAT`] cards and [`EFFECTS_A_BEAT`] effects.
///
/// # Errors
///
/// The failure of the hold, or of the read of where an engine has a place or of which organisations have work, as it is: the beat ends there, and the next beat tries again, for the lease that `mine` keeps.
pub async fn beat<E: Engine>(
    engine: &E,
    mine: &mut Option<LeaseNumber>,
    rest: &mut Option<Time>,
    rotation: &mut Rotation,
) -> Result<Beat, Failure> {
    beat_after(engine, mine, &mut 0, &mut Looks::default(), rest, rotation).await
}

/// Beats once as [`beat`] does, after the beats before it, `failed_beats` of which failed, one after another, and which left `looks`. Each renewal of its lease writes that number as it stands before this beat, and where the beat claims a lease it is 0 from then on; whether this one failed is for the caller to count, once it has ended. The engine looks in those of the organisations in which it has yet to look under its lease, and in none where it has looked in each.
///
/// # Errors
///
/// As [`beat`] fails.
pub(crate) async fn beat_after<E: Engine>(
    engine: &E,
    mine: &mut Option<LeaseNumber>,
    failed_beats: &mut u32,
    looks: &mut Looks,
    rest: &mut Option<Time>,
    rotation: &mut Rotation,
) -> Result<Beat, Failure> {
    let held = Holding::of(engine, *mine, *failed_beats).await?;
    *mine = held.as_ref().map(|holding| holding.lease.number);
    let Some(mut holding) = held else {
        return Ok(Beat::StandsBy);
    };
    *failed_beats = holding.failed_beats;
    let unlooked = looks.look(engine, &mut holding).await?.into_iter();
    let working = engine.organisations_with_work(*rest).await?;
    let failed = |(organisation, failure)| (organisation, Err(NotWorked::at_first(failure)));
    let mut worked: Vec<_> = unlooked.map(failed).collect();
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

impl NotWorked {
    /// Returns `failure`, before which the engine took and followed nothing.
    const fn at_first(failure: Failure) -> Self {
        Self {
            taken: Vec::new(),
            set_aside: None,
            unread: Vec::new(),
            failure,
        }
    }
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
    pub(crate) fn superseded(&self) -> bool {
        let last = self.advanced.last();
        self.followed == Following::Superseded
            || last.is_some_and(|(_, answer)| match answer {
                Ok(advanced) => *advanced == Advanced::Superseded,
                Err(why) => why.kept == Ok(Failing::Superseded),
            })
    }
}

/// Works in `organisation` for the lease that `holding` holds, within `portion`: takes what arrived, follows its log, advances each of its cards due, and performs its effects due, but for those that wait while the forge rests until `rest`; an advance that fails, or panics, is kept before the next card is advanced. After an advance that found the head of the organisation's log busy, the cards left are passed over, and no effect is performed. A lease that `holding` could not renew leaves what was not come to.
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
    let within = within.map_err(NotWorked::at_first)?;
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
        performed: Ok(Vec::new()),
    };
    if worked.followed == Following::Superseded || holding.unrenewed.is_some() {
        return Ok(worked);
    }
    let due = match within.due(portion.cards).await {
        Ok(due) => due,
        Err(failure) => return Err(worked.ended(failure)),
    };
    let mut head_busy = false;
    let mut due = due.into_iter();
    while let Some(card) = due.next() {
        if !holding.stands(engine).await {
            break;
        }
        let answer = match caught(within.advance(lease, card)).await {
            Ok(advanced) => Ok(advanced),
            Err(failure) => Err(NotAdvanced {
                failure,
                kept: within.keep_failure(lease, card).await,
            }),
        };
        let failed = answer.as_ref().err().map(|why| &why.failure);
        head_busy = failed == Some(&Failure::HeadBusy);
        worked.advanced.push((card, answer));
        if worked.superseded() {
            return Ok(worked);
        }
        if head_busy {
            // Each would wait for the same head, for as long, and hold up the organisations after this one.
            let left = due.by_ref().map(|card| (card, Ok(Advanced::PassedOver)));
            worked.advanced.extend(left);
        }
    }
    if let Some(most) = NonZeroU16::new(portion.effects).filter(|_| !head_busy) {
        worked.performed = perform(engine, &within, holding, most, rest).await;
    }
    Ok(worked)
}

/// Performs the effects of an organisation that are due, by `within`, at most `most` of them, the earliest due first, and answers what became of each, by its key. It takes up none once `holding` holds no lease that it could renew, nor after one that began a rest of the forge, whose end it keeps in `rest`, or that found the head of the organisation's log busy, since the next would wait for the same.
///
/// # Errors
///
/// The failure to read the effects due, as it is.
async fn perform<E: Engine>(
    engine: &E,
    within: &E::Within,
    holding: &mut Holding,
    most: NonZeroU16,
    rest: &mut Option<Time>,
) -> Result<Vec<Tried>, Failure> {
    let mut performed = Vec::new();
    if !holding.stands(engine).await {
        return Ok(performed);
    }
    for effect in within.owed(most, *rest).await? {
        if !holding.stands(engine).await {
            break;
        }
        let tried = tried(within, &effect).await;
        if let Some(began) = tried.rest {
            *rest = Some(began.until);
        }
        let failed = tried.became.as_ref().err().map(|why| &why.failure);
        let stops = tried.rest.is_some() || failed == Some(&Failure::HeadBusy);
        performed.push(tried);
        if stops {
            break;
        }
    }
    Ok(performed)
}

/// Performs `effect`, by `within`, in no longer than a try of it may take, by the runtime's clock, and answers what became of it, with the forge's rest that its try began before it ended, failed, panicked or was cut. One that takes longer is cut there, and is answered as late, though the unit that settles its try may have been kept as it was cut: the row says which. A failure of it, a panic among them, is kept in a unit of its own where it came before a try began.
async fn tried<W: InOrganisation>(within: &W, effect: &KeptEffect) -> Tried {
    let most = Duration::from_secs(TRY_SECONDS.into());
    let mut rest = None;
    let trying = time::timeout(most, caught(within.perform(effect.id, &mut rest)));
    let became = match trying.await.unwrap_or(Ok(Performed::Late)) {
        Ok(performed) => Ok(performed),
        Err(failure) => Err(FailedTry {
            failure,
            unkept: within.keep_untried(effect.id).await.err(),
        }),
    };
    Tried {
        effect: effect.key,
        became,
        rest,
    }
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
            Ok(Taking::Taken(_) | Taking::Dropped(_)) => false,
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

/// Returns what `step`, a card's advance, a taking or an effect's try, answers, polled in place, with no task of its own.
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
