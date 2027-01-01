// SPDX-License-Identifier: Apache-2.0
//! The effects that a beat performs after its cards: at most its number of them, whatever became of the cards; a try that fails, panics or takes too long, which stops no other and says nothing of its card, and what is kept of one that failed; a busy head, which stops its organisation's; and the forge's rest, which the loop keeps beside its lease whatever became of the try that began it, and tells once.

use std::future::ready;

use firstorder_flow_processes::{
    EFFECTS_A_BEAT, FailedTry, NotPerformed, Rotation, Told, Tried, beat, run,
};
use flow_application::{Advanced, Failed, Failure, Performed, Rest, TRY_SECONDS};

use crate::stand_in::{
    BUSY, Call, Part, StandIn, Step, acme, advanced, at, card, effect, lease, not_advanced,
    organisation, performed, settled, worked,
};
use crate::ticking::Ticking;

/// Returns an engine that holds lease 1, where `acme` alone has work, with no card due.
fn owing_alone() -> StandIn {
    StandIn::new(&[Some(lease(1))], &[], None)
}

/// Returns the rest that a try begins which the forge failed so, `failed`, until 60 s after the tests' first instant.
fn resting(failed: Failed) -> Rest {
    Rest {
        failed,
        until: at(60),
    }
}

/// Returns why performing an effect failed, `failure`, where keeping that did not.
const fn failed_with(failure: Failure) -> FailedTry {
    FailedTry {
        failure,
        unkept: None,
    }
}

/// A beat performs an organisation's effects after its cards, the earliest due first, and at most [`EFFECTS_A_BEAT`] of them, whether or not a card of the organisation is due.
///
/// Scenario: an engine beats once; `acme` owes twelve effects, those of cards 1 to 12, in that order; for one engine card 1 is due too, and for another no card is.
///
/// Expected behavior:
/// - the engine asks for the ten effects that a beat performs, and performs those of cards 1 to 10, in order, each once, and after the advance where there is one;
/// - the beat answers each of the ten with what became of it.
#[tokio::test]
async fn a_beat_performs_at_most_its_effects_after_its_cards() {
    assert_eq!(EFFECTS_A_BEAT.get(), 10);
    for due in [vec![card(1)], vec![]] {
        let engine = StandIn::new(&[Some(lease(1))], &due, None);
        let engine = (1..=12).fold(engine, |engine, n| {
            engine.owing(&acme(), n, Ok(Performed::Settled), 0)
        });

        let beaten = beat(&engine, &mut None, &mut None, &mut Rotation::default()).await;

        let ten: Vec<_> = (1..=10).map(card).collect();
        assert_eq!(engine.tried(), ten);
        let calls = engine.calls();
        let owed = calls.len() - 11;
        assert_eq!(calls[owed], Call::Owed(EFFECTS_A_BEAT));
        let advances: Vec<_> = due
            .iter()
            .map(|card| Call::Advance(lease(1).number, *card))
            .collect();
        assert!(calls[..owed].ends_with(&advances), "{calls:?}");
        let settled: Vec<_> = (1..=10).map(settled).collect();
        assert_eq!(performed(beaten), settled);
    }
}

/// The effect of a card is performed whatever became of the card's step: a step that fails, or that passes the card over, holds back no effect.
///
/// Scenario: an engine beats once, with card 1 due, which owes an effect; the advance of card 1 fails. Another such engine's advance panics, and another's passes the card over.
///
/// Expected behavior:
/// - each engine performs the effect of card 1, and answers what became of it.
#[tokio::test]
async fn a_card_whose_step_fails_still_has_its_effect_performed() {
    let due = || {
        StandIn::new(&[Some(lease(1))], &[card(1)], None).owing(
            &acme(),
            1,
            Ok(Performed::Settled),
            0,
        )
    };
    let engines = [
        (
            due().failing_at(card(1)),
            Err(not_advanced(Failure::NoSuchCard(card(1)))),
        ),
        (
            due().panicking_at(Part::Advance, card(1)),
            Err(not_advanced(Failure::Panicked)),
        ),
        (due().passing_over(card(1)), Ok(Advanced::PassedOver)),
    ];

    for (engine, answer) in engines {
        let beaten = beat(&engine, &mut None, &mut None, &mut Rotation::default()).await;

        let worked = worked(beaten);
        assert_eq!(worked.advanced, [(card(1), answer)]);
        assert_eq!(worked.performed, Ok(vec![settled(1)]));
    }
}

