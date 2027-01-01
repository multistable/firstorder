// SPDX-License-Identifier: Apache-2.0
//! The renewal of the lease inside a beat that runs long, on the runtime's paused clock, which a call that takes time moves by hand: when it comes, and what a beat that cannot renew does and tells.

use std::future::ready;

use firstorder_flow_processes::{
    CARDS_A_BEAT, Calls, LINES_A_BEAT, Rotation, Told, Unrenewed, beat, run,
};
use flow_application::{Advanced, Lease};

use crate::stand_in::{
    BUSY, Call, Part, StandIn, acme, advanced, at, card, held, lease, organisation,
};
use crate::ticking::Ticking;

/// A beat renews its lease before a card once ten seconds have gone since it last asked for the lease, and no sooner, and answers the lease as renewed.
///
/// Scenario: an engine with no lease beats once, and claims lease 1; cards 1, 2, 3 and 4 are due; the advance of card 1 takes 9 seconds, that of card 2 one second, and that of card 3 nine; each renewal answers lease 1, lasting until 90 s.
///
/// Expected behavior:
/// - the lease is renewed once, between the advances of cards 2 and 3: neither 9 seconds after the hold nor 9 seconds after the renewal;
/// - the four cards are advanced for lease 1, in order;
/// - the beat answers the lease as the renewal left it, and that none failed; the engine's lease is still lease 1.
#[tokio::test(start_paused = true)]
async fn a_beat_that_runs_long_renews_its_lease_between_two_cards() {
    let renewed = Lease {
        until: at(90),
        ..lease(1)
    };
    let due = [card(1), card(2), card(3), card(4)];
    let engine = StandIn::new(&[Some(lease(1))], &due, None)
        .taking(card(1), 9)
        .taking(card(2), 1)
        .taking(card(3), 9)
        .renewing(Ok(Some(renewed)));
    let mut mine = None;

    let beaten = beat(
        &engine,
        &mut mine,
        &mut Calls::default(),
        &mut Rotation::default(),
    )
    .await;

    let number = lease(1).number;
    assert_eq!(
        engine.calls(),
        [
            Call::Hold(None),
            Call::Working,
            Call::Follow(number, LINES_A_BEAT),
            Call::Due(CARDS_A_BEAT),
            Call::Advance(number, card(1)),
            Call::Advance(number, card(2)),
            Call::Renew(number),
            Call::Advance(number, card(3)),
            Call::Advance(number, card(4)),
        ]
    );
    let (held, _, unrenewed) = held(beaten);
    assert_eq!((held, unrenewed), (renewed, None));
    assert_eq!(mine, Some(number));
}

/// A beat renews its lease between two organisations' portions, before it follows the second's log.
///
/// Scenario: an engine beats once, and claims lease 1; card 1 is due in `acme`, and its advance takes ten seconds; card 2 is due in `beta`.
///
/// Expected behavior:
/// - the lease is renewed once, after the advance of card 1 and before the follow in `beta`, where card 2 is then advanced.
#[tokio::test(start_paused = true)]
async fn a_beat_that_runs_long_renews_its_lease_between_two_organisations() {
    let engine = StandIn::among([
        (acme(), vec![card(1)]),
        (organisation("beta"), vec![card(2)]),
    ])
    .taking(card(1), 10);

    let beaten = beat(
        &engine,
        &mut None,
        &mut Calls::default(),
        &mut Rotation::default(),
    )
    .await;

    let (held, _, unrenewed) = held(beaten);
    assert_eq!((held, unrenewed), (lease(1), None));
    let number = lease(1).number;
    let calls = engine.calls();
    let [.., after, renewal, follow, _, last] = calls[..] else {
        panic!("a beat of two portions: {calls:?}")
    };
    assert_eq!(after, Call::Advance(number, card(1)));
    assert_eq!(renewal, Call::Renew(number));
    assert!(follow.is_follow(), "{calls:?}");
    assert_eq!(last, Call::Advance(number, card(2)));
    assert_eq!(engine.followed(), [acme(), organisation("beta")]);
}

/// A beat renews its lease before a portion's first card, where the follow before it took long.
///
/// Scenario: an engine beats once, and claims lease 1; card 1 is due, and the follow of the log takes ten seconds.
///
/// Expected behavior:
/// - the lease is renewed once, after the read of the cards due and before the advance of card 1, and the beat answers no renewal that failed.
#[tokio::test(start_paused = true)]
async fn a_slow_follow_has_the_lease_renewed_before_the_first_card() {
    let engine = StandIn::new(&[Some(lease(1))], &[card(1)], None).following_takes(10);

    let beaten = beat(
        &engine,
        &mut None,
        &mut Calls::default(),
        &mut Rotation::default(),
    )
    .await;

    let (_, _, unrenewed) = held(beaten);
    assert_eq!(unrenewed, None);
    let number = lease(1).number;
    assert_eq!(
        engine.calls(),
        [
            Call::Hold(None),
            Call::Working,
            Call::Follow(number, LINES_A_BEAT),
            Call::Due(CARDS_A_BEAT),
            Call::Renew(number),
            Call::Advance(number, card(1)),
        ]
    );
}

