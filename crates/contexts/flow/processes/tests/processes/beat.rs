// SPDX-License-Identifier: Apache-2.0
//! One beat: its order, a failed advance among others, an advance that finds the lease another's, the lease kept by a beat that fails, and standing by.

use firstorder_flow_processes::{
    Beat, CARDS_A_BEAT, Calls, HandedOut, LINES_A_BEAT, Rotation, Worked, beat,
};
use flow_application::{Advanced, Failure, Following};

use crate::stand_in::{BUSY, Call, StandIn, Step, acme, card, lease, not_advanced, worked};

/// A beat holds the lease, then reads which organisations have work, then in the one that has follows the log, then reads the cards due, then advances each, in the order read, for the lease that it holds.
///
/// Scenario: an engine with no lease beats once; the hold claims lease 1, and one organisation has work, whose cards 1, 2 and 3 are due, in that order.
///
/// Expected behavior:
/// - the engine holds, reads which organisations have work, follows at most the beat's lines for lease 1, reads at most the beat's cards, and advances cards 1, 2 and 3 for lease 1, in that order;
/// - the beat answers lease 1 and, for that organisation, what the follow did, and each card with what its advance answered.
#[tokio::test]
async fn a_beat_holds_then_follows_then_advances_each_card_due_in_order() {
    let engine = StandIn::new(&[Some(lease(1))], &[card(1), card(2), card(3)], None);

    let beaten = beat(
        &engine,
        &mut None,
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
            Call::Advance(number, card(3)),
        ]
    );
    assert_eq!(
        beaten,
        Ok(Beat::Held {
            lease: lease(1),
            worked: vec![(
                acme(),
                Ok(Worked {
                    taken: vec![],
                    set_aside: None,
                    followed: Following::Followed {
                        lines: 0,
                        more: false,
                        unread: vec![],
                    },
                    advanced: vec![
                        (card(1), Ok(Advanced::Retired)),
                        (card(2), Ok(Advanced::Retired)),
                        (card(3), Ok(Advanced::Retired)),
                    ],
                    handed: HandedOut::To(vec![]),
                })
            )],
            unrenewed: None,
        })
    );
}

/// A failed advance does not stop the others: the beat advances every card due, and answers each failure with its card.
///
/// Scenario: an engine holding lease 1 beats once; cards 1, 2 and 3 are due, and the advance of card 2 fails.
///
/// Expected behavior:
/// - cards 1 and 3 are advanced, and card 2's failure is answered with it, between them, with what keeping it answered.
#[tokio::test]
async fn a_failed_advance_does_not_stop_the_others() {
    let engine = StandIn::new(
        &[Some(lease(1))],
        &[card(1), card(2), card(3)],
        Some(card(2)),
    );

    let beaten = beat(
        &engine,
        &mut Some(lease(1).number),
        &mut Calls::default(),
        &mut Rotation::default(),
    )
    .await;

    let advanced = worked(beaten).advanced;
    assert_eq!(
        advanced,
        [
            (card(1), Ok(Advanced::Retired)),
            (card(2), Err(not_advanced(Failure::NoSuchCard(card(2))))),
            (card(3), Ok(Advanced::Retired)),
        ]
    );
}

/// An advance that finds the lease another's ends the beat: no card after it is advanced.
///
/// Scenario: an engine holding lease 1 beats once; cards 1, 2 and 3 are due, and the advance of card 2 finds that another engine claimed the lease.
///
/// Expected behavior:
/// - cards 1 and 2 are advanced, card 2's answered as superseded, and card 3 is not.
#[tokio::test]
async fn an_advance_that_finds_the_lease_anothers_ends_the_beat() {
    let engine =
        StandIn::new(&[Some(lease(1))], &[card(1), card(2), card(3)], None).superseded_at(card(2));

    let beaten = beat(
        &engine,
        &mut Some(lease(1).number),
        &mut Calls::default(),
        &mut Rotation::default(),
    )
    .await;

    let advanced = worked(beaten).advanced;
    assert_eq!(
        advanced,
        [
            (card(1), Ok(Advanced::Retired)),
            (card(2), Ok(Advanced::Superseded)),
        ]
    );
}

/// A beat keeps the lease that its hold answered, though it fails after the hold, so that the next beat renews that lease and does not stand by against it.
///
/// Scenario: an engine with no lease beats twice; each hold claims or renews lease 1; the first beat's read of which organisations have work fails.
///
/// Expected behavior:
/// - the first beat fails, and keeps lease 1 as the engine's;
/// - the second beat's hold asks for lease 1.
#[tokio::test]
async fn a_beat_that_fails_after_its_hold_keeps_the_lease() {
    let engine = StandIn::new(&[Some(lease(1))], &[], None).failing_in(&[Some(Step::Working)]);
    let mut mine = None;

    let failed = beat(
        &engine,
        &mut mine,
        &mut Calls::default(),
        &mut Rotation::default(),
    )
    .await;
    let kept = mine;
    let _ = beat(
        &engine,
        &mut mine,
        &mut Calls::default(),
        &mut Rotation::default(),
    )
    .await;

    assert_eq!(failed, Err(BUSY));
    assert_eq!(kept, Some(lease(1).number));
    let holds: Vec<Call> = engine
        .calls()
        .into_iter()
        .filter(|call| call.is_hold())
        .collect();
    assert_eq!(holds, [Call::Hold(None), Call::Hold(Some(lease(1).number))]);
}

/// An engine whose hold finds another's lease standing stands by, and does nothing more in its beat.
///
/// Scenario: an engine that held lease 1 beats; its hold answers none, since another engine's lease stands; card 1 is due.
///
/// Expected behavior:
/// - the beat answers that the engine stands by;
/// - the hold, for lease 1, is the beat's one call: it reads no organisation, follows nothing and advances nothing.
#[tokio::test]
async fn an_engine_without_the_lease_stands_by_and_does_nothing_more() {
    let engine = StandIn::new(&[None], &[card(1)], None);

    let beaten = beat(
        &engine,
        &mut Some(lease(1).number),
        &mut Calls::default(),
        &mut Rotation::default(),
    )
    .await;

    assert_eq!(beaten, Ok(Beat::StandsBy));
    assert_eq!(engine.calls(), [Call::Hold(Some(lease(1).number))]);
}
