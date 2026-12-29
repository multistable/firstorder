// SPDX-License-Identifier: Apache-2.0
//! The policy in force as a taking reads it, before its unit and in no second connection, and an arrival whose card is on a board that this policy does not state, which is set aside at once.

use std::collections::VecDeque;
use std::sync::Mutex;

use board_ports::Store as _;
use board_ports::suite::{Twist, Twisted};
use flow_application::{Advanced, ArrivalNumber, LeaseNumber, Taking};
use flow_domain::Attempt;
use wire::access::Kind;
use wire::board::BoardId;
use wire::flow::{Loss, Occasion, SessionNumber, TurnNumber, TurnStarted};
use wire::log::Event;

use super::{attempt, claim, taken};
use crate::engine::advance::{elsewhere, unheld};
use crate::engine::{Both, card, creation, line};
use crate::policy::policy;

/// How many connections the store of the tests' database has: the driver's own number, which `firstorder-pg` keeps.
const CONNECTIONS: usize = 10;

impl Both {
    /// Makes the card `n` on the board `ot`, once a policy of [`elsewhere`] is kept, and starts its turn 1, whose attempt 1 is offered and claimed, by the lease `lease`. Two lines stand on it.
    async fn building_elsewhere(&self, lease: LeaseNumber, n: u32) {
        let ot: BoardId = "ot".parse().unwrap();
        let store = self.board(5);
        let unit = store.begin().await.unwrap();
        let (unit, number) = store.lock_board(unit, &ot).await.unwrap();
        let (unit, _) = store.lock(unit, card(n)).await.unwrap();
        let mut made = creation(n);
        if let Event::CardCreated(created) = &mut made.event {
            created.board = ot;
            created.number = number;
        }
        let (unit, _) = store.now(unit).await.unwrap();
        let (unit, _) = store.append(unit, &[made]).await.unwrap();
        store.finish(unit).await.unwrap();
        let started = Event::TurnStarted(TurnStarted {
            turn: TurnNumber::FIRST,
            session: SessionNumber::FIRST,
            kind: Kind::Investigate.into(),
            occasion: Occasion::First.into(),
        });
        self.written(8, &[line(card(n), started)]).await;
        self.claimed(9, lease, n, 1).await;
    }
}

/// Returns that the arrival `arrival` was set aside, since the policy in force states no board of the card `n`.
fn unjudged(arrival: u64, n: u32) -> Taking {
    Taking::Unjudged {
        arrival: ArrivalNumber::new(arrival).unwrap(),
        card: card(n),
    }
}

/// A claim on a card whose board the policy in force does not state is set aside at once, and holds back none: the next arrival, of a card whose board it states, is taken in the same beat.
///
/// Scenario: the attempt of the card 1, on the board `fo`, is claimed. A policy that states the board `ot` alone is kept, and the attempt of the card 2, on `ot`, is claimed. The claim of the card 1 is told, and then that of the card 2, and the engine beats once.
///
/// Expected behavior:
/// - the beat sets the arrival 1 aside, with its card, and takes the arrival 2; no taking failed;
/// - the claim is written on the card 2 alone, and the place is at 2;
/// - the inbox still holds the arrival 1, as one that was not taken;
/// - the beat's advance leaves the card 1 as unjudged.
#[tokio::test]
async fn a_claim_on_a_card_of_a_lost_board_is_set_aside_and_anothers_is_taken_in_the_same_beat() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 1).await;
    both.keep(&elsewhere()).await;
    both.building_elsewhere(lease, 2).await;
    both.arrived(1, 1).await;
    both.arrived(2, 1).await;

    let beaten = both.beaten(60).await;
    let claims = [both.claims(1).await, both.claims(2).await];
    let left = (both.next().await, both.last_taken().await);
    both.remove().await;

    let [(_, did)] = &beaten[..] else {
        panic!("one organisation has work: {beaten:?}")
    };
    assert_eq!(did.taken, [Ok(unjudged(1, 1)), Ok(taken(2))]);
    assert_eq!(did.set_aside, None);
    assert_eq!((claims, left), ([0, 1], (Some(1), 2)));
    let first = did.advanced.iter().find(|(made, _)| *made == card(1));
    assert_eq!(first, Some(&(card(1), Ok(Advanced::Unjudged))));
}

