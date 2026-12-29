// SPDX-License-Identifier: Apache-2.0
//! What arrived, taken within a beat: in its order, before the log is followed and any card is advanced, at most so many, and only while the lease is the engine's; and what the loop tells of an arrival that is not taken.

use std::num::NonZeroU64;

use firstorder_flow_processes::{CARDS_A_BEAT, LINES_A_BEAT, NotTaken, Rotation, Told, beat, run};
use flow_application::{Following, Taken, Taking};

use crate::stand_in::{BUSY, Call, StandIn, acme, card, lease, worked};
use crate::ticking::Ticking;

/// Returns that the arrival `n` was taken.
fn taken(n: u64) -> Taking {
    Taking::Taken(number(n))
}

/// Returns the number of the arrival `n`.
fn number(n: u64) -> Taken {
    Taken::new(NonZeroU64::new(n).unwrap())
}

/// A beat takes an organisation's arrivals one by one until none is left, and only then follows its log and advances its cards.
///
/// Scenario: an engine beats once; one organisation has work, two arrivals and the card 1 due.
///
/// Expected behavior:
/// - the engine takes three times for its lease, then follows, then reads the cards due and advances the card 1;
/// - the beat answers the two arrivals taken.
#[tokio::test(start_paused = true)]
async fn a_beat_takes_what_arrived_before_it_follows_and_advances() {
    let nothing = Ok(Taking::Nothing);
    let engine = StandIn::new(&[Some(lease(1))], &[card(1)], None)
        .arrived(&[Ok(taken(1)), Ok(taken(2)), nothing], 0);

    let beaten = beat(&engine, &mut None, &mut None, &mut Rotation::default()).await;

    let holder = lease(1).number;
    assert_eq!(
        engine.calls(),
        [
            Call::Hold(None),
            Call::Working,
            Call::Take(holder),
            Call::Take(holder),
            Call::Take(holder),
            Call::Follow(holder, LINES_A_BEAT),
            Call::Due(CARDS_A_BEAT),
            Call::Advance(holder, card(1)),
        ]
    );
    assert_eq!(worked(beaten).taken, [Ok(taken(1)), Ok(taken(2))]);
}

/// An arrival that is not taken holds back the later ones, and nothing else: the beat follows the log and advances the card due.
///
/// Scenario: an engine beats once for each of four answers of its first taking: the store busy, an arrival of a kind not known, a card passed over, and a policy kept meanwhile; an arrival waits behind each, and the card 1 is due.
///
/// Expected behavior:
/// - each beat takes once, answers what that taking answered, and advances the card 1.
#[tokio::test(start_paused = true)]
async fn an_arrival_not_taken_holds_back_the_later_ones_alone() {
    for first in [
        Err(BUSY),
        Ok(Taking::Unknown(number(1))),
        Ok(Taking::PassedOver(card(1))),
        Ok(Taking::Overtaken),
    ] {
        let engine = StandIn::new(&[Some(lease(1))], &[card(1)], None)
            .arrived(&[first.clone(), Ok(taken(2))], 0);

        let beaten = beat(&engine, &mut None, &mut None, &mut Rotation::default()).await;

        let did = worked(beaten);
        assert_eq!(did.taken, [first]);
        assert_eq!(did.advanced.len(), 1);
    }
}

/// A taking that finds the lease another's ends the beat: nothing is followed, and no card advanced.
///
/// Scenario: an engine beats once; its first taking finds that another engine claimed the lease, and the card 1 is due.
///
/// Expected behavior:
/// - the taking is the beat's last call, and the beat answers the follow as superseded.
#[tokio::test(start_paused = true)]
async fn a_taking_that_finds_the_lease_anothers_ends_the_beat() {
    let engine = StandIn::new(&[Some(lease(1))], &[card(1)], None)
        .arrived(&[Ok(Taking::Superseded), Ok(taken(1))], 0);

    let beaten = beat(&engine, &mut None, &mut None, &mut Rotation::default()).await;

    assert_eq!(engine.calls().last(), Some(&Call::Take(lease(1).number)));
    let did = worked(beaten);
    assert_eq!(
        (did.followed, did.advanced),
        (Following::Superseded, vec![])
    );
}

