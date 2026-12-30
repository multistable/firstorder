// SPDX-License-Identifier: Apache-2.0
//! The policy in force as a taking reads it, before its unit and in no second connection, and the arrivals of a card on a board that this policy does not state, which are taken as any others, though the card makes no move.

use std::collections::VecDeque;
use std::num::NonZeroU32;
use std::sync::Mutex;

use access_infrastructure::PostgresStore as AccessStore;
use board_infrastructure::PostgresStore as BoardStore;
use board_infrastructure::testing::bound_to;
use board_ports::suite::{Twist, Twisted};
use board_ports::{Arrival, ArrivalKind, Inbox as _, Store as _};
use flow_application::{Advanced, EngineParts, Taking, Turned, hold_lease, take_once};
use flow_domain::Attempt;
use flow_infrastructure::{
    PostgresAttempts, PostgresCell as FlowCell, PostgresEffects, PostgresStore as FlowStore,
};
use landing_application::Landing;
use landing_application::testing::{Scripted, pull};
use landing_domain::Said;
use pg::TestDatabase;
use wire::board::{CardMoved, Grounds, Role, Why};
use wire::flow::{Ending, Loss};
use wire::landing::{Account, DeliveryArrival};
use wire::log::Event;

use super::ended::{heard, over};
use super::kinds::loss;
use super::{attempt, claim, claimed_body, reference, started, taken};
use crate::engine::advance::{accepted, elsewhere, platform, unheld};
use crate::engine::claims::begun;
use crate::engine::offers::EngineKey;
use crate::engine::{Both, card, creation, fo, line, micros, offered, order};
use crate::policy::policy;

impl Both {
    /// Returns what was written on the card `n` past the four lines that [`Both::building`] leaves on it: each line's event, with the number of the policy that it was written under.
    async fn since_built(&self, n: u32) -> Vec<(Event, u32)> {
        let entries = self.entries(card(n)).await.into_iter().skip(4);
        entries
            .map(|entry| (entry.event, entry.policy.get().get()))
            .collect()
    }
}

/// An arrival of each kind on a card whose board the policy in force does not state is taken: its line is written, by that policy, the card makes no move, and the row of an attempt that is gone is dropped.
///
/// Scenario: the attempt of the card 1 is told to be claimed, that of the card 2 to have vanished, and that of the card 3 is returned, crashed; that of the card 4 is told to have been heard to run, and that of the card 5 to have ended, failed. A second policy, which does not state their board, is kept, and the engine takes six times.
///
/// Expected behavior:
/// - the first five takings take the arrivals 1 to 5, and the sixth finds nothing;
/// - each card gains its one line, under the policy 2: the claim, the loss as vanished, the loss as crashed, the start and the turn's end as failed;
/// - the attempts of the cards 1 and 4 are still kept, claimed, and the three others' are not;
/// - the inbox holds none that was not taken, and the place is at 5.
#[tokio::test]
async fn an_arrival_of_each_kind_on_a_card_of_a_lost_board_is_taken_and_a_gone_attempts_row_is_dropped()
 {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 5).await;
    both.arrived(1, 1).await;
    both.goes(2, 1, Some(Loss::Vanished)).await;
    both.returned(3, 1, Loss::Crashed.into()).await;
    both.starts(4, 1).await;
    both.ends(5, 1, Ending::Failed).await;
    both.keep(&elsewhere()).await;

    let mut took = Vec::new();
    for seconds in 11..=16 {
        took.push(both.takes(seconds, lease).await.unwrap());
    }
    let (mut wrote, mut kept) = (Vec::new(), Vec::new());
    for n in 1..=5 {
        wrote.push(both.since_built(n).await);
        kept.push(both.kept_of(n).await);
    }
    let left = (both.next().await, both.last_taken().await);
    both.remove().await;

    let each = [taken(1), taken(2), taken(3), taken(4), taken(5)];
    assert_eq!(took, [each.as_slice(), &[Taking::Nothing]].concat());
    let lines = [
        claim(1),
        loss(1, Loss::Vanished),
        loss(1, Loss::Crashed),
        heard(1),
        over(1, Ending::Failed, 50, None),
    ];
    assert_eq!(wrote, lines.map(|event| vec![(event, 2)]));
    let claimed = vec![(attempt(1), Attempt::Claimed)];
    assert_eq!(kept, [claimed.clone(), vec![], vec![], claimed, vec![]]);
    assert_eq!(left, (None, 5));
}

