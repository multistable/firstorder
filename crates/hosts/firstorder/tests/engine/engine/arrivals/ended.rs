// SPDX-License-Identifier: Apache-2.0
//! What the word of what runs an attempt makes of its card's log and of the attempt's row, as the engine takes it: that the attempt was heard to run, and that it has ended, with its turn going or stopping, told once or twice, and by a program that the engine is older than.

use board_ports::ArrivalNumber;
use flow_application::Taking;
use flow_domain::Attempt;
use wire::Open;
use wire::board::Seq;
use wire::flow::{
    AttemptArrival, AttemptRef, AttemptStarted, EndedArrival, Ending, Loss, Spend, StartedArrival,
    TurnEnded, TurnNumber, UsdMicros,
};
use wire::log::Event;

use super::kinds::{AGAIN, end, loss, stopping};
use super::{attempt, claim, reference, taken};
use crate::engine::{Both, card, line, stopped};

impl Both {
    /// Keeps in the organisation's inbox that the attempt `a` of the card `n` was heard to run.
    pub(super) async fn starts(&self, n: u32, a: u32) {
        let AttemptRef {
            card,
            turn,
            attempt,
        } = reference(n, a);
        self.arrives(AttemptArrival::Started(StartedArrival {
            card,
            turn,
            attempt,
        }))
        .await;
    }

    /// Keeps in the organisation's inbox the word of what ran the attempt `a` of the card `n` that it ended as `how` says, having spent $0.50, its session having read through the line (of the log) numbered 9,000, which is past every line that a test writes.
    pub(in crate::engine) async fn ends(&self, n: u32, a: u32, how: impl Into<Open<Ending>>) {
        self.ends_having_read(n, a, how, Seq::new(9_000)).await;
    }

    /// Keeps in the organisation's inbox what [`Both::ends`] does, of a session that read through the line (of the log) `read_through`, where it names one.
    async fn ends_having_read(
        &self,
        n: u32,
        a: u32,
        how: impl Into<Open<Ending>>,
        read_through: Option<Seq>,
    ) {
        let AttemptRef {
            card,
            turn,
            attempt,
        } = reference(n, a);
        self.arrives(AttemptArrival::Ended(EndedArrival {
            card,
            turn,
            attempt,
            how: how.into(),
            spend: cents(50),
            read_through,
        }))
        .await;
    }

    /// Returns the number of the last line (of the log) of the card `n`.
    pub(in crate::engine) async fn last_line(&self, n: u32) -> Option<Seq> {
        self.entries(card(n)).await.last().map(|line| line.seq)
    }
}

/// Returns the spend of `n` cents.
pub(in crate::engine) fn cents(n: u64) -> Spend {
    Spend {
        usd_micros: UsdMicros::new(n * 10_000).unwrap(),
    }
}

/// Returns the line of the end of the turn whose attempt `a` ended it as `how` says, at a cost of `spent` cents, its session having read through `read_through`, where the line names one.
pub(in crate::engine) fn over(
    a: u32,
    how: impl Into<Open<Ending>>,
    spent: u64,
    read_through: Option<Seq>,
) -> Event {
    Event::TurnEnded(TurnEnded {
        turn: TurnNumber::FIRST,
        attempt: attempt(a),
        how: how.into(),
        spend: cents(spent),
        read_through,
    })
}

/// Returns the line that says that the attempt `a` was heard to run.
pub(super) fn heard(a: u32) -> Event {
    Event::AttemptStarted(AttemptStarted {
        turn: TurnNumber::FIRST,
        attempt: attempt(a),
    })
}

/// That an attempt was heard to run is taken like any arrival, and written once, where its card's turn runs that attempt and nothing asked it to go; its row stays as it was.
///
/// Scenario: the attempts of three cards are claimed; the first's turn goes, the second's has ended, and the third's is stopping. The first is told to have started, twice, and then each of the others. The engine takes the four.
///
/// Expected behavior:
/// - each taking takes its arrival, by its number;
/// - the first writes `attempt.started`, and no other writes a line;
/// - the first card's attempt is still kept, claimed.
#[tokio::test]
async fn a_start_is_taken_and_written_once_and_only_of_the_attempt_that_runs() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 3).await;
    both.written(10, &[line(card(2), end(1, Ending::Lost))])
        .await;
    both.written(10, &[line(card(3), stopping())]).await;
    both.starts(1, 1).await;
    both.empty.kept(AGAIN).await.unwrap();
    for n in [1, 2, 3] {
        both.starts(n, 1).await;
    }

    let mut seen = Vec::new();
    for n in [1, 1, 2, 3] {
        let before = both.entries(card(n)).await.len();
        let took = both.takes(11, lease).await;
        let entries = both.entries(card(n)).await.into_iter().skip(before);
        let wrote: Vec<Event> = entries.map(|entry| entry.event).collect();
        seen.push((took, wrote));
    }
    let kept = both.kept_of(1).await;
    both.remove().await;

    assert_eq!(
        seen,
        [
            (Ok(taken(1)), vec![heard(1)]),
            (Ok(taken(2)), vec![]),
            (Ok(taken(3)), vec![]),
            (Ok(taken(4)), vec![]),
        ]
    );
    assert_eq!(kept, [(attempt(1), Attempt::Claimed)]);
}