/// An arrival of each kind is set aside where the policy in force does not state its card's board, and leaves its card's log and its attempt as they were.
///
/// Scenario: the attempt of the card 1 is told to be claimed, that of the card 2 to have vanished, and that of the card 3 is returned, crashed. A policy that does not state their board is kept, and the engine takes four times.
///
/// Expected behavior:
/// - the first three takings set the arrivals 1, 2 and 3 aside, each with its card, and the fourth finds nothing;
/// - each card holds the four lines that it held, and its attempt is still kept, claimed;
/// - the inbox still holds the arrival 1, as one that was not taken, and the place is at 3.
#[tokio::test]
async fn an_arrival_of_each_kind_on_a_card_of_a_lost_board_is_set_aside() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 3).await;
    both.arrived(1, 1).await;
    both.goes(2, 1, Some(Loss::Vanished)).await;
    both.returned(3, 1, Loss::Crashed.into()).await;
    both.keep(&elsewhere()).await;

    let mut took = Vec::new();
    for seconds in 11..=14 {
        took.push(both.takes(seconds, lease).await.unwrap());
    }
    let mut stood = Vec::new();
    for n in 1..=3 {
        stood.push((both.entries(card(n)).await.len(), both.kept_of(n).await));
    }
    let left = (both.next().await, both.last_taken().await);
    both.remove().await;

    let aside = [1, 2, 3].map(|n| unjudged(n.into(), n));
    assert_eq!(took[..3], aside);
    assert_eq!(took[3..], [Taking::Nothing]);
    assert_eq!(stood, vec![(4, vec![(attempt(1), Attempt::Claimed)]); 3]);
    assert_eq!(left, (Some(1), 3));
}

/// A policy kept once between a taking's read of the one in force and its unit's has the taking read once more, and judge what it writes by the policy kept last.
///
/// Scenario: the attempt of a card is told to be claimed. The engine takes through the board's store twisted so that a second policy is kept right after its first read of the policy.
///
/// Expected behavior:
/// - the taking takes the arrival 1, and the claim's line carries the number of the second policy, 2.
#[tokio::test]
async fn a_policy_kept_between_the_takings_read_and_its_unit_judges_the_line() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 1).await;
    both.arrived(1, 1).await;
    let kept = Mutex::new(VecDeque::from([Some(unheld())]));
    let late = Twisted::new(both.board(11), Twist::KeptAfterThePolicy(kept));

    let took = both.takes_on(&late, lease).await;
    let lines = both.entries(card(1)).await;
    both.remove().await;

    assert_eq!(took, Ok(taken(1)));
    let claimed = lines.iter().find(|line| line.event == claim(1)).unwrap();
    assert_eq!(claimed.policy.get().get(), 2);
}

/// A taking that finds nothing in the inbox reads no policy, so that an organisation where nothing arrived costs one short look.
///
/// Scenario: nothing arrived. The engine takes through the board's store twisted so that a second policy is kept right after its first read of the policy; then a policy is kept.
///
/// Expected behavior:
/// - the taking finds nothing;
/// - the policy kept after it is the second, so the taking read none.
#[tokio::test]
async fn a_taking_that_finds_nothing_reads_no_policy() {
    let both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let kept = Mutex::new(VecDeque::from([Some(unheld())]));
    let late = Twisted::new(both.board(11), Twist::KeptAfterThePolicy(kept));

    let took = both.takes_on(&late, lease).await;
    let next = both.keep(&policy()).await;
    both.remove().await;

    assert_eq!(took, Ok(Taking::Nothing));
    assert_eq!(next.get().get(), 2);
}

/// A taking needs one connection of the store and no second: its unit never asks for another while it holds its first, which would leave as many takings at once as the store has connections each waiting for one.
///
/// Scenario: the attempt of a card is told to be claimed. Units of the test's own hold every connection of the store but one, and the engine takes.
///
/// Expected behavior:
/// - the taking takes the arrival 1, within the test's time, since it waits for no connection.
#[tokio::test]
async fn a_taking_needs_one_connection_of_the_store_and_no_second() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 1).await;
    both.arrived(1, 1).await;
    let board = both.board(11);
    let mut held = Vec::new();
    for _ in 1..CONNECTIONS {
        held.push(board.begin().await.unwrap());
    }

    let took = both.takes(11, lease).await;
    for unit in held {
        board.finish(unit).await.unwrap();
    }
    both.remove().await;

    assert_eq!(took, Ok(taken(1)));
}
