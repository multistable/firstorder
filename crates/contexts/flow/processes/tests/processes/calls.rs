// SPDX-License-Identifier: Apache-2.0
//! The calls that the engine makes beside its beat, on the runtime's paused clock: one that is slow puts off no beat; how many there are at once, in every organisation together; an effect that a call performs, which no other does; the lease, at which each looks once, before it begins, and whose loss ends none; a keeping that never comes back, which is cut; and the stop, which hands out nothing more, waits for what runs, tells each call that it leaves, and gives the lease back last.

use std::future::ready;
use std::time::Duration;

use firstorder_flow_processes::{
    CALLS_AT_ONCE, Calls, FailedTry, KEEP_SECONDS, NotPerformed, Rotation, STOP_SECONDS, Told,
    Tried, beat, run,
};
use flow_application::{EffectKind, Failure, LEASE_SECONDS, Performed, TRY_SECONDS};
use tokio::task::yield_now;
use tokio::time::{Instant, advance, sleep, timeout};
use wire::access::OrganisationId;

use crate::stand_in::{
    BUSY, Call, StandIn, acme, back, card, effect, handed, lease, organisation, settled,
};
use crate::ticking::{Hanging, Ticking, begun};

/// How long the slow call of a test takes, in seconds: nearly as long as a try may.
const SLOW: u64 = TRY_SECONDS as u64 - 10;

/// Returns `engine` where `of` owes one more effect, that of card `n`, whose try settles it after [`SLOW`] seconds.
fn slow(engine: StandIn, of: &OrganisationId, n: u32) -> StandIn {
    engine.owing(of, n, Ok(Performed::Settled), SLOW)
}

/// Returns an engine that holds lease 1, where each of `of` has work, with no card due.
fn among<const MANY: usize>(of: &[OrganisationId; MANY]) -> StandIn {
    StandIn::among(of.clone().map(|of| (of, Vec::new())))
}

/// A call that is slow puts off no card's step and no renewal of the lease: the loop beats on beside it as it would with none.
///
/// Scenario: an engine loops until it has begun four beats; card 1 is due in `acme`, which owes an effect whose call takes 170 seconds, and card 2 in `beta`. Another such engine's organisations have no card due.
///
/// Expected behavior:
/// - the first beats at 0, 1, 2 and 3 seconds, and advances both cards in each;
/// - the second beats at 0, at 1, where it finds nothing to hand out, and at its ticks, at 10 and 20;
/// - each performs the effect once.
#[tokio::test(start_paused = true)]
async fn a_slow_call_puts_off_no_cards_step_and_no_renewal_of_the_lease() {
    let beta = organisation("beta");
    let of = |due: [Vec<_>; 2]| StandIn::among([acme(), beta.clone()].into_iter().zip(due));
    let cards = slow(of([vec![card(1)], vec![card(2)]]), &acme(), 1);
    let none = slow(of([vec![], vec![]]), &acme(), 1);

    let came = [begun(&cards, 4).await, begun(&none, 4).await];

    assert_eq!(came, [[0, 1, 2, 3], [0, 1, 10, 20]]);
    let advances = cards.calls().into_iter().filter(|call| call.is_advance());
    assert_eq!(advances.count(), 8);
    assert_eq!([cards.tried(), none.tried()], [[card(1)], [card(1)]]);
}

/// The engine makes at most [`CALLS_AT_ONCE`] calls at once, in every organisation together, however many effects are due and however often it beats; once they have come back, it makes as many again.
///
/// Scenario: three organisations each owe twelve effects, whose calls take 170 seconds each. An engine beats five times while the first calls run; then those come back, and it beats five times more.
///
/// Expected behavior:
/// - eight effects are performed in the first five beats, and eight more in the next five.
#[tokio::test(start_paused = true)]
async fn the_calls_at_once_are_bounded_in_every_organisation_together() {
    let of = ["acme", "beta", "gamma"].map(organisation);
    let engine = (0..36).fold(among(&of), |engine, n: u32| {
        slow(engine, &of[usize::try_from(n / 12).unwrap()], n + 1)
    });
    let (mut calls, mut rotation) = (Calls::default(), Rotation::default());

    let mut made = Vec::new();
    for _ in 0..2 {
        for _ in 0..5 {
            let _ = beat(&engine, &mut None, &mut calls, &mut rotation).await;
            yield_now().await;
        }
        made.push(engine.tried().len());
        let _ = back(&mut calls).await;
    }

    assert_eq!(made, [8, 16]);
    assert_eq!(CALLS_AT_ONCE.get(), 8);
}