/// An effect whose try fails, or panics, is answered so, stops no other, and says nothing of its card: the engine keeps no failure of the card, so that nothing puts the card's step off, and is asked to keep the effect's own, by its row, as it fails.
///
/// Scenario: the loop runs one beat of an engine, with cards 1, 2 and 3 due, each owing an effect; the try of card 2's fails, the flow's store busy. Another such engine's try of card 2's effect panics; and of a third, whose try fails as the first's does, keeping that fails too, so again.
///
/// Expected behavior:
/// - the effects of cards 1, 2 and 3 are performed, in order;
/// - the engine is asked to keep no card's failure, and once, before the effect of card 3, that card 2's effect failed, by the effect's id;
/// - the loop tells one thing: that card 2's effect of `acme` was not performed, with the failure, and with why that was not kept where it was not.
#[tokio::test]
async fn an_effect_that_fails_stops_no_other_and_keeps_nothing_of_its_card() {
    let due = [card(1), card(2), card(3)];
    let owing = |answer| {
        StandIn::new(&[Some(lease(1))], &due, None)
            .owing(&acme(), 1, Ok(Performed::Settled), 0)
            .owing(&acme(), 2, answer, 0)
            .owing(&acme(), 3, Ok(Performed::Settled), 0)
    };
    let unkept = FailedTry {
        failure: BUSY,
        unkept: Some(BUSY),
    };
    let engines = [
        (owing(Err(BUSY)), failed_with(BUSY)),
        (
            owing(Ok(Performed::Settled)).panicking_at(Part::Perform, card(2)),
            failed_with(Failure::Panicked),
        ),
        (owing(Err(BUSY)).untried(Err(BUSY)), unkept),
    ];

    for (engine, why) in engines {
        let mut told = Vec::new();

        run(&engine, &mut Ticking::always(), ready(()), |said| {
            told.push(said);
        })
        .await;

        assert_eq!(engine.tried(), due);
        let calls = engine.calls();
        assert!(!calls.iter().any(|call| call.is_keep()), "{calls:?}");
        let perform = |n| Call::Perform(effect(n).id, card(n));
        let kept = [perform(2), Call::Untried(effect(2).id), perform(3)];
        let last = &calls[..calls.len() - 1];
        assert!(last.ends_with(&kept), "{calls:?}");
        let not_performed = Told::NotPerformed {
            organisation: acme(),
            effect: effect(2).key,
            why: NotPerformed::Failed(why),
        };
        assert_eq!(told, [not_performed]);
    }
}

/// A try that has not come back once its time has gone, by the runtime's clock, is cut there, and is late: the next effect is performed, and the loop tells it.
///
/// Scenario: the loop runs one beat of an engine; `acme` owes the effects of cards 1 and 2; performing the first takes a second longer than a try may, and the second a second less.
///
/// Expected behavior:
/// - both are performed, and the loop tells one thing: that card 1's effect was late.
#[tokio::test(start_paused = true)]
async fn a_try_that_takes_longer_than_it_may_is_cut_and_told_as_late() {
    let most = u64::from(TRY_SECONDS);
    let engine = owing_alone()
        .owing(&acme(), 1, Ok(Performed::Settled), most + 1)
        .owing(&acme(), 2, Ok(Performed::Settled), most - 1);
    let mut told = Vec::new();

    run(&engine, &mut Ticking::always(), ready(()), |said| {
        told.push(said);
    })
    .await;

    assert_eq!(engine.tried(), [card(1), card(2)]);
    assert_eq!(
        told,
        [Told::NotPerformed {
            organisation: acme(),
            effect: effect(1).key,
            why: NotPerformed::Late,
        }]
    );
}

/// A beat renews its lease before an effect as before a card, once ten seconds have gone since it last asked for it, and performs no more where it cannot.
///
/// Scenario: an engine beats once, and claims lease 1; `acme` owes the effects of cards 1, 2 and 3, and performing the first takes ten seconds. Another such engine's renewal answers none.
///
/// Expected behavior:
/// - the first renews its lease after the effect of card 1, and performs the other two;
/// - the second performs that of card 1 alone, and its renewal is the beat's last call.
#[tokio::test(start_paused = true)]
async fn a_slow_effect_has_the_lease_renewed_before_the_next() {
    let owing = || {
        (2..=3).fold(
            owing_alone().owing(&acme(), 1, Ok(Performed::Settled), 10),
            |engine, n| engine.owing(&acme(), n, Ok(Performed::Settled), 0),
        )
    };
    let (renews, loses) = (owing(), owing().renewing(Ok(None)));

    let _ = beat(&renews, &mut None, &mut None, &mut Rotation::default()).await;
    let _ = beat(&loses, &mut None, &mut None, &mut Rotation::default()).await;

    let perform = |n| Call::Perform(effect(n).id, card(n));
    let renewal = Call::Renew(lease(1).number);
    let calls = renews.calls();
    let after = [perform(1), renewal, perform(2), perform(3)];
    assert!(calls.ends_with(&after), "{calls:?}");
    let calls = loses.calls();
    assert!(calls.ends_with(&[perform(1), renewal]), "{calls:?}");
}

