// SPDX-License-Identifier: Apache-2.0
//! The loop: one beat a tick, what it tells across beats, a failed beat and a step that panics among them, its stop, and the lease that it gives back as its last act.

use std::future::{poll_fn, ready};
use std::task::Poll;
use std::time::Duration;

use tokio::time::timeout;

use firstorder_flow_processes::{CARDS_A_BEAT, LINES_A_BEAT, Told, run};
use flow_application::Failure;

use crate::stand_in::{
    BUSY, Call, Part, StandIn, Step, acme, card, lease, not_advanced, organisation,
};
use crate::ticking::Ticking;

/// The loop tells once that it stands by, however many beats it stands by, and each failed advance each time; each beat holds the lease that the last one held.
///
/// Scenario: an engine loops on ticks that come at once; its holds answer none twice, then lease 2 ever after; card 1 is due, and its advance fails; the loop is stopped after its fourth beat.
///
/// Expected behavior:
/// - the loop tells that it stands by, once, then the failed advance of card 1 twice, once a beat that holds, and nothing more;
/// - its holds ask for no lease three times, then for lease 2.
#[tokio::test]
async fn the_loop_tells_once_that_it_stands_by_and_each_failed_advance_each_time() {
    let engine = StandIn::new(&[None, None, Some(lease(2))], &[card(1)], Some(card(1)));
    let stop = poll_fn(|_| {
        if engine.beats() >= 4 {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    });
    let mut told = Vec::new();

    run(&engine, &mut Ticking::always(), stop, |said| {
        told.push(said);
    })
    .await;

    let failed = Told::NotAdvanced {
        organisation: acme(),
        card: card(1),
        why: not_advanced(Failure::NoSuchCard(card(1))),
    };
    assert_eq!(told, [Told::StandsBy, failed.clone(), failed]);
    let holds: Vec<Call> = engine
        .calls()
        .into_iter()
        .filter(|call| call.is_hold())
        .collect();
    assert_eq!(
        holds,
        [
            Call::Hold(None),
            Call::Hold(None),
            Call::Hold(None),
            Call::Hold(Some(lease(2).number)),
        ]
    );
}

/// A failure to hold the lease, or to read which organisations have work, ends its beat and is told, each time; one to give the engine's parts in an organisation, to follow its log or to read its cards due ends that organisation's portion and is told with it, each time; the next beat tries again.
///
/// Scenario: an engine loops on ticks that come at once; its holds answer lease 1; card 1 is due; its first beat holds and advances, its second's hold fails, its third's read of which organisations have work, its fourth's giving of the engine's parts in the one that has, its fifth's follow, its sixth's read of the cards due; the loop is stopped after its seventh beat.
///
/// Expected behavior:
/// - the loop tells each of the five failures, the last three with their organisation, and nothing more;
/// - each failed beat ends at its failure, and the first and the seventh advance card 1; the loop's last call then gives lease 1 back.
#[tokio::test]
async fn a_failed_beat_ends_and_is_told_each_time() {
    let engine = StandIn::new(&[Some(lease(1))], &[card(1)], None).failing_in(&[
        None,
        Some(Step::Hold),
        Some(Step::Working),
        Some(Step::Within),
        Some(Step::Follow),
        Some(Step::Due),
    ]);
    let stop = poll_fn(|_| {
        if engine.beats() >= 7 {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    });
    let mut told = Vec::new();

    run(&engine, &mut Ticking::always(), stop, |said| {
        told.push(said);
    })
    .await;

    let not_worked = Told::NotWorked {
        organisation: acme(),
        failure: BUSY,
    };
    assert_eq!(
        told,
        [
            Told::Failed(BUSY),
            Told::Failed(BUSY),
            not_worked.clone(),
            not_worked.clone(),
            not_worked,
        ]
    );
    let number = lease(1).number;
    let (hold, follow, due) = (
        Call::Hold(Some(number)),
        Call::Follow(number, LINES_A_BEAT),
        Call::Due(CARDS_A_BEAT),
    );
    let (working, advance) = (Call::Working, Call::Advance(number, card(1)));
    assert_eq!(
        engine.calls(),
        [
            Call::Hold(None),
            working,
            follow,
            due,
            advance,
            hold,
            hold,
            working,
            hold,
            working,
            hold,
            working,
            follow,
            hold,
            working,
            follow,
            due,
            hold,
            working,
            follow,
            due,
            advance,
            Call::GiveBack(number),
        ]
    );
}

/// A step that panics ends neither its beat, for the organisations after its own, nor the loop: the next beat comes at the next tick, and works in every organisation again.
///
/// Scenario: an engine holding lease 1 loops for two beats, with cards 1 and 2 due in `acme` and card 3 in `beta`; the advance of card 1 panics in each.
///
/// Expected behavior:
/// - the engine follows in `acme`, then in `beta`, in each of the two beats, and advances the three cards in each;
/// - the loop tells the failed advance of card 1, `panicked`, twice, once a beat, and nothing more.
#[tokio::test]
async fn a_step_that_panics_ends_neither_its_beat_nor_the_loop() {
    let beta = organisation("beta");
    let engine = StandIn::among([
        (acme(), vec![card(1), card(2)]),
        (beta.clone(), vec![card(3)]),
    ])
    .panicking_at(Part::Advance, card(1));
    let mut ticks = Ticking::only(2);
    let stop = ticks.stop();
    let mut told = Vec::new();

    run(&engine, &mut ticks, stop, |said| told.push(said)).await;

    assert_eq!(engine.followed(), [acme(), beta.clone(), acme(), beta]);
    let advanced: Vec<Call> = engine
        .calls()
        .into_iter()
        .filter(|call| call.is_advance())
        .collect();
    let each = [1, 2, 3].map(|n| Call::Advance(lease(1).number, card(n)));
    assert_eq!(advanced, [each, each].concat());
    let panicked = Told::NotAdvanced {
        organisation: acme(),
        card: card(1),
        why: not_advanced(Failure::Panicked),
    };
    assert_eq!(told, [panicked.clone(), panicked]);
}

/// The loop ends once it is told to, though its next tick has come already: a stop goes before a tick.
///
/// Scenario: on the runtime's paused clock, an engine holding lease 1 loops on four ticks that come at once, then one that never comes; the stop comes in its second beat; the loop is given a minute.
///
/// Expected behavior:
/// - the loop ends within the minute, having begun two beats.
#[tokio::test(start_paused = true)]
async fn the_loop_ends_at_its_stop_though_its_next_tick_has_come() {
    let engine = StandIn::new(&[Some(lease(1))], &[], None);
    let stop = poll_fn(|_| {
        if engine.beats() >= 2 {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    });

    let ended = timeout(
        Duration::from_secs(60),
        run(&engine, &mut Ticking::only(4), stop, |_| {}),
    )
    .await;

    assert_eq!((ended, engine.beats()), (Ok(()), 2));
}

/// The loop tells that it stands by each time it begins to: a second time, after it held the lease between.
///
/// Scenario: an engine loops on ticks that come at once; its holds answer none, then lease 1, then none ever after; the loop is stopped after its fourth beat.
///
/// Expected behavior:
/// - the loop tells that it stands by twice, and nothing more.
#[tokio::test]
async fn the_loop_tells_each_time_that_it_begins_to_stand_by() {
    let engine = StandIn::new(&[None, Some(lease(1)), None], &[], None);
    let stop = poll_fn(|_| {
        if engine.beats() >= 4 {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    });
    let mut told = Vec::new();

    run(&engine, &mut Ticking::always(), stop, |said| {
        told.push(said);
    })
    .await;

    assert_eq!(told, [Told::StandsBy, Told::StandsBy]);
}

/// A stop ends the loop after its beat in flight: the beat advances every card due, and no beat begins after it.
///
/// Scenario: an engine holding lease 1 loops on ticks that come at once; cards 1, 2 and 3 are due; the stop comes as soon as the first card is advanced.
///
/// Expected behavior:
/// - the loop ends having begun one beat, in which it advanced all three cards.
#[tokio::test]
async fn a_stop_ends_the_loop_after_its_beat_in_flight() {
    let engine = StandIn::new(&[Some(lease(1))], &[card(1), card(2), card(3)], None);
    let stop = poll_fn(|_| {
        if engine.calls().iter().any(|call| call.is_advance()) {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    });

    run(&engine, &mut Ticking::always(), stop, |_| {}).await;

    let advanced: Vec<Call> = engine
        .calls()
        .into_iter()
        .filter(|call| call.is_advance())
        .collect();
    assert_eq!(engine.beats(), 1);
    assert_eq!(
        advanced,
        [
            Call::Advance(lease(1).number, card(1)),
            Call::Advance(lease(1).number, card(2)),
            Call::Advance(lease(1).number, card(3)),
        ]
    );
}

/// The loop beats once a tick: it waits for a tick before each beat, the first among them.
///
/// Scenario: an engine holding lease 1 loops on three ticks that come at once, then one that never comes, whose wait the loop's stop ends.
///
/// Expected behavior:
/// - the loop ends having begun three beats.
#[tokio::test]
async fn the_loop_beats_once_a_tick() {
    let engine = StandIn::new(&[Some(lease(1))], &[], None);
    let mut ticks = Ticking::only(3);
    let stop = ticks.stop();

    run(&engine, &mut ticks, stop, |_| {}).await;

    assert_eq!(engine.beats(), 3);
}

/// A stop that comes before the first beat does not skip it: the loop beats at its first tick whenever its stop comes.
///
/// Scenario: an engine holding lease 1 loops on ticks that come at once, under a stop that came before the loop began.
///
/// Expected behavior:
/// - the loop ends having begun one beat.
#[tokio::test]
async fn a_stop_that_comes_before_the_first_beat_does_not_skip_it() {
    let engine = StandIn::new(&[Some(lease(1))], &[], None);

    run(&engine, &mut Ticking::always(), ready(()), |_| {}).await;

    assert_eq!(engine.beats(), 1);
}

/// A stop that comes while the loop waits for its next tick ends the loop at once, and does not wait for the tick.
///
/// Scenario: on the runtime's paused clock, an engine holding lease 1 loops on one tick that comes at once, then one that never comes; the stop comes once the loop waits for it; the loop is given a minute.
///
/// Expected behavior:
/// - the loop ends within the minute, having begun one beat.
#[tokio::test(start_paused = true)]
async fn a_stop_cuts_the_wait_for_the_next_tick_short() {
    let engine = StandIn::new(&[Some(lease(1))], &[], None);
    let mut ticks = Ticking::only(1);
    let stop = ticks.stop();

    let ended = timeout(
        Duration::from_secs(60),
        run(&engine, &mut ticks, stop, |_| {}),
    )
    .await;

    assert_eq!(ended, Ok(()));
    assert_eq!(engine.beats(), 1);
}

/// The loop's last act gives back the lease that its last beat left it, once, after the beat in flight has ended, so that another engine claims one at once.
///
/// Scenario: an engine loops on ticks that come at once; its holds answer lease 1, then lease 2; cards 1 and 2 are due; the stop comes as soon as the second beat has advanced card 1. Another engine, holding lease 1 with nothing due, loops for two beats, and its second's hold fails.
///
/// Expected behavior:
/// - the first engine's calls end with the advance of card 2 for lease 2, then lease 2 given back, and no other call gives a lease back;
/// - the second's end with its failed hold, then lease 1 given back, which may still stand.
#[tokio::test]
async fn the_loop_gives_its_lease_back_once_as_its_last_act() {
    let engine = StandIn::new(&[Some(lease(1)), Some(lease(2))], &[card(1), card(2)], None);
    let (first, second) = (lease(1).number, lease(2).number);
    let stop = poll_fn(|_| {
        if engine.calls().contains(&Call::Advance(second, card(1))) {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    });
    let failing = StandIn::new(&[Some(lease(1))], &[], None).failing_in(&[None, Some(Step::Hold)]);
    let mut ticks = Ticking::only(2);
    let stop_failing = ticks.stop();

    run(&engine, &mut Ticking::always(), stop, |_| {}).await;
    run(&failing, &mut ticks, stop_failing, |_| {}).await;

    let last = [Call::Advance(second, card(2)), Call::GiveBack(second)];
    assert!(engine.calls().ends_with(&last), "{:?}", engine.calls());
    assert_eq!(given_back(&engine), [last[1]]);
    let last = [Call::Hold(Some(first)), Call::GiveBack(first)];
    assert!(failing.calls().ends_with(&last), "{:?}", failing.calls());
    assert_eq!(given_back(&failing), [last[1]]);
}

/// Returns the calls that gave a lease back, in order.
fn given_back(engine: &StandIn) -> Vec<Call> {
    let calls = engine.calls().into_iter();
    calls.filter(|call| call.is_give_back()).collect()
}

/// An engine that has no lease as its loop ends gives none back: one that stands by, whether or not it held a lease before, and one that found its lease gone in its last beat.
///
/// Scenario: on the runtime's paused clock, three engines loop for two beats each: the first stands by in both; the second holds lease 1, then stands by; the third holds lease 1, and the advance of card 1 takes ten seconds in each beat, after which a renewal answers none.
///
/// Expected behavior:
/// - each loop ends having begun its two beats, and none makes a call that gives a lease back.
#[tokio::test(start_paused = true)]
async fn an_engine_that_has_no_lease_gives_none_back() {
    let engines = [
        StandIn::new(&[None], &[], None),
        StandIn::new(&[Some(lease(1)), None], &[], None),
        StandIn::new(&[Some(lease(1))], &[card(1), card(2)], None)
            .taking(card(1), 10)
            .renewing(Ok(None)),
    ];

    for engine in engines {
        let mut ticks = Ticking::only(2);
        let stop = ticks.stop();

        run(&engine, &mut ticks, stop, |_| {}).await;

        assert_eq!(engine.beats(), 2);
        assert_eq!(given_back(&engine), [], "{:?}", engine.calls());
    }
}

/// A give-back that fails is told once, the last that the loop tells, and is not tried again: the loop ends.
///
/// Scenario: on the runtime's paused clock, an engine holding lease 1 loops for one beat, in which the advance of card 1 passes it over; the give-back of its lease finds the flow's store busy; the loop is given a minute.
///
/// Expected behavior:
/// - the loop ends within the minute, having given the lease back once;
/// - it tells the card passed over, then the failure of the give-back, and nothing more.
#[tokio::test(start_paused = true)]
async fn a_give_back_that_fails_is_told_once_and_not_tried_again() {
    let engine = StandIn::new(&[Some(lease(1))], &[card(1)], None)
        .passing_over(card(1))
        .not_giving_back(BUSY);
    let mut told = Vec::new();

    let ended = timeout(
        Duration::from_secs(60),
        run(&engine, &mut Ticking::always(), ready(()), |said| {
            told.push(said);
        }),
    )
    .await;

    assert_eq!(ended, Ok(()));
    assert_eq!(given_back(&engine), [Call::GiveBack(lease(1).number)]);
    let passed = Told::PassedOver {
        organisation: acme(),
        card: card(1),
    };
    assert_eq!(told, [passed, Told::NotGivenBack(BUSY)]);
}

/// Returns how many failed beats each renewal of a lease that `engine` had was given, in order, over a loop of `beats` beats.
async fn written(engine: &StandIn, beats: usize) -> Vec<u32> {
    let mut ticks = Ticking::only(beats);
    let stop = ticks.stop();
    run(engine, &mut ticks, stop, |_| {}).await;
    engine.failed_beats()
}

/// A beat whose hold fails is counted, one after another, and a whole beat takes the count to 0.
///
/// Scenario: an engine loops for five beats, and claims lease 1 in the first; the holds of the second and the third fail.
///
/// Expected behavior:
/// - the renewals that open the four later beats write 0, 1, 2 and, after the whole fourth, 0.
#[tokio::test]
async fn a_beat_whose_hold_fails_is_counted_until_a_whole_one() {
    let fails = [None, Some(Step::Hold), Some(Step::Hold)];
    let engine = StandIn::new(&[Some(lease(1))], &[], None).failing_in(&fails);

    assert_eq!(written(&engine, 5).await, [0, 1, 2, 0]);
}

/// A beat that cannot read which organisations have work is counted, one after another, the one that claimed the lease among them, and a whole beat takes the count to 0.
///
/// Scenario: an engine loops for four beats, and claims lease 1 in the first; that read fails in the first two.
///
/// Expected behavior:
/// - the renewals that open the three later beats write 1, 2 and, after the whole third, 0.
#[tokio::test]
async fn a_beat_that_cannot_read_what_has_work_is_counted_until_a_whole_one() {
    let engine = StandIn::new(&[Some(lease(1))], &[], None).failing_in(&[Some(Step::Working); 2]);

    assert_eq!(written(&engine, 4).await, [1, 2, 0]);
}

/// A beat whose renewal on its way fails is counted, and that renewal writes how many failed before its beat; a lease claimed anew begins the count at 0.
///
/// Scenario: on the runtime's paused clock, an engine loops for three beats, in each of which the advance of card 1 takes ten seconds and the renewal after it fails; its first hold claims lease 1, and its second and third answer the same lease, or lease 2, which the second then claims.
///
/// Expected behavior:
/// - with lease 1 throughout, the renewals write 0 in the first beat, 1 twice in the second and 2 twice in the third;
/// - where the second claims lease 2, the renewal on its way writes 0, and the third's 1.
#[tokio::test(start_paused = true)]
async fn a_beat_whose_renewal_fails_is_counted_and_a_claim_begins_at_0() {
    for (second, wrote) in [(1, [0, 1, 1, 2, 2]), (2, [0, 1, 0, 1, 1])] {
        let holds = [Some(lease(1)), Some(lease(second))];
        let engine = StandIn::new(&holds, &[card(1), card(2)], None)
            .taking(card(1), 10)
            .renewing(Err(BUSY));

        assert_eq!(written(&engine, 3).await, wrote, "lease {second}");
    }
}