/// An organisation with a hundred effects due takes no other's place: what is handed out goes round the organisations.
///
/// Scenario: organisation `acme` owes a hundred effects, and `beta` and `gamma` one each, whose calls take 170 seconds each; an engine beats twice.
///
/// Expected behavior:
/// - the first beat hands out two effects of `acme`'s, as many as a third of eight calls holds, and then `beta`'s and `gamma`'s;
/// - the second divides the four calls that there is room for so too: it hands out one more of `acme`'s, and the others owe no more.
#[tokio::test(start_paused = true)]
async fn an_organisation_with_a_hundred_effects_due_takes_no_others_place() {
    let of = ["acme", "beta", "gamma"].map(organisation);
    let engine = (1..=100).fold(among(&of), |engine, n| slow(engine, &of[0], n));
    let engine = slow(slow(engine, &of[1], 101), &of[2], 102);
    let (mut calls, mut rotation) = (Calls::default(), Rotation::default());

    let mut came = Vec::new();
    for _ in 0..2 {
        let beaten = beat(&engine, &mut None, &mut calls, &mut rotation).await;
        came.push(handed(beaten));
    }

    assert_eq!(
        came,
        [vec![card(1), card(2), card(101), card(102)], vec![card(3)]]
    );
}

/// An organisation whose effects there was no room for waits for a call to come back, and not for the tick.
///
/// Scenario: an engine loops until it has begun four beats; `acme` owes nine effects, one more than there is room for, whose calls take 170 seconds each.
///
/// Expected behavior:
/// - it beats at 0, 1, 2 and 3 seconds, since there may be room at each.
#[tokio::test(start_paused = true)]
async fn an_effect_that_there_was_no_room_for_does_not_wait_for_the_tick() {
    let engine = (1..=9).fold(among(&[acme()]), |engine, n| slow(engine, &acme(), n));

    assert_eq!(begun(&engine, 4).await, [0, 1, 2, 3]);
}

/// An effect that a call performs is handed out to no other, though its row still says that it is due, since the call has not begun its try yet; and it hides none that is due after it.
///
/// Scenario: `acme` owes six effects and `beta` one; an engine beats twice, before any call has begun, so that every effect is due still as it beats again.
///
/// Expected behavior:
/// - the first beat hands out the first four of `acme`'s and `beta`'s, and the second the fifth of `acme`'s, as its part of the three that there is room for;
/// - each of the six is performed once.
#[tokio::test]
async fn an_effect_that_a_call_performs_is_handed_out_to_no_other() {
    let of = ["acme", "beta"].map(organisation);
    let engine = (1..=7).fold(among(&of), |engine, n| {
        engine.owing(&of[usize::from(n == 7)], n, Ok(Performed::Settled), 0)
    });
    let (mut calls, mut rotation) = (Calls::default(), Rotation::default());

    let first = beat(&engine, &mut None, &mut calls, &mut rotation).await;
    let second = beat(&engine, &mut None, &mut calls, &mut rotation).await;

    assert_eq!(handed(first), [1, 2, 3, 4, 7].map(card));
    assert_eq!(handed(second), [card(5)]);
    let once = [1, 2, 3, 4, 7, 5];
    assert_eq!(back(&mut calls).await, once.map(settled));
    assert_eq!(engine.tried(), once.map(card));
}

/// A call begins no try once its engine's lease has ended: it comes to nothing, which nobody is told, and its effect is for the engine that has the lease.
///
/// Scenario: an engine claims a lease and beats once, in which it hands out the effect of card 1; the call is begun 44 seconds later, a second before the lease ends; and, for another such engine, 45 seconds later.
///
/// Expected behavior:
/// - the first performs the effect, and the second does not, and brings back nothing.
#[tokio::test(start_paused = true)]
async fn a_call_begins_no_try_once_its_engines_lease_has_ended() {
    let lasts = u64::from(LEASE_SECONDS);
    for (seconds, came) in [(lasts - 1, vec![settled(1)]), (lasts, vec![])] {
        let engine = among(&[acme()]).owing(&acme(), 1, Ok(Performed::Settled), 0);
        let mut calls = Calls::default();

        let beaten = beat(&engine, &mut None, &mut calls, &mut Rotation::default()).await;
        advance(Duration::from_secs(seconds)).await;

        assert_eq!(handed(beaten), [card(1)]);
        assert_eq!(back(&mut calls).await, came, "after {seconds} s");
        assert_eq!(engine.tried().len(), came.len(), "after {seconds} s");
    }
}