/// A busy head of an organisation's log leaves that organisation's effects due, since each might wait for the same head, and stops no other organisation's.
///
/// Scenario: an engine beats once; `acme` has cards 1 and 2 due, each owing an effect, and `beta` owes card 3's; the advance of card 1 finds the head of `acme`'s log busy. Another such engine's advances pass, and the try of card 1's effect finds the head busy.
///
/// Expected behavior:
/// - the first performs card 3's effect alone, and reads no effects due in `acme`;
/// - the second performs those of cards 1 and 3, and not card 2's.
#[tokio::test]
async fn a_busy_head_leaves_its_organisations_effects_due() {
    let beta = organisation("beta");
    let owing = |first| {
        StandIn::among([(acme(), vec![card(1), card(2)]), (beta.clone(), Vec::new())])
            .owing(&acme(), 1, first, 0)
            .owing(&acme(), 2, Ok(Performed::Settled), 0)
            .owing(&beta, 3, Ok(Performed::Settled), 0)
    };
    let of_a_card = owing(Ok(Performed::Settled)).failing_with(card(1), Failure::HeadBusy);
    let of_an_effect = owing(Err(Failure::HeadBusy));

    let _ = beat(&of_a_card, &mut None, &mut None, &mut Rotation::default()).await;
    let _ = beat(
        &of_an_effect,
        &mut None,
        &mut None,
        &mut Rotation::default(),
    )
    .await;

    assert_eq!(of_a_card.tried(), [card(3)]);
    let within = of_a_card.calls_within();
    let read = within.iter().filter(|(_, call)| match call {
        Call::Owed(_) => true,
        Call::Hold(_)
        | Call::Renew(_)
        | Call::Places
        | Call::Look(_)
        | Call::Working
        | Call::Take(_)
        | Call::Untaken(_)
        | Call::Follow(_, _)
        | Call::Due(_)
        | Call::Advance(_, _)
        | Call::Keep(_, _)
        | Call::Perform(_, _)
        | Call::Untried(_)
        | Call::GiveBack(_) => false,
    });
    assert_eq!(read.map(|(of, _)| of).collect::<Vec<_>>(), [&beta]);
    assert_eq!(of_an_effect.tried(), [card(1), card(3)]);
}

/// The failure to read an organisation's effects due is told each time, and takes nothing back of what the engine did for its cards.
///
/// Scenario: the loop runs one beat of an engine, with card 1 due, which owes an effect; the read of the effects due finds the flow's store busy.
///
/// Expected behavior:
/// - card 1 is advanced, and no effect is performed;
/// - the loop tells one thing: that `acme` was not worked in to its end, with the failure.
#[tokio::test]
async fn the_loop_tells_that_the_effects_due_were_not_read() {
    let engine = StandIn::new(&[Some(lease(1))], &[card(1)], None)
        .owing(&acme(), 1, Ok(Performed::Settled), 0)
        .failing_in(&[Some(Step::Owed)]);
    let mut told = Vec::new();

    run(&engine, &mut Ticking::always(), ready(()), |said| {
        told.push(said);
    })
    .await;

    let advance = Call::Advance(lease(1).number, card(1));
    assert!(engine.calls().contains(&advance));
    assert_eq!(engine.tried(), []);
    assert_eq!(
        told,
        [Told::NotWorked {
            organisation: acme(),
            failure: BUSY,
        }]
    );
}

/// After a try that the forge itself failed, the engine performs no effect until the rest ends, keeps the rest from one beat to the next beside its lease, and performs them again once it ended; the cards are advanced all the same.
///
/// Scenario: an engine holding lease 1 beats three times, with card 1 due; `acme` owes the effects of cards 1 and 2; the forge fails the first's, unreachable, and rests until 60 s after the tests' first instant. The first beat is at that instant, the second 59 s after it and the third 60 s after it.
///
/// Expected behavior:
/// - the first beat performs the effect of card 1 alone, and keeps when the rest ends; the second performs none; the third performs that of card 1 again;
/// - each beat advances card 1.
#[tokio::test]
async fn a_failed_asking_rests_the_forge_until_the_rest_ends() {
    let again = Performed::Again { at: at(60) };
    let engine = StandIn::new(&[Some(lease(1))], &[card(1)], None)
        .owing(&acme(), 1, Ok(again), 0)
        .owing(&acme(), 2, Ok(Performed::Settled), 0)
        .resting(1, resting(Failed::Unreachable));
    let (mut mine, mut rest) = (Some(lease(1).number), None);

    let mut each = Vec::new();
    for seconds in [0, 59, 60] {
        engine.at(seconds);
        let beaten = beat(&engine, &mut mine, &mut rest, &mut Rotation::default()).await;
        assert_eq!(
            advanced(beaten.clone()),
            [(acme(), vec![(card(1), Ok(Advanced::Retired))])]
        );
        each.push((performed(beaten), rest));
    }

    let failed = vec![Tried {
        effect: effect(1).key,
        became: Ok(again),
        rest: Some(resting(Failed::Unreachable)),
    }];
    let ends = Some(at(60));
    assert_eq!(
        each,
        [(failed.clone(), ends), (vec![], ends), (failed, ends)]
    );
}

