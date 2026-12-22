// SPDX-License-Identifier: Apache-2.0
//! The loop: what it tells across beats, and its stop.

use std::future::poll_fn;
use std::task::Poll;
use std::time::Duration;

use firstorder_flow_processes::{Told, run};
use flow_application::Failure;

use crate::stand_in::{Call, StandIn, card, lease};

/// The loop tells once that it stands by, however many beats it does, once that it holds the lease when it takes it, and each failed advance each time; each beat holds the lease that the last one held.
///
/// Scenario: an engine loops with no wait between beats; its holds answer none twice, then lease 2 ever after; card 1 is due, and its advance fails; the loop is stopped after its fourth beat.
///
/// Expected behavior:
/// - the loop tells that it stands by, then that it holds lease 2, then the failed advance of card 1 twice, once a beat that holds;
/// - its holds ask for no lease three times, then for lease 2.
#[tokio::test]
async fn the_loop_tells_once_that_it_stands_by_and_once_that_it_holds() {
    let engine = StandIn::new(&[None, None, Some(lease(2))], &[card(1)], Some(card(1)));
    let stop = poll_fn(|_| {
        if engine.beats() >= 4 {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    });
    let mut told = Vec::new();

    run(&engine, Duration::ZERO, stop, |said| told.push(said)).await;

    let not_advanced = Told::NotAdvanced {
        card: card(1),
        failure: Failure::NoSuchCard(card(1)),
    };
    assert_eq!(
        told,
        [
            Told::StandsBy,
            Told::Holds(lease(2).number),
            not_advanced.clone(),
            not_advanced,
        ]
    );
    let holds: Vec<Call> = engine
        .calls()
        .into_iter()
        .filter(|call| matches!(call, Call::Hold(_)))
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

/// A stop ends the loop after its beat in flight: the beat advances every card due, and no beat begins after it.
///
/// Scenario: an engine holding lease 1 loops with no wait between beats; cards 1, 2 and 3 are due; the stop comes as soon as the first card is advanced.
///
/// Expected behavior:
/// - the loop ends having begun one beat, in which it advanced all three cards.
#[tokio::test]
async fn a_stop_ends_the_loop_after_its_beat_in_flight() {
    let engine = StandIn::new(&[Some(lease(1))], &[card(1), card(2), card(3)], None);
    let stop = poll_fn(|_| {
        if engine
            .calls()
            .iter()
            .any(|call| matches!(call, Call::Advance(_, _)))
        {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    });

    run(&engine, Duration::ZERO, stop, |_| {}).await;

    let advanced: Vec<Call> = engine
        .calls()
        .into_iter()
        .filter(|call| matches!(call, Call::Advance(_, _)))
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