/// A lease that is lost ends no call that runs: the try goes on, and comes back as any does.
///
/// Scenario: an engine beats twice: it claims lease 1, and hands out an effect whose call takes 170 seconds and begins its try at once; then another engine's lease stands.
///
/// Expected behavior:
/// - the call comes back settled, 170 seconds after it began.
#[tokio::test(start_paused = true)]
async fn a_lease_that_is_lost_ends_no_call_that_runs() {
    let engine = slow(StandIn::new(&[Some(lease(1)), None], &[], None), &acme(), 1);
    let (mut mine, mut calls) = (None, Calls::default());
    let start = Instant::now();

    for _ in 0..2 {
        let _ = beat(&engine, &mut mine, &mut calls, &mut Rotation::default()).await;
        yield_now().await;
    }

    assert_eq!(mine, None);
    assert_eq!(back(&mut calls).await, [settled(1)]);
    assert_eq!(start.elapsed().as_secs(), SLOW);
}

/// The unit that keeps why no try could begin is cut where it does not come back, as where its connection went with no word: it is told as one that lost it, and its effect is handed out again.
///
/// Scenario: an engine beats twice; `acme` owes an effect of which no try can begin, the flow's store busy, and the unit that is to keep that never comes back. After each beat the call is waited for as long as a try may take.
///
/// Expected behavior:
/// - each beat hands out the effect, and its call comes back ten seconds later: it failed, the store busy, and that was not kept, the store lost.
#[tokio::test(start_paused = true)]
async fn a_keeping_that_never_comes_back_is_cut_and_its_effect_handed_out_again() {
    let engine = among(&[acme()]).owing(&acme(), 1, Err(BUSY), 0);
    let engine = engine.never_untried();
    let (mut calls, mut rotation) = (Calls::default(), Rotation::default());
    let most = Duration::from_secs(TRY_SECONDS.into());

    let mut came = Vec::new();
    for _ in 0..2 {
        let start = Instant::now();
        let beaten = beat(&engine, &mut None, &mut calls, &mut rotation).await;
        let tried = timeout(most, back(&mut calls)).await;
        came.push((handed(beaten), tried.ok(), start.elapsed().as_secs()));
    }

    let unkept = Tried {
        effect: effect(1).key,
        became: Err(FailedTry {
            failure: BUSY,
            unkept: Some(Failure::Flow(flow_ports::Failure::Lost)),
        }),
        rest: None,
    };
    let each = (vec![card(1)], Some(vec![unkept]), 10);
    assert_eq!(came, [each.clone(), each]);
    assert_eq!(KEEP_SECONDS, 10);
}

/// A beat hands out nothing once the engine was told to stop, though it goes on with its cards.
///
/// Scenario: an engine loops under a stop that came before its first beat, with card 1 due in `acme`, which owes the effect of card 1.
///
/// Expected behavior:
/// - it advances card 1, performs nothing, and gives its lease back.
#[tokio::test]
async fn a_beat_hands_out_nothing_once_the_stop_came() {
    let engine = StandIn::new(&[Some(lease(1))], &[card(1)], None);
    let engine = engine.owing(&acme(), 1, Ok(Performed::Settled), 0);

    run(&engine, &mut Ticking::always(), ready(()), |_| {}).await;

    assert_eq!(engine.tried(), []);
    let number = lease(1).number;
    let last = [
        Call::Advance(number, card(1)),
        Call::Owed(CALLS_AT_ONCE),
        Call::GiveBack(number),
    ];
    assert!(engine.calls().ends_with(&last), "{:?}", engine.calls());
}

