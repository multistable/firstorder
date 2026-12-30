// SPDX-License-Identifier: Apache-2.0
//! What each kind of arrival makes of its card's log and of the attempt's row: a claim, an attempt that is gone, and one that its runner (of a pool) gave back.

use board_ports::{ArrivalKind, Store as _};
use flow_application::{Attempts as _, LeaseNumber, Taking};
use flow_domain::{Attempt, Run, Turn, fold};
use wire::Open;
use wire::board::{CardMoved, Grounds, Role, Why};
use wire::flow::{
    AttemptLost, AttemptNumber, AttemptRef, Ending, GoneArrival, Loss, ReturnArrival, Spend,
    TurnEnded, TurnNumber, TurnStopping, UsdMicros,
};
use wire::log::Event;

use super::{ALLOW, REFUSE, attempt, claim, reference};
use crate::engine::{Both, card, line, stopped};

/// Lets a thing be told again that was told, as an arrival of another key.
pub(super) const AGAIN: &str = "UPDATE inbox SET key = number::text";

impl Both {
    /// Keeps in the organisation's inbox that the attempt `a` of the card `n` is gone, taken as `how` says, or as its stopping turn asked.
    pub(in crate::engine) async fn goes(&self, n: u32, a: u32, how: Option<Loss>) {
        let AttemptRef {
            card,
            turn,
            attempt,
        } = reference(n, a);
        let body = GoneArrival {
            card,
            turn,
            attempt,
            how: how.map(Open::Known),
        };
        let body = serde_json::to_string(&body).unwrap();
        self.arrives(ArrivalKind::Gone, n, a, body).await;
    }

    /// Keeps in the organisation's inbox that its runner (of a pool) gave the attempt `a` of the card `n` back, taken as `how` says.
    pub(super) async fn returned(&self, n: u32, a: u32, how: Open<Loss>) {
        let AttemptRef {
            card,
            turn,
            attempt,
        } = reference(n, a);
        let body = ReturnArrival {
            card,
            turn,
            attempt,
            how,
        };
        let body = serde_json::to_string(&body).unwrap();
        self.arrives(ArrivalKind::Return, n, a, body).await;
    }

    /// Takes the organisation's next arrival as [`Both::takes`] does, and returns what that wrote on the card `n`.
    pub(super) async fn wrote(&self, seconds: u32, lease: LeaseNumber, n: u32) -> Vec<Event> {
        let before = self.entries(card(n)).await.len();
        let taking = self.takes(seconds, lease).await;
        match taking {
            Ok(Taking::Taken(_)) => {}
            Ok(
                Taking::Nothing
                | Taking::Dropped(_)
                | Taking::Unknown(_)
                | Taking::PassedOver(_)
                | Taking::Newer(_)
                | Taking::Superseded
                | Taking::Overtaken,
            )
            | Err(_) => panic!("no arrival was taken: {taking:?}"),
        }
        let entries = self.entries(card(n)).await.into_iter().skip(before);
        entries.map(|entry| entry.event).collect()
    }

    /// Returns each attempt that the store keeps of the card `n`, by its number, and where it stands.
    pub(super) async fn kept_of(&self, n: u32) -> Vec<(AttemptNumber, Attempt)> {
        let unit = self.locked(0, &[card(n)]).await;
        let (unit, kept) = self.attempts().lock_attempts(unit, card(n)).await.unwrap();
        // Finished, and not dropped: a dropped unit is rolled back later, by a task of the driver's, and until then an advance passes over the card.
        self.board(0).finish(unit).await.unwrap();
        kept.iter()
            .map(|kept| (kept.attempt.attempt, kept.is))
            .collect()
    }
}

/// Returns the line of the loss of the attempt `a`, taken as `how` says.
pub(in crate::engine) fn loss(a: u32, how: impl Into<Open<Loss>>) -> Event {
    Event::AttemptLost(AttemptLost {
        turn: TurnNumber::FIRST,
        attempt: attempt(a),
        how: how.into(),
        spend: None,
    })
}

/// Returns the line that says that the turn 1 of a card is stopping, whose attempt 1 is asked to go.
pub(super) fn stopping() -> Event {
    Event::TurnStopping(TurnStopping {
        turn: TurnNumber::FIRST,
        attempt: attempt(1),
    })
}

/// Returns the line of the end of the turn whose attempt `a` ended it as `how` says, having spent nothing that is known.
pub(in crate::engine) fn end(a: u32, how: Ending) -> Event {
    Event::TurnEnded(TurnEnded {
        turn: TurnNumber::FIRST,
        attempt: attempt(a),
        how: how.into(),
        spend: Spend {
            usd_micros: UsdMicros::new(0).unwrap(),
        },
        read_through: None,
    })
}