/// A claim and a loss of one attempt, both told while the policy in force does not state the card's board, are taken in one beat and write both lines; the lines make the card due, and it is left due at no time, so that no later beat works for it.
///
/// Scenario: the attempt of a card is told to be claimed, and then to have vanished. A second policy, which does not state the card's board, is kept, and the engine beats twice.
///
/// Expected behavior:
/// - the first beat takes the arrivals 1 and 2, sets none aside, and leaves the card as unjudged;
/// - the card gains the claim and then the loss, and no move, and no attempt of it is kept;
/// - the card is due at no time after, and the second beat finds no organisation that has work.
#[tokio::test]
async fn a_claim_and_a_loss_told_on_a_lost_board_write_both_lines_and_leave_the_card_due_at_no_time()
 {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 1).await;
    both.arrived(1, 1).await;
    both.goes(1, 1, Some(Loss::Vanished)).await;
    both.keep(&elsewhere()).await;

    let beaten = both.beaten(60).await;
    let (wrote, kept) = (both.since_built(1).await, both.kept_of(1).await);
    let due = both.due(1_000).await;
    let again = both.beaten(120).await;
    both.remove().await;

    let [(_, did)] = &beaten[..] else {
        panic!("one organisation has work: {beaten:?}")
    };
    assert_eq!(did.taken, [Ok(taken(1)), Ok(taken(2))]);
    assert_eq!(did.set_aside, None);
    assert_eq!(did.advanced, [(card(1), Ok(Advanced::Unjudged))]);
    assert_eq!(wrote, [(claim(1), 2), (loss(1, Loss::Vanished), 2)]);
    assert_eq!((kept, due, again), (vec![], vec![], vec![]));
}

/// The slot of an attempt that is gone while the policy in force does not state its card's board is free once the engine took that it is gone: the pool's next claim is handed another card's attempt.
///
/// Scenario: a pool of 1 slot holds the attempt of the card 1, and that of the card 2 is offered to it. A policy that does not state their board is kept. The pool claims, naming the card 1's attempt, and then naming none, which tells that it is gone; the engine takes; and the pool claims, naming none.
///
/// Expected behavior:
/// - the first two claims are handed nothing;
/// - the engine takes the arrival 1, and the card 1's loss is written, vanished;
/// - the last claim is handed the attempt of the card 2.
#[tokio::test]
async fn the_slot_of_an_attempt_gone_on_a_lost_board_is_free_at_its_pools_next_claim() {
    let (mut both, lease) = begun(1).await;
    both.building(lease, 1).await;
    both.created(5, 1).await;
    let second = order(&both, 2, 1);
    assert!(offered(&both, &both.attempts(), 10, lease, &second).await);
    both.keep(&elsewhere()).await;

    let mut program = both.driven(lease, 10);
    let mut handed = vec![program.hands(&[reference(1, 1)]).await];
    handed.push(program.hands(&[]).await);
    let took = program.takes_next().await;
    handed.push(program.hands(&[]).await);
    let wrote = program.both.since_built(1).await;
    program.both.remove().await;

    assert_eq!(took, Ok(taken(1)));
    assert_eq!(wrote, [(loss(1, Loss::Vanished), 2)]);
    assert_eq!(handed, [vec![], vec![], vec![reference(2, 1)]]);
}

/// A turn whose attempt was claimed and lost while the policy in force did not state its card's board goes on once a policy states the board again and a line names the card: the card makes the move that its claim owed, and the turn's next attempt is offered.
///
/// Scenario: a program has a pool. The attempt of a card's build is told to be claimed, and then to have vanished; a policy that does not state the card's board is kept, and the engine beats once. The policy that states it is kept again, and the engine beats; a note is added to the card, and the engine beats twice.
///
/// Expected behavior:
/// - the beat after the policy alone finds no organisation that has work;
/// - of the two after the note, the first moves the card into work, for `begun`, and the second offers the turn's attempt 2, which is kept.
#[tokio::test]
async fn a_turn_claimed_and_lost_while_its_board_was_lost_goes_on_with_its_next_attempt() {
    let (mut both, lease) = begun(1).await;
    both.building(lease, 1).await;
    both.arrived(1, 1).await;
    both.goes(1, 1, Some(Loss::Vanished)).await;
    both.keep(&elsewhere()).await;
    both.beaten(60).await;

    both.keep(&policy()).await;
    let waits = both.beaten(120).await;
    both.noted(130, card(1)).await;
    let mut advanced = Vec::new();
    for seconds in [180, 240] {
        for (_, did) in both.beaten(seconds).await {
            advanced.extend(did.advanced);
        }
    }
    let kept = both.kept_of(1).await;
    both.remove().await;

    assert_eq!(waits, []);
    let begins = Advanced::Moved {
        to: Role::Working,
        why: Why::Begun,
    };
    let offers = Advanced::Turned(Turned::Offered(reference(1, 2)));
    assert_eq!(advanced, [begins, offers].map(|did| (card(1), Ok(did))));
    assert_eq!(kept, [(attempt(2), Attempt::Offered)]);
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

    let took = both.takes_on(late, lease).await;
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

    let took = both.takes_on(late, lease).await;
    let next = both.keep(&policy()).await;
    both.remove().await;

    assert_eq!(took, Ok(Taking::Nothing));
    assert_eq!(next.get().get(), 2);
}

