// SPDX-License-Identifier: Apache-2.0
//! What the engine keeps of a card whose step fails: since when it has, and when it is tried again, so that cards that always fail hold back no other.

use board_ports::Store as _;
use flow_application::{Failing, Failure, LeaseNumber, Store as _, keep_failure};
use flow_processes::{Calls, Rotation, beat};
use landing_application::testing::Scripted;
use wire::Time;
use wire::board::CardId;
use wire::flow::{Ending, Loss};

use super::left_investigation;
use crate::engine::arrivals::kinds::end;
use crate::engine::arrivals::taken;
use crate::engine::{Both, at, card, each, line};

impl Both {
    /// Keeps, for the lease numbered `lease`, in a unit at `seconds`, that the step of `card` failed.
    pub(in crate::engine) async fn failed(
        &self,
        seconds: u32,
        lease: LeaseNumber,
        card: CardId,
    ) -> Failing {
        keep_failure(&self.board(seconds), &self.flow(), lease, card)
            .await
            .unwrap()
    }

    /// Returns since when `card` has failed and when it is next due, as a unit fenced for the lease numbered `lease` reads them.
    pub(in crate::engine) async fn failing(
        &self,
        lease: LeaseNumber,
        card: CardId,
    ) -> (Option<Time>, Option<Time>) {
        let flow = self.flow();
        let unit = self.board(0).begin().await.unwrap();
        let unit = flow.fence(unit, lease).await.unwrap();
        let (unit, since) = flow.failing_since(unit, card).await.unwrap();
        let (_, due) = flow.due_at(unit, card).await.unwrap();
        (since, due)
    }
}

/// Cards that always fail hold back no other for good: as many of them as a beat has cards, each due before a card that does not fail, take one beat, and the next advances that card.
///
/// Scenario: an engine claims a lease at 0 s; 50 cards that the board does not hold are kept due at 1 s, and a card is created at 5 s. The engine beats at 10 s and at 11 s.
///
/// Expected behavior:
/// - the first beat advances none of the 50 cards, which it takes in order: each fails, since the board holds no such card, and has failed since 10 s; the created card is due, and waits;
/// - the second beat advances the created card alone.
#[tokio::test]
async fn fifty_cards_that_always_fail_hold_back_no_other_past_the_second_beat() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let created = both.created(5, 1).await;
    let failing: Vec<CardId> = (101..=150).map(card).collect();
    let (board, flow) = (both.board(1), both.flow());
    let unit = board.begin().await.unwrap();
    let mut unit = flow.fence(unit, lease).await.unwrap();
    for each in &failing {
        unit = flow.keep_due(unit, *each, Some(at(1))).await.unwrap();
    }
    board.finish(unit).await.unwrap();

    let (mut mine, mut calls, mut rotation) = (Some(lease), Calls::default(), Rotation::default());
    let mut beats = Vec::new();
    for seconds in [10, 11] {
        let engine = both.engine(seconds, &Scripted::default());
        let beaten = beat(&engine, &mut mine, &mut calls, &mut rotation).await;
        let [(_, worked)] = <[_; 1]>::try_from(each(beaten)).unwrap();
        beats.push(worked.advanced);
    }
    both.remove().await;

    let first: Vec<_> = beats[0]
        .iter()
        .map(|(card, answer)| {
            let why = answer.as_ref().unwrap_err();
            (*card, why.failure.clone(), why.kept.clone())
        })
        .collect();
    let expected: Vec<_> = failing
        .into_iter()
        .map(|card| (card, Failure::NoSuchCard(card), Ok(Failing::Since(at(10)))))
        .collect();
    assert_eq!(first, expected);
    assert_eq!(beats[1], [(created[0], Ok(left_investigation()))]);
}

/// A card that fails again keeps the time since when it has failed, and is due again after as long as it has, no sooner than 10 seconds and no later than 15 minutes.
///
/// Scenario: an engine claims a lease at 0 s, and keeps that a card failed at 100 s, 101 s, 160 s and 1 300 s, 20 minutes after the first.
///
/// Expected behavior:
/// - each answers that the card has failed since 100 s, which is what is kept;
/// - the card is due 10 s after the first and the second, a minute after the third, and 15 minutes after the last.
#[tokio::test]
async fn a_card_that_fails_again_keeps_its_first_time_and_waits_as_long_as_it_has_failed() {
    let both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;

    let mut kept = Vec::new();
    for seconds in [100, 101, 160, 1_300] {
        let answered = both.failed(seconds, lease, card(1)).await;
        kept.push((answered, both.failing(lease, card(1)).await));
    }
    both.remove().await;

    let expected = [110, 111, 220, 2_200].map(|due| {
        let since = at(100);
        (Failing::Since(since), (Some(since), Some(at(due))))
    });
    assert_eq!(kept, expected);
}