/// An attempt that has ended ends its going turn as what ran it says, with what it had spent, and its row is dropped; one whose work is done names the line of its turn's start, where it is told to have read further.
///
/// Scenario: the attempts of six cards are claimed. What ran them says that they ended: completed, failed, out of steps, out of money, over their deadline, and in a way `newer`, which the program does not know. The engine takes the six.
///
/// Expected behavior:
/// - each writes one line, `turn.ended`, as it was told, at $0.50, and the first alone names a line that its session read through, its turn's start, which is its card's last line then;
/// - each card had its attempt kept, claimed, before, and has none after.
#[tokio::test]
async fn an_attempt_that_ended_ends_its_going_turn_as_it_says_and_its_row_is_dropped() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 6).await;
    let ways: [(Open<Ending>, Option<Seq>); 6] = [
        (Ending::Completed.into(), both.last_line(1).await),
        (Ending::Failed.into(), None),
        (Ending::OutOfSteps.into(), None),
        (Ending::OutOfMoney.into(), None),
        (Ending::OverDeadline.into(), None),
        (Open::Unknown("newer".into()), None),
    ];
    for (n, (how, _)) in (1..).zip(&ways) {
        both.ends(n, 1, how.clone()).await;
    }

    let mut seen = Vec::new();
    for n in 1..=6 {
        let before = both.kept_of(n).await;
        let wrote = both.wrote(10 + n, lease, n).await;
        seen.push((before, wrote, both.kept_of(n).await));
    }
    both.remove().await;

    let expected = ways.map(|(how, read)| {
        let claimed = vec![(attempt(1), Attempt::Claimed)];
        (claimed, vec![over(1, how, 50, read)], vec![])
    });
    assert_eq!(seen, expected);
}

/// An attempt that has ended while its turn was stopping ends that turn stopped, however it ended, unless its work was done, which its turn ends as; no loss is written, and its row is dropped.
///
/// Scenario: the attempts of four cards are claimed, and the turn of each is stopping, its attempt leaving. What ran them says that they ended: completed, stopped, failed, and in a way `newer`. The engine takes the four.
///
/// Expected behavior:
/// - the first writes `turn.ended`, completed, and names its turn's start, past which its card's log went; each other writes it stopped, and names none;
/// - each card had its attempt kept, leaving, before, and has none after.
#[tokio::test]
async fn an_attempt_that_ended_while_its_turn_was_stopping_ends_it_stopped_unless_it_completed() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 4).await;
    let start = both.last_line(1).await;
    for n in 1..=4 {
        both.written(10, &[line(card(n), stopping())]).await;
        stopped(&both, 10, lease, n).await;
    }
    both.ends(1, 1, Ending::Completed).await;
    both.ends(2, 1, Ending::Stopped).await;
    both.ends(3, 1, Ending::Failed).await;
    both.ends(4, 1, Open::Unknown("newer".into())).await;

    let mut seen = Vec::new();
    for n in 1..=4 {
        let before = both.kept_of(n).await;
        let wrote = both.wrote(10 + n, lease, n).await;
        seen.push((before, wrote, both.kept_of(n).await));
    }
    both.remove().await;

    let expected = [
        over(1, Ending::Completed, 50, start),
        over(1, Ending::Stopped, 50, None),
        over(1, Ending::Stopped, 50, None),
        over(1, Ending::Stopped, 50, None),
    ]
    .map(|line| (vec![(attempt(1), Attempt::Leaving)], vec![line], vec![]));
    assert_eq!(seen, expected);
}

/// An end that names a line past the last that the program gave its attempt is taken as naming that one, which is its turn's own start: so what the card's log gained after it is news to the next turn still. One before it is taken as it is told, and none as none.
///
/// Scenario: the turns of three cards start, their attempts are claimed, and the engine takes the claims, which writes a line on each card after its turn's start. What ran each attempt says that its work is done: the first having read through the line 9,000, which no card has; the second through its card's first line; and the third naming none. The engine takes the three.
///
/// Expected behavior:
/// - the first card's end names the line of its turn's start, the second's its card's first line, and the third's none.
#[tokio::test]
async fn an_end_names_no_line_past_what_its_attempt_was_given() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 3).await;
    let start = both.last_line(1).await;
    let first = both.entries(card(2)).await.first().map(|line| line.seq);
    for n in 1..=3 {
        both.arrived(n, 1).await;
        let wrote = both.wrote(10 + n, lease, n).await;
        assert!(!wrote.is_empty(), "the claim wrote no line past the start");
    }

    let ends = [(Seq::new(9_000), start), (first, first), (None, None)];
    for (n, (told, _)) in (1..).zip(ends) {
        both.ends_having_read(n, 1, Ending::Completed, told).await;
    }
    let mut wrote = Vec::new();
    for n in 1..=3 {
        wrote.extend(both.wrote(20 + n, lease, n).await);
    }
    both.remove().await;

    let expected = ends.map(|(_, named)| over(1, Ending::Completed, 50, named));
    assert_eq!(wrote, expected);
}