/// Keeps through `board`, a store that holds nothing, the tests' policy, the card 1 in wait for its start with its turn 1 started, and the arrival that says that the turn's attempt 1 was claimed; each unit ends before the next begins, so that one connection serves them.
async fn told_of_a_claim(board: &BoardStore) {
    let unit = board.begin().await.unwrap();
    let unit = board.lock_policy(unit).await.unwrap();
    let (unit, _) = board.keep_policy(unit, &policy()).await.unwrap();
    board.finish(unit).await.unwrap();
    let waits = Event::CardMoved(CardMoved {
        from: Role::Intake.into(),
        to: Role::WaitingToStart.into(),
        grounds: Grounds::Platform(Why::Accepted.into()),
    });
    let lines = [
        creation(1),
        accepted(card(1)),
        line(card(1), waits),
        line(card(1), started()),
    ];
    let unit = board.begin().await.unwrap();
    let (unit, _) = board.lock_board(unit, &fo()).await.unwrap();
    let (unit, _) = board.lock(unit, card(1)).await.unwrap();
    let (unit, _) = board.now(unit).await.unwrap();
    let (unit, _) = board.append(unit, &lines).await.unwrap();
    board.finish(unit).await.unwrap();
    let body = claimed_body(1, 1);
    let arrival = Arrival::of_attempt(ArrivalKind::Claimed, reference(1, 1), body, None);
    let unit = board.begin().await.unwrap();
    let unit = board.keep_arrivals(unit, &[arrival]).await.unwrap();
    board.finish(unit).await.unwrap();
}

/// Keeps in the inbox of `board`'s organisation a delivery whose body is `comment`.
async fn delivered(board: &BoardStore) {
    let delivery = DeliveryArrival {
        event: "issue_comment".parse().unwrap(),
        body: "comment".to_owned(),
    };
    let arrival = Arrival::of_delivery("delivery-1", delivery, None).unwrap();
    let unit = board.begin().await.unwrap();
    let unit = board.keep_arrivals(unit, &[arrival]).await.unwrap();
    board.finish(unit).await.unwrap();
}

/// A taking needs one connection of the store and no second: its unit never asks for another while it holds its first, which would leave as many takings at once as the store has connections each waiting for one.
///
/// Scenario: a database whose stores all share one connection. The attempt of a card is told to be claimed, and a delivery that names a pull is kept after it; the engine takes twice.
///
/// Expected behavior:
/// - the takings take the arrivals 1 and 2, within the test's time, since neither waits for a connection.
#[tokio::test]
async fn a_taking_needs_one_connection_of_the_store_and_no_second() {
    let test = TestDatabase::create(TestDatabase::TIMEOUTS).await.unwrap();
    crate::shaped::shaped(test.database()).await;
    let alone = test.connected(NonZeroU32::MIN, TestDatabase::TIMEOUTS);
    let alone = alone.await.unwrap();
    let cell = FlowCell::new(alone.fixed(micros(0)));
    let lease = hold_lease(&cell, None).await.unwrap().unwrap().number;
    let bound = bound_to(alone, &"local".parse().unwrap());
    let board = BoardStore::new(bound.fixed(micros(10)));
    told_of_a_claim(&board).await;
    delivered(&board).await;
    let by = Account::Person("ada".parse().unwrap());
    let mut forge = Scripted::default();
    forge.script_delivery("comment", Said::Comment { pull: pull(1), by });
    let parts = EngineParts {
        board,
        flow: FlowStore::new(bound.clone()),
        attempts: PostgresAttempts::new(bound.clone()),
        effects: PostgresEffects::new(bound.clone()),
        access: AccessStore::new(bound),
        landing: Landing::new(forge).into(),
        signatures: EngineKey::held(),
        organisation: "local".parse().unwrap(),
        actor: platform(),
    };

    let took = [
        take_once(&parts, lease).await,
        take_once(&parts, lease).await,
    ];
    test.remove().await.unwrap();

    assert_eq!(took, [Ok(taken(1)), Ok(taken(2))]);
}