/// An advance that succeeds clears since when the card has failed, so that a later failure counts from its own time.
///
/// Scenario: an engine claims a lease at 0 s, and a card is created at 5 s. The engine keeps that the card failed at 10 s, advances it at 20 s, and keeps that it failed at 600 s.
///
/// Expected behavior:
/// - the card has failed since 10 s, and since no time once it is advanced;
/// - at 600 s it has failed since then, and is due 10 s later.
#[tokio::test]
async fn an_advance_that_succeeds_clears_since_when_the_card_failed() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let created = both.created(5, 1).await[0];

    both.failed(10, lease, created).await;
    let (failing, _) = both.failing(lease, created).await;
    let advanced = both.advanced(20, lease, created).await;
    let (cleared, _) = both.failing(lease, created).await;
    both.failed(600, lease, created).await;
    let again = both.failing(lease, created).await;
    both.remove().await;

    assert_eq!(failing, Some(at(10)));
    assert_eq!(advanced, left_investigation());
    assert_eq!(cleared, None);
    assert_eq!(again, (Some(at(600)), Some(at(610))));
}

/// A failing card whose ended turn's attempt goes, which writes no line, is made due as a line makes it due, and has still failed since its first failure: a failure after that waits as long as the card has failed.
///
/// Scenario: the turns of two cards, each with its attempt claimed, end past their limit at 10 s. The engine keeps that both cards failed at 100 s, and the first again at 600 s. The attempt of each is told to have vanished, and the engine takes the two at 700 s; it then keeps that the first card failed at 701 s.
///
/// Expected behavior:
/// - both arrivals are taken;
/// - both cards have failed since 100 s, as before: the first, which was due at 1 100 s, is due at 700 s, and the second at 110 s, since it was due sooner;
/// - after the failure at 701 s, the first has failed since 100 s, and is due at 1 302 s, as long after it as it has failed.
#[tokio::test]
async fn a_failing_card_whose_ended_turns_attempt_goes_has_failed_since_its_first_failure() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 2).await;
    for n in [1, 2] {
        let ended = end(1, Ending::OverDeadline);
        both.written(10, &[line(card(n), ended)]).await;
        both.failed(100, lease, card(n)).await;
        both.goes(n, 1, Some(Loss::Vanished)).await;
    }
    both.failed(600, lease, card(1)).await;
    let before = both.failing(lease, card(1)).await;

    let first = both.takes(700, lease).await;
    let second = both.takes(700, lease).await;
    let after = [
        both.failing(lease, card(1)).await,
        both.failing(lease, card(2)).await,
    ];
    both.failed(701, lease, card(1)).await;
    let again = both.failing(lease, card(1)).await;
    both.remove().await;

    let failing = |due| (Some(at(100)), Some(at(due)));
    assert_eq!((first, second), (Ok(taken(1)), Ok(taken(2))));
    assert_eq!(before, failing(1_100));
    assert_eq!(after, [failing(700), failing(110)]);
    assert_eq!(again, failing(1_302));
}

/// An engine whose lease another claimed keeps no failure: the answer says so, and the card stays due, and failing since, as it was.
///
/// Scenario: an engine claims a lease at 0 s, and keeps that a card failed at 10 s; another engine claims a lease at 50 s; the first keeps that the card failed, and that a card of which nothing was kept did, at 60 s.
///
/// Expected behavior:
/// - both of the last answer that the engine was superseded;
/// - the first card has failed since 10 s and is due at 20 s; the second has failed since no time, and is due at none.
#[tokio::test]
async fn a_superseded_engine_keeps_no_failure() {
    let both = Both::create().await;
    let first = both.hold(0, None).await.unwrap().number;
    both.failed(10, first, card(1)).await;
    let other = both.hold(50, None).await.unwrap().number;

    let superseded = [
        both.failed(60, first, card(1)).await,
        both.failed(60, first, card(2)).await,
    ];
    let kept = [
        both.failing(other, card(1)).await,
        both.failing(other, card(2)).await,
    ];
    both.remove().await;

    assert_eq!(superseded, [Failing::Superseded; 2]);
    assert_eq!(kept, [(Some(at(10)), Some(at(20))), (None, None)]);
}
