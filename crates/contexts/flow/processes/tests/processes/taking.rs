// SPDX-License-Identifier: Apache-2.0
//! What arrived, taken within a beat: in its order, before the log is followed and any card is advanced, at most so many, and only while the lease is the engine's; and what the loop keeps and tells of an arrival that is not taken, and of a delivery that is taken and brings nothing forward.

use std::num::NonZeroU64;

use firstorder_flow_processes::{
    CARDS_A_BEAT, Calls, FailedTaking, LINES_A_BEAT, NotTaken, Rotation, Told, beat, run,
};
use flow_application::{ArrivalNumber, Dropped, Failure, Following, Taken, Taking};

use crate::stand_in::{BUSY, Call, StandIn, Step, acme, card, lease, worked};
use crate::ticking::Ticking;

/// Returns that the arrival `n` was taken.
fn taken(n: u64) -> Taking {
    Taking::Taken(Taken::new(NonZeroU64::new(n).unwrap()))
}

/// Returns the number of the arrival `n`.
fn number(n: u64) -> ArrivalNumber {
    ArrivalNumber::new(n).unwrap()
}

/// Returns that a taking failed for `failure`, and that no keeping of it failed.
fn failed(failure: Failure) -> FailedTaking {
    FailedTaking {
        failure,
        unkept: None,
    }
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

    let beaten = beat(
        &engine,
        &mut None,
        &mut Calls::default(),
        &mut Rotation::default(),
    )
    .await;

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
/// Scenario: an engine beats once for each of five answers of its first taking: the store busy, an arrival of a kind not known, one whose card holds a newer program's line, a card passed over, and a policy kept meanwhile; an arrival waits behind each, and the card 1 is due.
///
/// Expected behavior:
/// - each beat takes once, answers what that taking answered, and advances the card 1.
#[tokio::test(start_paused = true)]
async fn an_arrival_not_taken_holds_back_the_later_ones_alone() {
    for first in [
        Err(BUSY),
        Ok(Taking::Unknown(number(1))),
        Ok(Taking::Newer(number(1))),
        Ok(Taking::PassedOver(card(1))),
        Ok(Taking::Overtaken),
    ] {
        let engine = StandIn::new(&[Some(lease(1))], &[card(1)], None)
            .arrived(&[first.clone(), Ok(taken(2))], 0);

        let beaten = beat(
            &engine,
            &mut None,
            &mut Calls::default(),
            &mut Rotation::default(),
        )
        .await;

        let did = worked(beaten);
        assert_eq!(did.taken, [first.map_err(failed)]);
        assert_eq!(did.advanced.len(), 1);
    }
}

/// A taking that panics is a failed taking, and ends neither its beat nor the loop: the log is followed and the card that is due is advanced, in that beat and in the next.
///
/// Scenario: an engine holding lease 1 loops for two beats, with the card 1 due; its taking panics in each.
///
/// Expected behavior:
/// - in each beat, the engine takes once, keeps that the taking failed, follows the log and advances the card 1;
/// - the loop tells the failed taking, `panicked`, with its organisation, once a beat, and nothing more.
#[tokio::test(start_paused = true)]
async fn a_taking_that_panics_is_a_failed_taking_and_ends_neither_its_beat_nor_the_loop() {
    let engine = StandIn::new(&[Some(lease(1))], &[card(1)], None).panicking_as_it_takes();
    let mut ticks = Ticking::only(2);
    let stop = ticks.stop();
    let mut told = Vec::new();

    run(&engine, &mut ticks, stop, |said| told.push(said)).await;

    let holder = lease(1).number;
    let each = [
        Call::Take(holder),
        Call::Untaken(holder),
        Call::Follow(holder, LINES_A_BEAT),
        Call::Due(CARDS_A_BEAT),
        Call::Advance(holder, card(1)),
    ];
    let within = engine.calls_within().into_iter().map(|(_, call)| call);
    assert_eq!(within.collect::<Vec<_>>(), [each, each].concat());
    let panicked = Told::NotTaken {
        organisation: acme(),
        why: NotTaken::Failed(failed(Failure::Panicked)),
    };
    assert_eq!(told, [panicked.clone(), panicked]);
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

    let beaten = beat(
        &engine,
        &mut None,
        &mut Calls::default(),
        &mut Rotation::default(),
    )
    .await;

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

    let beaten = beat(
        &engine,
        &mut None,
        &mut Calls::default(),
        &mut Rotation::default(),
    )
    .await;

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

        let beaten = beat(
            &engine,
            &mut None,
            &mut Calls::default(),
            &mut Rotation::default(),
        )
        .await;

        assert_eq!(engine.calls()[2..], calls);
        let did = worked(beaten);
        assert_eq!((did.taken.len(), did.advanced.len()), (takes, advanced));
    }
}

