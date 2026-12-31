// SPDX-License-Identifier: Apache-2.0
//! A stand-in for the loop's ticks, with the stop that comes once they run out; and when the loop begins its next beat between two ticks of the program's interval, on the runtime's paused clock: once work waits, at once after a full beat, and not before the tick for what a beat left as it was, or where the engine has no lease.

use std::future::{Future, poll_fn};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::Poll;
use std::time::Duration;

use firstorder_flow_processes::{Every, Ticks, run};
use flow_application::{
    ArrivalNumber, Dropped, Failed, Failing, Failure, Performed, RENEW_SECONDS, Rest, Taking,
};
use tokio::time::Instant;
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

/// Loops `engine` on the ticks that `serve` hands the loop, until it has begun `most` beats, and returns how many seconds after its start it had ended each. Each time that the loop wakes, and before it asks anything, `woken` is told how many seconds have gone.
async fn begun(engine: &StandIn, most: usize, woken: impl Fn(u64)) -> Vec<u64> {
    let start = Instant::now();
    let mut came = Vec::new();
    let stop = poll_fn(|_| {
        let gone = start.elapsed().as_secs();
        woken(gone);
        if came.len() < engine.beats() {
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

    let came = begun(&engine, 4, |gone| {
        engine.at(if gone == 3 { 3 } else { 0 });
    })
    .await;

    assert_eq!(came, [0, 3, 10, 20]);
    assert_eq!(asked(&engine), 4 + 3 + 6 + 9);
}

/// What a beat left as it was waits for the tick, a card whose lock is busy first of all, and fifty of them, which fill a beat: a beat before it would meet the same, and the loop would beat without rest. It holds back no other organisation's work, and what a beat put off is not left.
///
/// Scenario: engines each loop until they have begun three beats, and in each beat one thing is left in `acme`: a card that another unit holds; fifty cards, behind a busy head of the log; a card whose failure was not kept; the next arrival, for each reason not to take it but a lease that is another's; an effect that no try of was begun, since it is due again before ten seconds, one that met a busy head and one whose failure was not kept; the effects, which were not read; and the whole portion, which failed. In others, a card's failure is kept, an effect is due again in ten seconds, and `beta` has a card due beside the one that is held in `acme`.
///
/// Expected behavior:
/// - each engine that left something beats at 0, 10 and 20 seconds, and no sooner;
/// - each other beats at 0, 1 and 2 seconds, since its work, by the stand-in, never ends.
#[tokio::test(start_paused = true)]
async fn what_a_beat_left_as_it_was_waits_for_the_tick() {
    let first = ArrivalNumber::new(1).unwrap();
    let not_taken = [
        Ok(Taking::Unknown(first)),
        Ok(Taking::Newer(first)),
        Ok(Taking::PassedOver(card(1))),
        Ok(Taking::Overtaken),
        Err(BUSY),
    ];
    let not_taken = not_taken.map(|took| holding(0).arrived(&vec![took; 3], 0));
    let again = |seconds| Ok(Performed::Again { at: at(seconds) });
    let left = [
        holding(1).passing_over(card(1)),
        holding(50).failing_with(card(1), Failure::HeadBusy),
        holding(1).failing_at(card(1)).keeping(Err(BUSY)),
        owing(1, &again(9)),
        owing(1, &Err(Failure::HeadBusy)),
        owing(1, &Err(BUSY)).untried(Err(BUSY)),
        holding(0).failing_in(&[Some(Step::Owed); 3]),
        holding(0).shut_in(acme()),
    ];
    let two = [(acme(), 1), (organisation("beta"), 2)].map(|(of, n)| (of, vec![card(n)]));
    let goes_on = [
        holding(1).failing_at(card(1)),
        owing(1, &again(10)),
        StandIn::among(two).passing_over(card(1)),
    ];

    for engine in left.into_iter().chain(not_taken) {
        let came = begun(&engine, 3, |_| {}).await;
        assert_eq!(came, [0, 10, 20], "{:?}", engine.calls());
    }
    for engine in goes_on {
        let came = begun(&engine, 3, |_| {}).await;
        assert_eq!(came, [0, 1, 2], "{:?}", engine.calls());
    }
}

/// An engine that stands by asks nothing between its beats, and claims no lease before the tick; nor does one that found its lease another's, or whose beat failed.
///
/// Scenario: engines each loop until they have begun three beats, with card 1 due. One stands by in each; the holds of another fail, and of a third the read of which organisations have work; and others find their lease another's, as each takes an arrival, follows the log, advances the card or keeps its failure.
///
/// Expected behavior:
/// - each beats at 0, 10 and 20 seconds;
/// - the first two never ask which organisations have work, and each other asks three times, once in each beat.
#[tokio::test(start_paused = true)]
async fn an_engine_that_stands_by_asks_nothing_until_the_tick() {
    let superseded = Ok(Taking::Superseded);
    let engines = [
        (StandIn::new(&[None], &[card(1)], None), 0),
        (holding(1).failing_in(&[Some(Step::Hold); 3]), 0),
        (holding(1).failing_in(&[Some(Step::Working); 3]), 3),
        (holding(1).arrived(&vec![superseded; 3], 0), 3),
        (holding(1).superseded_in(acme()), 3),
        (holding(1).superseded_at(card(1)), 3),
        (
            holding(1)
                .failing_at(card(1))
                .keeping(Ok(Failing::Superseded)),
            3,
        ),
    ];

    for (engine, asks) in engines {
        let came = begun(&engine, 3, |_| {}).await;
        assert_eq!(came, [0, 10, 20], "{:?}", engine.calls());
        assert_eq!(asked(&engine), asks, "{:?}", engine.calls());
    }
}

/// A beat that was full, which took as many arrivals, cards or effects as one beat takes, in every organisation together, is followed at once by the next; one that took one fewer is not.
///
/// Scenario: engines each loop until they have begun two beats, the first of which takes 50 cards, of one organisation, of two and with one passed over among them; 10 effects; and 50 arrivals. Others each take one fewer. The work that is due never ends, by the stand-in.
///
/// Expected behavior:
/// - after a full beat, the second begins at once, at 0 seconds;
/// - after one that took one fewer, it begins a second later, once the loop asked.
#[tokio::test(start_paused = true)]
async fn a_full_beat_is_followed_at_once_by_the_next() {
    let two = |second: u32| {
        let of = [(acme(), 1..=25), (organisation("beta"), 26..=25 + second)];
        StandIn::among(of.map(|(of, cards)| (of, cards.map(card).collect())))
    };
    let settled = Ok(Performed::Settled);
    let arrivals = |most| holding(0).arrived(&vec![Ok(Taking::Dropped(Dropped::NoPull)); most], 0);
    let full = [
        holding(50),
        two(25),
        holding(50).passing_over(card(1)),
        owing(10, &settled),
        arrivals(50),
    ];
    let one_fewer = [holding(49), two(24), owing(9, &settled), arrivals(49)];

    for engine in full {
        let came = begun(&engine, 2, |_| {}).await;
        assert_eq!(came, [0, 0], "{:?}", engine.calls());
    }
    for engine in one_fewer {
        let came = begun(&engine, 2, |_| {}).await;
        assert_eq!(came, [0, 1], "{:?}", engine.calls());
    }
}