/// Of two arrivals that say that one attempt is over, the first that is taken is written, whichever kind it is, and the second, which is taken too, writes nothing.
///
/// Scenario: the attempts of four cards are claimed. That of the first is told to have ended twice, completed and then failed; that of the second to have ended, failed, and then to have vanished; that of the third to have vanished, and then to have ended, completed; and that of the fourth is returned, crashed, and then told to have ended, stopped. The engine takes the eight.
///
/// Expected behavior:
/// - the first of each card writes its line: the turn's end, completed, and failed; and the attempt's loss, vanished, and crashed;
/// - the second of each writes nothing, and no attempt is kept.
#[tokio::test]
async fn of_two_arrivals_that_end_one_attempt_the_first_taken_is_written_alone() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 4).await;
    let last = both.last_line(1).await;
    both.ends(1, 1, Ending::Completed).await;
    both.empty.kept(AGAIN).await.unwrap();
    both.ends(1, 1, Ending::Failed).await;
    both.ends(2, 1, Ending::Failed).await;
    both.goes(2, 1, Some(Loss::Vanished)).await;
    both.goes(3, 1, Some(Loss::Vanished)).await;
    both.ends(3, 1, Ending::Completed).await;
    both.returned(4, 1, Loss::Crashed.into()).await;
    both.ends(4, 1, Ending::Stopped).await;

    let mut seen = Vec::new();
    for n in 1..=4 {
        let first = both.wrote(11, lease, n).await;
        let second = both.wrote(12, lease, n).await;
        seen.push((first, second, both.kept_of(n).await));
    }
    both.remove().await;

    let expected = [
        over(1, Ending::Completed, 50, last),
        over(1, Ending::Failed, 50, None),
        loss(1, Loss::Vanished),
        loss(1, Loss::Crashed),
    ]
    .map(|line| (vec![line], vec![], vec![]));
    assert_eq!(seen, expected);
}

/// The word that an attempt has ended, kept by a newer program than the one that takes, waits there with every later arrival of its organisation, and nothing is lost: a program that knows the kind takes them all, in their order.
///
/// Scenario: the attempts of two cards are claimed. The first is told to have ended, completed, by an arrival whose kind is then written `newer`, which no program knows; the second is told to be claimed. The engine takes twice. The kind is then written as it came, as for a program that knows it, and the engine takes three times.
///
/// Expected behavior:
/// - the first two takings answer that the arrival 1 is not known: no line is written on either card, the first card's attempt is kept, claimed, the arrival 1 is the inbox's next, and the place is at none;
/// - the others take the arrivals 1 and 2 and then find nothing: the first card has its turn's end, and the second the claim.
#[tokio::test]
async fn an_end_that_a_program_does_not_know_waits_with_what_came_after_it_and_neither_is_lost() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 2).await;
    let last = both.last_line(1).await;
    let held = [
        both.entries(card(1)).await.len(),
        both.entries(card(2)).await.len(),
    ];
    both.ends(1, 1, Ending::Completed).await;
    both.arrived(2, 1).await;

    let newer = "UPDATE inbox SET kind = 'newer' WHERE number = 1";
    both.empty.kept(newer).await.unwrap();
    let waits = [both.takes(11, lease).await, both.takes(12, lease).await];
    let lines = [
        both.entries(card(1)).await.len(),
        both.entries(card(2)).await.len(),
    ];
    let left = (both.next().await, both.last_taken().await);
    let kept = both.kept_of(1).await;
    let known = "UPDATE inbox SET kind = 'ended' WHERE number = 1";
    both.empty.kept(known).await.unwrap();
    let mut takings = Vec::new();
    for seconds in [13, 14, 15] {
        takings.push(both.takes(seconds, lease).await);
    }
    let first = both.entries(card(1)).await.pop().map(|line| line.event);
    let second = both.entries(card(2)).await.swap_remove(held[1]).event;
    both.remove().await;

    let unknown = Ok(Taking::Unknown(ArrivalNumber::new(1).unwrap()));
    assert_eq!(waits, [unknown.clone(), unknown]);
    assert_eq!((lines, left), (held, (Some(1), 0)));
    assert_eq!(kept, [(attempt(1), Attempt::Claimed)]);
    assert_eq!(takings, [Ok(taken(1)), Ok(taken(2)), Ok(Taking::Nothing)]);
    assert_eq!(first, Some(over(1, Ending::Completed, 50, last)));
    assert_eq!(second, claim(1));
}