/// A claim writes its line once for an attempt, and a turn's first moves its card into work in the same unit; it writes nothing on a turn that has ended.
///
/// Scenario: two builds wait for their start. The attempt of the first is told to be claimed, twice; that of the second is told so once its turn has ended, lost. The engine takes the three.
///
/// Expected behavior:
/// - the first writes the claim and then the platform's move from waiting to start into work;
/// - the second, of the same attempt, writes nothing, and nor does the third.
#[tokio::test]
async fn a_claim_writes_its_line_once_and_a_turns_first_moves_its_card() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 2).await;
    both.written(10, &[line(card(2), end(1, Ending::Lost))])
        .await;
    both.arrived(1, 1).await;
    both.empty.kept(AGAIN).await.unwrap();
    both.arrived(1, 1).await;
    both.arrived(2, 1).await;

    let first = both.wrote(11, lease, 1).await;
    let again = both.wrote(12, lease, 1).await;
    let ended = both.wrote(13, lease, 2).await;
    both.remove().await;

    let begun = Event::CardMoved(CardMoved {
        from: Role::WaitingToStart.into(),
        to: Role::Working.into(),
        grounds: Grounds::Platform(Why::Begun.into()),
    });
    assert_eq!(first, [claim(1), begun]);
    assert_eq!((again, ended), (vec![], vec![]));
}

/// An attempt that is gone writes its turn's end where the turn was stopped, its loss as it was taken where it was not, and nothing where the log says already that it is gone; and whichever it is, its row is dropped.
///
/// Scenario: the attempts of four cards are claimed. The log holds the loss of the first, and the second's turn is stopping. The first is told to have vanished, the second to have gone as asked, the third to have gone once its claim lapsed, and the fourth to have vanished. The engine takes the four.
///
/// Expected behavior:
/// - the first writes nothing; the second writes `turn.ended`, stopped; the third `attempt.lost`, lapsed; the fourth `attempt.lost`, vanished;
/// - of the four turns' counted losses, the third's are none and the fourth's one;
/// - no card has an attempt kept after its arrival is taken, and each had one, claimed or leaving, before.
#[tokio::test]
async fn an_attempt_that_is_gone_writes_its_loss_or_its_turns_end_and_its_row_is_dropped() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 4).await;
    both.written(10, &[line(card(1), loss(1, Loss::Crashed))])
        .await;
    both.written(10, &[line(card(2), stopping())]).await;
    stopped(&both, 10, lease, 2).await;
    for (n, how) in [
        (1, Some(Loss::Vanished)),
        (2, None),
        (3, Some(Loss::Lapsed)),
        (4, Some(Loss::Vanished)),
    ] {
        both.goes(n, 1, how).await;
    }

    let (mut wrote, mut before, mut after) = (Vec::new(), Vec::new(), Vec::new());
    for n in 1..=4 {
        before.extend(both.kept_of(n).await);
        wrote.push(both.wrote(10 + n, lease, n).await);
        after.extend(both.kept_of(n).await);
    }
    let counted = [counted(&both, 3).await, counted(&both, 4).await];
    both.remove().await;

    assert_eq!(
        wrote,
        [
            vec![],
            vec![end(1, Ending::Stopped)],
            vec![loss(1, Loss::Lapsed)],
            vec![loss(1, Loss::Vanished)],
        ]
    );
    assert_eq!(counted, [0, 1]);
    let (claimed, leaving) = (Attempt::Claimed, Attempt::Leaving);
    let stood = [claimed, leaving, claimed, claimed].map(|is| (attempt(1), is));
    assert_eq!((before, after), (stood.to_vec(), vec![]));
}

/// The row of an attempt that is gone stands until its line is kept, and is gone after: a unit that is not kept leaves both as they were.
///
/// Scenario: the attempt of a card is told to have vanished. The database refuses every line as its unit is finished, and the engine takes; it then refuses none, and the engine takes again.
///
/// Expected behavior:
/// - after the first taking, which fails, no loss is written and the attempt is still kept, claimed;
/// - after the second, the loss is written and no attempt is kept.
#[tokio::test]
async fn the_row_of_an_attempt_that_is_gone_stands_until_its_line_is_kept() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 1).await;
    both.goes(1, 1, Some(Loss::Vanished)).await;

    both.empty.kept(REFUSE).await.unwrap();
    let refused = both.takes(11, lease).await;
    let before = (both.entries(card(1)).await.len(), both.kept_of(1).await);
    both.empty.kept(ALLOW).await.unwrap();
    let wrote = both.wrote(12, lease, 1).await;
    let after = both.kept_of(1).await;
    both.remove().await;

    assert!(refused.is_err(), "{refused:?}");
    assert_eq!(before, (4, vec![(attempt(1), Attempt::Claimed)]));
    assert_eq!((wrote, after), (vec![loss(1, Loss::Vanished)], vec![]));
}

