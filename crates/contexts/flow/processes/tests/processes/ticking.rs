// SPDX-License-Identifier: Apache-2.0
//! A stand-in for the loop's ticks, with the stop that comes once they run out; and when the loop begins its next beat between two ticks of the program's interval, on the runtime's paused clock: once work waits, at once after a full beat, and not before the tick for an organisation in which a beat finished nothing, or where the engine has no lease.

use std::future::{Future, pending, poll_fn};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::Poll;
use std::time::Duration;

use firstorder_flow_processes::{Every, Ticks, Told, run};
use flow_application::{
    ArrivalNumber, Dropped, Engine, Failed, Failure, Lease, LeaseNumber, Performed, RENEW_SECONDS,
    Rest, Taking,
};
use tokio::time::{Instant, sleep};
use wire::Time;
use wire::access::OrganisationId;
use wire::board::CardId;

use crate::stand_in::{BUSY, Call, StandIn, Step, acme, at, card, lease, organisation};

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

/// An engine that answers as the stand-in that it holds does, but whose second asking which organisations have work never comes back: the first between two beats, or the second beat's own where its tick has come already.
pub(crate) struct Hanging(pub(crate) StandIn);

impl Engine for Hanging {
    type Within = <StandIn as Engine>::Within;

    async fn hold(&self, mine: Option<(LeaseNumber, u32)>) -> Result<Option<Lease>, Failure> {
        self.0.hold(mine).await
    }

    async fn renew(&self, lease: LeaseNumber, failed: u32) -> Result<Option<Lease>, Failure> {
        self.0.renew(lease, failed).await
    }

    async fn give_back(&self, lease: LeaseNumber) -> Result<(), Failure> {
        self.0.give_back(lease).await
    }

    async fn organisations_followed(&self) -> Result<Vec<OrganisationId>, Failure> {
        self.0.organisations_followed().await
    }

    async fn organisations_with_work(
        &self,
        rest: Option<Time>,
    ) -> Result<Vec<OrganisationId>, Failure> {
        let working = self.0.organisations_with_work(rest).await;
        if asked(&self.0) == 2 {
            pending::<()>().await;
        }
        working
    }

    async fn in_organisation(&self, of: &OrganisationId) -> Result<Self::Within, Failure> {
        self.0.in_organisation(of).await
    }
}

/// Loops `engine` on the ticks that `serve` hands the loop, until it has begun `most` beats, and returns how many seconds after its start it had ended each.
pub(crate) async fn begun(engine: &StandIn, most: usize) -> Vec<u64> {
    begun_by(engine, engine, most, |_| {}).await
}

/// Loops `engine`, whose calls `stand_in` keeps, as [`begun`] does. Each time that the loop wakes, and before it asks anything, `woken` is told how many seconds have gone.
async fn begun_by<E: Engine<Within: 'static>>(
    engine: &E,
    stand_in: &StandIn,
    most: usize,
    woken: impl Fn(u64),
) -> Vec<u64> {
    let start = Instant::now();
    let mut came = Vec::new();
    let stop = poll_fn(|_| {
        let gone = start.elapsed().as_secs();
        woken(gone);
        if came.len() < stand_in.beats() {
            came.push(gone);
        }
        if came.len() < most {
            Poll::Pending
        } else {
            Poll::Ready(())
        }
    });
    let mut ticks = Every::new(Duration::from_secs(RENEW_SECONDS.into()));
    run(engine, &mut ticks, stop, |_| {}).await;
    came
}

/// Loops `engine` on the ticks that `serve` hands the loop, by the runtime's paused clock, until it is stopped after `seconds`, and returns what the loop told.
pub(crate) async fn told_over(engine: &StandIn, seconds: u64) -> Vec<Told> {
    let mut ticks = Every::new(Duration::from_secs(RENEW_SECONDS.into()));
    let stop = sleep(Duration::from_secs(seconds));
    let mut told = Vec::new();
    run(engine, &mut ticks, stop, |said| told.push(said)).await;
    told
}

/// Returns how many times the loop asked `engine` which organisations have work, as a beat opened and between two.
fn asked(engine: &StandIn) -> usize {
    let calls = engine.calls().into_iter();
    calls.filter(|call| *call == Call::Working).count()
}

/// Returns an engine that holds lease 1, where `acme` alone has work, with the cards 1 to `due` due.
fn holding(due: u32) -> StandIn {
    let due: Vec<CardId> = (1..=due).map(card).collect();
    StandIn::new(&[Some(lease(1))], &due, None)
}