/// Loops `engine` under the stop that comes once it has beaten once, and returns what it told, each with whether the lease was given back before, and how many seconds it took.
async fn stopped(engine: &StandIn) -> (Vec<(Told, bool)>, u64) {
    let start = Instant::now();
    let mut ticks = Ticking::only(1);
    let stop = ticks.stop();
    let mut told = Vec::new();
    run(engine, &mut ticks, stop, |said| {
        told.push((said, engine.calls().iter().any(|call| call.is_give_back())));
    })
    .await;
    (told, start.elapsed().as_secs())
}

/// A stop waits for the calls in flight, hears what becomes of each, and gives the lease back after them, and no later than it must.
///
/// Scenario: an engine beats once and is stopped; `acme` owes two effects: the call of the first fails after three seconds, the flow's store busy, and that of the second settles it after five.
///
/// Expected behavior:
/// - the loop ends five seconds after it began, and tells the failure alone, before it gives its lease back, as its last act.
#[tokio::test(start_paused = true)]
async fn a_stop_waits_for_the_calls_in_flight_and_then_gives_the_lease_back() {
    let engine = among(&[acme()]).owing(&acme(), 1, Err(BUSY), 3).owing(
        &acme(),
        2,
        Ok(Performed::Settled),
        5,
    );

    let (told, seconds) = stopped(&engine).await;

    let failed = Told::NotPerformed {
        organisation: acme(),
        effect: effect(1).key,
        why: NotPerformed::Failed(FailedTry {
            failure: BUSY,
            unkept: None,
        }),
    };
    assert_eq!((told, seconds), (vec![(failed, false)], 5));
    let last = engine.calls().last().copied();
    assert_eq!(last, Some(Call::GiveBack(lease(1).number)));
}

/// A stop leaves the calls that have not come back after its eight seconds, and tells each, by its organisation, its effect's id and its kind, before it gives the lease back.
///
/// Scenario: an engine beats once and is stopped; `acme` owes an effect whose call takes two seconds and one whose call takes 170, and `beta` another such one.
///
/// Expected behavior:
/// - the loop ends eight seconds after it began;
/// - it tells the second and the third effect as left, in that order, and nothing of the first, and then gives its lease back, as its last act.
#[tokio::test(start_paused = true)]
async fn each_call_left_at_a_stop_is_told_before_the_lease_is_given_back() {
    let of = ["acme", "beta"].map(organisation);
    let engine = among(&of).owing(&of[0], 1, Ok(Performed::Settled), 2);
    let engine = slow(slow(engine, &of[0], 2), &of[1], 3);

    let (told, seconds) = stopped(&engine).await;

    let left = |n, of: &OrganisationId| Told::Left {
        organisation: of.clone(),
        effect: effect(n).id,
        kind: EffectKind::ReadPulls,
    };
    assert_eq!(told, [(left(2, &of[0]), false), (left(3, &of[1]), false)]);
    assert_eq!(seconds, u64::from(STOP_SECONDS));
    let last = engine.calls().last().copied();
    assert_eq!(last, Some(Call::GiveBack(lease(1).number)));
}

/// A beat that has not ended eight seconds after the stop came is cut there, so that the calls beside it are told, and the lease is given back, within the program's ten.
///
/// Scenario: an engine loops on ticks that come at once; its first beat hands out an effect whose call takes 170 seconds, and its second never comes back from its read of which organisations have work; the stop comes after one second.
///
/// Expected behavior:
/// - the loop ends nine seconds after it began, and tells the call as left;
/// - its last act gives the lease back.
#[tokio::test(start_paused = true)]
async fn a_beat_that_outlasts_a_stops_seconds_is_cut_and_the_calls_beside_it_told() {
    let engine = Hanging(slow(among(&[acme()]), &acme(), 1));
    let start = Instant::now();
    let mut told = Vec::new();

    let stop = sleep(Duration::from_secs(1));
    run(&engine, &mut Ticking::always(), stop, |said| {
        told.push(said);
    })
    .await;

    assert_eq!(start.elapsed().as_secs(), 1 + u64::from(STOP_SECONDS));
    let left = Told::Left {
        organisation: acme(),
        effect: effect(1).id,
        kind: EffectKind::ReadPulls,
    };
    assert_eq!(told, [left]);
    let last = engine.0.calls().last().copied();
    assert_eq!(last, Some(Call::GiveBack(lease(1).number)));
}