/// What was taken and dropped, what was not taken, and what was set aside, is told though the follow, or the read of the cards due, then fails and ends the organisation's portion: that failure is told too, after them.
///
/// Scenario: an engine loops for two beats. In the first it takes a delivery that names no pull and meets the arrival 2, of a kind not known, and its follow fails; in the second its taking fails, `no_such_card`, which sets the arrival 2 aside, and its read of the cards due fails.
///
/// Expected behavior:
/// - the loop tells one delivery that names no pull, the arrival 2 of a kind not known and then the failed portion, and in the second beat the failed taking, the arrival 2 set aside and then the failed portion, each with its organisation, and nothing more.
#[tokio::test(start_paused = true)]
async fn an_arrival_not_taken_is_told_though_its_organisations_portion_then_fails() {
    let missing = Failure::NoSuchCard(card(9));
    let takings = [
        Ok(Taking::Dropped(Dropped::NoPull)),
        Ok(Taking::Unknown(number(2))),
        Err(missing.clone()),
    ];
    let engine = StandIn::new(&[Some(lease(1))], &[card(1)], None)
        .arrived(&takings, 0)
        .untaken(Ok(Some(number(2))))
        .failing_in(&[Some(Step::Follow), Some(Step::Due)]);
    let mut ticks = Ticking::only(2);
    let stop = ticks.stop();
    let mut told = Vec::new();

    run(&engine, &mut ticks, stop, |said| told.push(said)).await;

    let not_taken = |why| Told::NotTaken {
        organisation: acme(),
        why,
    };
    let not_worked = Told::NotWorked {
        organisation: acme(),
        failure: BUSY,
    };
    let aside = Told::SetAside {
        organisation: acme(),
        arrival: number(2),
    };
    let dropped = Told::NoPull {
        organisation: acme(),
        count: 1,
    };
    assert_eq!(
        told,
        [
            dropped,
            not_taken(NotTaken::UnknownKind(number(2))),
            not_worked.clone(),
            not_taken(NotTaken::Failed(failed(missing))),
            aside,
            not_worked,
        ]
    );
}

/// The loop tells each arrival that is not taken, for a failure, for a kind that is not known or for a newer program's line on its card, once each beat that meets it, and none that is taken.
///
/// Scenario: an engine loops for five beats: the first takes an arrival and then meets the store busy, the next two meet an arrival of a kind not known, and the last two one whose card holds a newer program's line; no card is due.
///
/// Expected behavior:
/// - the loop tells the failure once, the arrival 2 of a kind not known twice, and the arrival 2 whose card holds a newer line twice, each with its organisation, and nothing more.
#[tokio::test(start_paused = true)]
async fn the_loop_tells_each_arrival_not_taken_once_a_beat() {
    let unknown = Ok(Taking::Unknown(number(2)));
    let newer = Ok(Taking::Newer(number(2)));
    let takings = [
        Ok(taken(1)),
        Err(BUSY),
        unknown.clone(),
        unknown,
        newer.clone(),
        newer,
    ];
    let engine = StandIn::new(&[Some(lease(1))], &[], None).arrived(&takings, 0);
    let mut ticks = Ticking::only(5);
    let stop = ticks.stop();
    let mut told = Vec::new();

    run(&engine, &mut ticks, stop, |said| told.push(said)).await;

    let expected = [
        NotTaken::Failed(failed(BUSY)),
        NotTaken::UnknownKind(number(2)),
        NotTaken::UnknownKind(number(2)),
        NotTaken::NewerLine(number(2)),
        NotTaken::NewerLine(number(2)),
    ];
    assert_eq!(
        told,
        expected.map(|why| Told::NotTaken {
            organisation: acme(),
            why
        })
    );
}

/// A taking that failed for what no later try mends by itself is kept, once a beat, before the log is followed; one whose failure may pass, and an arrival that is not taken for another reason, are not; and what is behind waits for the next beat, though the arrival was set aside.
///
/// Scenario: an engine beats once for each of six answers of its first taking: the arrival's card not held, the store busy, an arrival of a kind not known, one whose card holds a newer program's line, a card passed over, and a policy kept meanwhile; an arrival waits behind each. Keeping a failure answers that the arrival 1 is set aside.
///
/// Expected behavior:
/// - after the first answer the engine keeps the failure, for its lease, and the beat answers the arrival 1 as set aside;
/// - after each other it keeps none, and none is set aside;
/// - each beat takes once, and then follows the log.
#[tokio::test(start_paused = true)]
async fn a_taking_that_no_later_try_mends_is_kept_once_a_beat() {
    let holder = lease(1).number;
    let (take, follow) = (Call::Take(holder), Call::Follow(holder, LINES_A_BEAT));
    let kept = (vec![take, Call::Untaken(holder), follow], Some(number(1)));
    let not_kept = (vec![take, follow], None);
    for (first, (calls, aside)) in [
        (Err(Failure::NoSuchCard(card(1))), kept),
        (Err(BUSY), not_kept.clone()),
        (Ok(Taking::Unknown(number(1))), not_kept.clone()),
        (Ok(Taking::Newer(number(1))), not_kept.clone()),
        (Ok(Taking::PassedOver(card(1))), not_kept.clone()),
        (Ok(Taking::Overtaken), not_kept),
    ] {
        let engine = StandIn::new(&[Some(lease(1))], &[], None)
            .arrived(&[first, Ok(taken(2))], 0)
            .untaken(Ok(Some(number(1))));

        let beaten = beat(
            &engine,
            &mut None,
            &mut Calls::default(),
            &mut Rotation::default(),
        )
        .await;

        assert_eq!(engine.calls()[2..2 + calls.len()], calls);
        assert_eq!(worked(beaten).set_aside, aside);
    }
}