/// Returns an engine that holds lease 1, where `acme` owes the effects of the cards 1 to `most`, and performing each answers `answer`.
fn owing(most: u32, answer: &Result<Performed, Failure>) -> StandIn {
    (1..=most).fold(holding(0), |engine, n| {
        engine.owing(&acme(), n, answer.clone(), 0)
    })
}

/// Between two beats the loop asks once a second which organisations have work, and begins the next beat once one has; the ticks stay ten seconds apart whatever begins between them, and each begins a beat, so that the lease is held anew every ten seconds at least.
///
/// Scenario: an engine loops until it has begun four beats. `acme` has work at the start, none from then on, but at the third second alone: it owes an effect whose try begins a rest of the forge, which the store's time is past at that second only.
///
/// Expected behavior:
/// - the engine beats at 0, 3, 10 and 20 seconds, and holds its lease in each;
/// - it asks 22 times: once in each beat, and once at each second between, 3 before the second beat, that which finds the work among them, 6 before the third and 9 before the fourth.
#[tokio::test(start_paused = true)]
async fn between_two_beats_the_loop_asks_once_a_second_and_beats_once_work_waits() {
    let rest = Rest {
        failed: Failed::Unreachable,
        until: at(3),
    };
    let engine = owing(1, &Ok(Performed::Settled)).resting(1, rest);

    let came = begun_by(&engine, &engine, 4, |gone| {
        engine.at(if gone == 3 { 3 } else { 0 });
    })
    .await;

    assert_eq!(came, [0, 3, 10, 20]);
    assert_eq!(asked(&engine), 4 + 3 + 6 + 9);
}

/// An asking that never comes back is cut by the tick, whose beat holds the lease as any does, and the loop asks on after it.
///
/// Scenario: an engine loops until it has begun three beats, with card 1 due; its first asking between two beats never comes back.
///
/// Expected behavior:
/// - the engine beats at 0 and 10 seconds, and then at 11, once it asked again.
#[tokio::test(start_paused = true)]
async fn an_asking_that_never_comes_back_is_cut_by_the_tick() {
    let engine = Hanging(holding(1));

    let came = begun_by(&engine, &engine.0, 3, |_| {}).await;

    assert_eq!(came, [0, 10, 11]);
}

/// An organisation in which a beat finished nothing begins no other beat before the tick: a beat would only meet the same again, and the loop would beat without rest. It holds back no other organisation, and what a beat put off is finished.
///
/// Scenario: engines each loop until they have begun three beats, each of which finishes nothing in `acme`: it finds nothing there, or nothing beside a look that fails; it fails there; it leaves a card that another unit holds, fifty behind a busy head of the log, or one whose failure is not kept; an arrival of an unknown kind; an effect whose call comes back with that it is due again before ten seconds, that it met a busy head, or that its failure is not kept; or two such effects. In others, a card's failure is kept, an effect is due again in ten seconds, of two effects one is settled and one is due again before that, whichever comes back first, a card is advanced after a look that fails, and `beta` has a card due beside the one that is held in `acme`.
///
/// Expected behavior:
/// - each engine that finished nothing beats at 0, 10 and 20 seconds, and no sooner;
/// - each other beats at 0, 1 and 2 seconds, since its work, by the stand-in, never ends.
#[tokio::test(start_paused = true)]
async fn an_organisation_in_which_a_beat_finished_nothing_waits_for_the_tick() {
    let unknown = Ok(Taking::Unknown(ArrivalNumber::new(1).unwrap()));
    let again = |seconds| Ok(Performed::Again { at: at(seconds) });
    let unlooked =
        |engine: StandIn| engine.placed(&[acme()], &[Err(BUSY), Err(BUSY), Err(BUSY)], 0);
    let nothing = [
        holding(0),
        unlooked(holding(0)),
        holding(0).shut_in(acme()),
        holding(1).passing_over(card(1)),
        holding(50).failing_with(card(1), Failure::HeadBusy),
        holding(1).failing_at(card(1)).keeping(Err(BUSY)),
        holding(0).arrived(&vec![unknown; 3], 0),
        owing(1, &again(9)),
        owing(1, &Err(Failure::HeadBusy)),
        owing(1, &Err(BUSY)).untried(Err(BUSY)),
        owing(2, &again(9)),
    ];
    let settled = Ok(Performed::Settled);
    let two = [(acme(), 1), (organisation("beta"), 2)].map(|(of, n)| (of, vec![card(n)]));
    let something = [
        holding(1).failing_at(card(1)),
        owing(1, &again(10)),
        owing(1, &again(9)).owing(&acme(), 2, settled.clone(), 0),
        owing(1, &settled).owing(&acme(), 2, again(9), 0),
        unlooked(holding(1)),
        StandIn::among(two).passing_over(card(1)),
    ];

    for engine in nothing {
        let came = begun(&engine, 3).await;
        assert_eq!(came, [0, 10, 20], "{:?}", engine.calls());
    }
    for engine in something {
        let came = begun(&engine, 3).await;
        assert_eq!(came, [0, 1, 2], "{:?}", engine.calls());
    }
}