/// The ten seconds after which a beat renews its lease are counted from before it asked for the lease, at the hold and at each renewal, and not from the answer: the lease may have begun as soon as it was asked for.
///
/// Scenario: an engine beats once, and claims lease 1; the hold and each renewal take four seconds; cards 1, 2 and 3 are due, and the advances of cards 1 and 2 take six seconds each.
///
/// Expected behavior:
/// - the lease is renewed before card 2, ten seconds after the hold was asked and six after it was answered; and before card 3, as long after the first renewal; the beat answers no renewal that failed.
#[tokio::test(start_paused = true)]
async fn a_renewal_is_due_ten_seconds_after_the_lease_was_asked_for_and_not_answered() {
    let due = [card(1), card(2), card(3)];
    let engine = StandIn::new(&[Some(lease(1))], &due, None)
        .asking_takes(4)
        .taking(card(1), 6)
        .taking(card(2), 6);

    let beaten = beat(
        &engine,
        &mut None,
        &mut Calls::default(),
        &mut Rotation::default(),
    )
    .await;

    let (_, _, unrenewed) = held(beaten);
    assert_eq!(unrenewed, None);
    let number = lease(1).number;
    assert_eq!(
        engine.calls()[4..],
        [
            Call::Advance(number, card(1)),
            Call::Renew(number),
            Call::Advance(number, card(2)),
            Call::Renew(number),
            Call::Advance(number, card(3)),
        ]
    );
}

/// A beat that cannot renew its lease ends there, whether the lease no longer stands or its renewal fails, and takes up no card and no organisation after it.
///
/// Scenario: an engine claims lease 1 and beats once; the advance of card 1, in `acme`, takes ten seconds, after which a renewal answers none, or the flow's store busy; for each, card 3 is due in `beta`, and `acme` either holds card 2 due after card 1, whose advance would panic, or no other card.
///
/// Expected behavior:
/// - the renewal, asked once, is the beat's last call, and `acme` is the one organisation followed;
/// - the beat answers card 1's advance alone, and why the lease was not renewed;
/// - the engine has no lease after the first, so that its next beat claims one, and still lease 1 after the second.
#[tokio::test(start_paused = true)]
async fn a_beat_that_cannot_renew_its_lease_takes_up_nothing_more() {
    let number = lease(1).number;
    let refusals = [
        (Ok(None), Unrenewed::Gone, None),
        (Err(BUSY), Unrenewed::Failed(BUSY), Some(number)),
    ];

    for (answer, why, after) in refusals {
        for due in [vec![card(1), card(2)], vec![card(1)]] {
            let engine =
                StandIn::among([(acme(), due.clone()), (organisation("beta"), vec![card(3)])])
                    .taking(card(1), 10)
                    .panicking_at(Part::Advance, card(2))
                    .renewing(answer.clone());
            let mut mine = None;

            let beaten = beat(
                &engine,
                &mut mine,
                &mut Calls::default(),
                &mut Rotation::default(),
            )
            .await;

            let (_, _, unrenewed) = held(beaten.clone());
            assert_eq!(
                advanced(beaten),
                [(acme(), vec![(card(1), Ok(Advanced::Retired))])],
                "{why:?} {due:?}"
            );
            let last = [Call::Advance(number, card(1)), Call::Renew(number)];
            assert!(engine.calls().ends_with(&last), "{:?}", engine.calls());
            assert_eq!(engine.followed(), [acme()], "{why:?} {due:?}");
            assert_eq!((unrenewed, mine), (Some(why.clone()), after), "{due:?}");
        }
    }
}

/// The loop tells a renewal that failed, as a failed beat, and tells nothing of a lease that no longer stood, since its next beat claims one or stands by.
///
/// Scenario: an engine that claims lease 1 loops for one beat; cards 1 and 2 are due, and the advance of card 1 takes ten seconds; the renewal after it finds the flow's store busy. Another such engine's renewal answers none.
///
/// Expected behavior:
/// - the first tells the failed beat, `flow_busy`, and nothing more; the second tells nothing.
#[tokio::test(start_paused = true)]
async fn the_loop_tells_a_renewal_that_failed_and_no_lease_that_is_gone() {
    for (answer, tells) in [(Err(BUSY), vec![Told::Failed(BUSY)]), (Ok(None), vec![])] {
        let engine = StandIn::new(&[Some(lease(1))], &[card(1), card(2)], None)
            .taking(card(1), 10)
            .renewing(answer);
        let mut told = Vec::new();

        run(&engine, &mut Ticking::always(), ready(()), |said| {
            told.push(said);
        })
        .await;

        assert_eq!(told, tells);
    }
    assert_eq!(BUSY.code(), "flow_busy");
}