/// The loop tells an arrival that is set aside, after the failure that set it aside; and a taking's failure that was not kept once, with why it was not.
///
/// Scenario: an engine loops for one beat, whose taking finds that the arrival's card is not held; once where keeping that answers that the arrival 1 is set aside, and once where it answers that the store was busy.
///
/// Expected behavior:
/// - where the arrival is set aside, the loop tells the taking's failure alone, and then that the arrival 1 was set aside, each with its organisation;
/// - where the failure was not kept, it tells one failed taking, with its organisation, the taking's failure and the store's;
/// - it tells nothing more.
#[tokio::test(start_paused = true)]
async fn the_loop_tells_an_arrival_set_aside_or_that_its_failure_was_not_kept() {
    let missing = Failure::NoSuchCard(card(1));
    let not_taken = |unkept| Told::NotTaken {
        organisation: acme(),
        why: NotTaken::Failed(FailedTaking {
            failure: missing.clone(),
            unkept,
        }),
    };
    let aside = Told::SetAside {
        organisation: acme(),
        arrival: number(1),
    };
    for (kept, tells) in [
        (Ok(Some(number(1))), vec![not_taken(None), aside]),
        (Err(BUSY), vec![not_taken(Some(BUSY))]),
    ] {
        let engine = StandIn::new(&[Some(lease(1))], &[], None)
            .arrived(&[Err(missing.clone())], 0)
            .untaken(kept);
        let mut ticks = Ticking::only(1);
        let stop = ticks.stop();
        let mut told = Vec::new();

        run(&engine, &mut ticks, stop, |said| told.push(said)).await;

        assert_eq!(told, tells);
    }
}

/// A delivery that is dropped holds back no later arrival, and the loop tells how many were in each beat that took one, by why each was, after which it goes on to what was not taken: one count of those that name no pull, and one of those whose bodies could not be read, with each event's name and field at fault once.
///
/// Scenario: an engine loops for three beats. The first takes a delivery that names no pull, an arrival, another delivery that names no pull, four that could not be read, two of the event `push` for its `ref`, one of the same for its `after` and one of the event `issues` for no field, and then meets the store busy. The second takes an arrival alone, and the third one delivery that names no pull. No card is due.
///
/// Expected behavior:
/// - of the first beat, the loop tells two deliveries that name no pull, then four that could not be read, by `issues` alone and `push` with each of its two fields, and then the failed taking;
/// - of the second it tells nothing, and of the third one delivery that names no pull, and nothing of one that could not be read; each with the organisation, and nothing more.
#[tokio::test(start_paused = true)]
async fn the_loop_counts_the_deliveries_dropped_once_a_beat_and_by_why() {
    let no_pull = || Ok(Taking::Dropped(Dropped::NoPull));
    let unreadable = |event: &str, field| {
        let event = event.parse().unwrap();
        Ok(Taking::Dropped(Dropped::Unreadable { event, field }))
    };
    let nothing = || Ok(Taking::Nothing);
    let takings = [
        no_pull(),
        Ok(taken(2)),
        no_pull(),
        unreadable("push", Some("ref")),
        unreadable("issues", None),
        unreadable("push", Some("after")),
        unreadable("push", Some("ref")),
        Err(BUSY),
        Ok(taken(7)),
        nothing(),
        no_pull(),
        nothing(),
    ];
    let engine = StandIn::new(&[Some(lease(1))], &[], None).arrived(&takings, 0);
    let mut ticks = Ticking::only(3);
    let stop = ticks.stop();
    let mut told = Vec::new();

    run(&engine, &mut ticks, stop, |said| told.push(said)).await;

    let counted = |count| Told::NoPull {
        organisation: acme(),
        count,
    };
    let unread = Told::UnreadableDeliveries {
        organisation: acme(),
        count: 4,
        deliveries: [
            ("issues", None),
            ("push", Some("after")),
            ("push", Some("ref")),
        ]
        .map(|(event, field)| (event.parse().unwrap(), field))
        .into(),
    };
    let busy = Told::NotTaken {
        organisation: acme(),
        why: NotTaken::Failed(failed(BUSY)),
    };
    assert_eq!(told, [counted(2), unread, busy, counted(1)]);
}