/// The organisations in which a beat finished nothing are kept until the tick, whichever beat it was, and are forgotten there: so where more have such work than one beat works in, the loop does not go round them.
///
/// Scenario: an engine loops until it has begun four beats, and each of 51 organisations, one more than a beat works in, has a card due, which another unit holds.
///
/// Expected behavior:
/// - the second beat begins a second after the first, for the one organisation in which that did not work, and none begins after it before the tick, at 10 seconds;
/// - from the tick on it is as from the start: the fourth beat begins at 11 seconds.
#[tokio::test(start_paused = true)]
async fn what_waits_for_the_tick_is_kept_from_one_beat_to_the_next_until_it_comes() {
    let of = (0..51).map(|n| (organisation(&format!("org-{n:02}")), vec![card(1)]));
    let engine = StandIn::among(of).passing_over(card(1));

    let came = begun(&engine, 4).await;

    assert_eq!(came, [0, 1, 10, 11]);
}

/// An engine that stands by asks nothing between its beats, and claims no lease before the tick; nor does one that found its lease another's, or whose beat failed.
///
/// Scenario: engines each loop until they have begun three beats, with card 1 due. One stands by in each; the holds of another fail, and of a third the read of which organisations have work; and a fourth finds its lease another's as it advances the card.
///
/// Expected behavior:
/// - each beats at 0, 10 and 20 seconds;
/// - the first two never ask which organisations have work, and the others ask three times, once in each beat.
#[tokio::test(start_paused = true)]
async fn an_engine_that_stands_by_asks_nothing_until_the_tick() {
    let engines = [
        (StandIn::new(&[None], &[card(1)], None), 0),
        (holding(1).failing_in(&[Some(Step::Hold); 3]), 0),
        (holding(1).failing_in(&[Some(Step::Working); 3]), 3),
        (holding(1).superseded_at(card(1)), 3),
    ];

    for (engine, asks) in engines {
        let came = begun(&engine, 3).await;
        assert_eq!(came, [0, 10, 20], "{:?}", engine.calls());
        assert_eq!(asked(&engine), asks, "{:?}", engine.calls());
    }
}

/// A beat that was full, which took as many arrivals or cards as one beat takes, in every organisation together, is followed at once by the next; one that took one fewer is not, and nor is one that handed out as many effects as there is room for, which leaves the next room for none.
///
/// Scenario: engines each loop until they have begun two beats, the first of which takes 50 cards, of two organisations, and of one with a card passed over among them; and 50 arrivals. Others each take one fewer, and one hands out 8 effects of nine. The work that is due never ends, by the stand-in.
///
/// Expected behavior:
/// - after a full beat, the second begins at once, at 0 seconds;
/// - after one that took one fewer, and after the one that handed out effects, it begins a second later, once the loop asked.
#[tokio::test(start_paused = true)]
async fn a_full_beat_is_followed_at_once_by_the_next() {
    let two = |second: u32| {
        let of = [(acme(), 1..=25), (organisation("beta"), 26..=25 + second)];
        StandIn::among(of.map(|(of, cards)| (of, cards.map(card).collect())))
    };
    let settled = Ok(Performed::Settled);
    let arrivals = |most| holding(0).arrived(&vec![Ok(Taking::Dropped(Dropped::NoPull)); most], 0);
    let held = holding(50).passing_over(card(1));
    let full = [two(25), held, arrivals(50)];
    let not_full = [two(24), holding(49), owing(9, &settled), arrivals(49)];

    for engine in full {
        let came = begun(&engine, 2).await;
        assert_eq!(came, [0, 0], "{:?}", engine.calls());
    }
    for engine in not_full {
        let came = begun(&engine, 2).await;
        assert_eq!(came, [0, 1], "{:?}", engine.calls());
    }
}