/// An attempt that its runner (of a pool) gave back writes its loss in the way that the runner told, one that the program does not know too, and counts as that way counts.
///
/// Scenario: the attempt of each of five cards is returned: crashed, never started, preempted, unreachable, and in a way `newer`. The engine takes the five.
///
/// Expected behavior:
/// - each writes `attempt.lost`, with the way as it was told;
/// - the first two count against their turn, and the other three do not;
/// - no card has an attempt kept after.
#[tokio::test]
async fn an_attempt_given_back_writes_its_loss_as_its_runner_told_it() {
    let ways = [
        (Loss::Crashed.into(), 1),
        (Loss::NeverStarted.into(), 1),
        (Loss::Preempted.into(), 0),
        (Loss::Unreachable.into(), 0),
        (Open::Unknown("newer".into()), 0),
    ];
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 5).await;
    for (n, (how, _)) in (1..).zip(&ways) {
        both.returned(n, 1, how.clone()).await;
    }

    let mut seen = Vec::new();
    for n in 1..=5 {
        let wrote = both.wrote(10 + n, lease, n).await;
        seen.push((wrote, counted(&both, n).await, both.kept_of(n).await));
    }
    both.remove().await;

    let expected = ways.map(|(how, counts)| (vec![loss(1, how)], counts, vec![]));
    assert_eq!(seen, expected);
}

/// An attempt that its runner (of a pool) gave back once its turn was stopping ends that turn, stopped, though the return says how it was lost.
///
/// Scenario: the attempt of a card is claimed, its turn is stopping and the attempt is leaving. It is returned, crashed. The engine takes the return.
///
/// Expected behavior:
/// - it writes `turn.ended`, stopped, and no loss;
/// - the attempt was kept, leaving, before, and none is kept after.
#[tokio::test]
async fn a_return_of_an_attempt_that_was_stopping_ends_its_turn_stopped() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 1).await;
    both.written(10, &[line(card(1), stopping())]).await;
    stopped(&both, 10, lease, 1).await;
    both.returned(1, 1, Loss::Crashed.into()).await;

    let before = both.kept_of(1).await;
    let wrote = both.wrote(11, lease, 1).await;
    let after = both.kept_of(1).await;
    both.remove().await;

    assert_eq!(before, [(attempt(1), Attempt::Leaving)]);
    assert_eq!((wrote, after), (vec![end(1, Ending::Stopped)], vec![]));
}

/// Of a return and a word that the attempt is gone, both of one attempt and with two ways of its loss, the first that is taken counts, and the second writes nothing.
///
/// Scenario: the attempts of two cards are claimed. That of the first is returned, crashed, and then told to have vanished; that of the second is told to have vanished, and then returned, crashed. The engine takes the four.
///
/// Expected behavior:
/// - the first of each card writes the attempt's loss in its own way, and the second, which is taken too, writes nothing;
/// - each turn has one counted loss, and no attempt is kept.
#[tokio::test]
async fn of_a_return_and_a_gone_of_one_attempt_the_first_taken_counts_alone() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 2).await;
    both.returned(1, 1, Loss::Crashed.into()).await;
    both.goes(1, 1, Some(Loss::Vanished)).await;
    both.goes(2, 1, Some(Loss::Vanished)).await;
    both.returned(2, 1, Loss::Crashed.into()).await;

    let mut seen = Vec::new();
    for n in [1, 2] {
        let first = both.wrote(11, lease, n).await;
        let second = both.wrote(12, lease, n).await;
        let left = (counted(&both, n).await, both.kept_of(n).await);
        seen.push((first, second, left));
    }
    both.remove().await;

    let expected =
        [Loss::Crashed, Loss::Vanished].map(|how| (vec![loss(1, how)], vec![], (1, vec![])));
    assert_eq!(seen, expected);
}

/// The fourth counted loss of a turn ends it, lost; and what is told late of an attempt before it drops no later attempt's row.
///
/// Scenario: a turn's attempts 1 to 3 crashed, and its attempt 4 is claimed. The attempt 3 is told to have vanished, and the attempt 4 is returned, crashed. The engine takes the two.
///
/// Expected behavior:
/// - the first writes nothing, and the attempt 4 is still kept, claimed;
/// - the second writes `turn.ended`, lost, and no attempt is kept.
#[tokio::test]
async fn a_turns_fourth_counted_loss_ends_it_and_a_late_word_drops_no_later_attempt() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 1).await;
    both.empty.kept("DELETE FROM attempts").await.unwrap();
    let crashes = [1, 2, 3].map(|a| line(card(1), loss(a, Loss::Crashed)));
    both.written(10, &crashes).await;
    both.claimed(10, lease, 1, 4).await;
    both.goes(1, 3, Some(Loss::Vanished)).await;
    both.returned(1, 4, Loss::Crashed.into()).await;

    let late = both.wrote(11, lease, 1).await;
    let kept = both.kept_of(1).await;
    let fourth = both.wrote(12, lease, 1).await;
    let after = both.kept_of(1).await;
    both.remove().await;

    assert_eq!(late, []);
    assert_eq!(kept, [(attempt(4), Attempt::Claimed)]);
    assert_eq!((fourth, after), (vec![end(4, Ending::Lost)], vec![]));
}

/// Returns how many losses count against the turn that runs on the card `n`.
pub(super) async fn counted(both: &Both, n: u32) -> u32 {
    let entries = both.entries(card(n)).await;
    match entries.iter().fold(Run::default(), fold).turn {
        Turn::Running(running) => running.counted,
        Turn::Settled(ended) => panic!("no turn runs: {ended:?}"),
    }
}