/// A beat takes at most as many arrivals as it advances cards, and leaves the rest to the next, so that no inbox keeps the cards from their steps.
///
/// Scenario: an engine beats once; more arrivals wait than a beat takes, and the card 1 is due.
///
/// Expected behavior:
/// - the beat takes as many as [`CARDS_A_BEAT`], and advances the card 1.
#[tokio::test(start_paused = true)]
async fn a_beat_takes_no_more_arrivals_than_it_advances_cards() {
    let most = u64::from(CARDS_A_BEAT.get());
    let waiting: Vec<_> = (1..=most + 5).map(|n| Ok(taken(n))).collect();
    let engine = StandIn::new(&[Some(lease(1))], &[card(1)], None).arrived(&waiting, 0);

    let beaten = beat(&engine, &mut None, &mut None, &mut Rotation::default()).await;

    let did = worked(beaten);
    assert_eq!(
        did.taken,
        (1..=most).map(|n| Ok(taken(n))).collect::<Vec<_>>()
    );
    assert_eq!(did.advanced.len(), 1);
}

/// A beat renews its lease between two arrivals once it is due, and where it cannot, takes, follows and advances nothing more.
///
/// Scenario: an engine beats once, and claims lease 1; three arrivals wait, each of whose takings takes ten seconds, and the card 1 is due. Its renewal answers lease 1 each time, or none.
///
/// Expected behavior:
/// - while it is renewed, the lease is renewed before each taking after the first, and the card 1 is advanced;
/// - where it is not, the beat takes the first arrival alone, its last call is the renewal, and it answers no line followed and no card advanced.
#[tokio::test(start_paused = true)]
async fn a_beat_renews_its_lease_between_two_arrivals_or_takes_no_more() {
    let holder = lease(1).number;
    let (take, renew) = (Call::Take(holder), Call::Renew(holder));
    let whole = vec![
        take,
        renew,
        take,
        renew,
        take,
        renew,
        Call::Follow(holder, LINES_A_BEAT),
        Call::Due(CARDS_A_BEAT),
        Call::Advance(holder, card(1)),
    ];
    let ended = vec![take, renew];
    for (answer, calls, takes, advanced) in
        [(Ok(Some(lease(1))), whole, 3, 1), (Ok(None), ended, 1, 0)]
    {
        let engine = StandIn::new(&[Some(lease(1))], &[card(1)], None)
            .arrived(&[Ok(taken(1)), Ok(taken(2)), Ok(taken(3))], 10)
            .renewing(answer);

        let beaten = beat(&engine, &mut None, &mut None, &mut Rotation::default()).await;

        assert_eq!(engine.calls()[2..], calls);
        let did = worked(beaten);
        assert_eq!((did.taken.len(), did.advanced.len()), (takes, advanced));
    }
}

/// The loop tells each arrival that is not taken, for a failure or for a kind that is not known, once each beat that meets it, and none that is taken.
///
/// Scenario: an engine loops for three beats: the first takes an arrival and then meets the store busy, and the other two meet an arrival of a kind not known; no card is due.
///
/// Expected behavior:
/// - the loop tells the failure once, and the arrival 2 of a kind not known twice, each with its organisation, and nothing more.
#[tokio::test(start_paused = true)]
async fn the_loop_tells_each_arrival_not_taken_once_a_beat() {
    let unknown = Ok(Taking::Unknown(number(2)));
    let engine = StandIn::new(&[Some(lease(1))], &[], None)
        .arrived(&[Ok(taken(1)), Err(BUSY), unknown.clone(), unknown], 0);
    let mut ticks = Ticking::only(3);
    let stop = ticks.stop();
    let mut told = Vec::new();

    run(&engine, &mut ticks, stop, |said| told.push(said)).await;

    let not_known = Told::NotTaken {
        organisation: acme(),
        why: NotTaken::UnknownKind(number(2)),
    };
    let failed = Told::NotTaken {
        organisation: acme(),
        why: NotTaken::Failed(BUSY),
    };
    assert_eq!(told, [failed, not_known.clone(), not_known]);
}