/// The loop tells the failure that began each rest once, with its organisation and its card, and nothing of the beats that the rest holds back.
///
/// Scenario: the loop runs three beats, each at the tests' first instant, of an engine holding lease 1; `acme` owes the effect of card 1, which the forge refuses, and rests until 60 s after that instant.
///
/// Expected behavior:
/// - one telling: the organisation's card 1 not read, refused.
#[tokio::test]
async fn the_loop_tells_the_failure_that_began_a_rest_once() {
    let again = Performed::Again { at: at(60) };
    let engine = owing_alone()
        .owing(&acme(), 1, Ok(again), 0)
        .resting(1, resting(Failed::Refused));
    let mut ticks = Ticking::only(3);
    let stop = ticks.stop();
    let mut told = Vec::new();

    run(&engine, &mut ticks, stop, |telling| told.push(telling)).await;

    assert_eq!(engine.beats(), 3);
    assert_eq!(
        told,
        [Told::NotPerformed {
            organisation: acme(),
            effect: effect(1).key,
            why: NotPerformed::NotRead(Failed::Refused),
        }]
    );
    assert_eq!(engine.tried(), [card(1)]);
}

/// The rest that a try began is kept whatever became of the try, so that the forge is asked nothing more until it ends, and the failure that began it is told once, before that the try failed or was late, where it did or was.
///
/// Scenario: the loop runs three beats, each at the tests' first instant, of an engine where `acme` owes the effects of cards 1 and 2; the forge fails the try of card 1's, unreachable, and rests until 60 s after that instant. For each of what may then become of that try, one engine: it settles its effect, leaves it owed again, is late, or was overtaken by a newer; its second unit finds the flow's store busy, or the head of the log, or panics; or it has not come back once its time has gone, and is cut.
///
/// Expected behavior:
/// - each engine performs the effect of card 1, once, and never card 2's;
/// - the loop tells that card 1's pulls were not read, once; after it, where the try failed or was late, that; and nothing more.
#[tokio::test(start_paused = true)]
async fn the_rest_that_a_try_began_is_kept_whatever_became_of_the_try() {
    let most = u64::from(TRY_SECONDS);
    let owing = |answer, seconds| {
        owing_alone()
            .owing(&acme(), 1, answer, seconds)
            .owing(&acme(), 2, Ok(Performed::Settled), 0)
            .resting(1, resting(Failed::Unreachable))
    };
    let settled = Performed::Settled;
    let failed = |failure| Some(NotPerformed::Failed(failed_with(failure)));
    let ways = [
        (owing(Ok(settled), 0), None),
        (owing(Ok(Performed::Again { at: at(60) }), 0), None),
        (owing(Ok(Performed::Late), 0), Some(NotPerformed::Late)),
        (owing(Ok(Performed::Overtaken), 0), None),
        (owing(Err(BUSY), 0), failed(BUSY)),
        (owing(Err(Failure::HeadBusy), 0), failed(Failure::HeadBusy)),
        (
            owing(Ok(settled), 0).panicking_at(Part::Perform, card(1)),
            failed(Failure::Panicked),
        ),
        (owing(Ok(settled), most + 1), Some(NotPerformed::Late)),
    ];

    for (engine, after) in ways {
        let mut ticks = Ticking::only(3);
        let stop = ticks.stop();
        let mut told = Vec::new();

        run(&engine, &mut ticks, stop, |telling| told.push(telling)).await;

        assert_eq!(engine.beats(), 3);
        assert_eq!(engine.tried(), [card(1)], "{after:?}");
        let not_read = NotPerformed::NotRead(Failed::Unreachable);
        let expected: Vec<_> = [not_read]
            .into_iter()
            .chain(after)
            .map(|why| Told::NotPerformed {
                organisation: acme(),
                effect: effect(1).key,
                why,
            })
            .collect();
        assert_eq!(told, expected);
    }
}
