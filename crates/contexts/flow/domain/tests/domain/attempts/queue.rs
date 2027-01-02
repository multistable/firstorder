// SPDX-License-Identifier: Apache-2.0
//! Law 106: the order in which the offers (of an attempt) that wait for a pool go, by each card's priority and by when its turn asked; and when a turn asked that is begun again after a stop.

use firstorder_flow_domain::{Queued, Turn, claim_order};
use wire::access::Kind;
use wire::board::{CardId, Via};
use wire::flow::{AttemptRef, Ending, Loss, Occasion};
use wire::log::Event;
use wire::{Open, Time};

use crate::fixtures::{
    Log, at, attempt, begun, claimed, ended, lost, sample, session, stopping, turn,
};

/// An hour, in seconds.
const HOUR: u32 = 3_600;

/// Returns the first attempt of the first turn of the card numbered `n`.
fn of_card(n: u128) -> AttemptRef {
    AttemptRef {
        card: CardId::numbered(n),
        turn: turn(1),
        attempt: attempt(1),
    }
}

/// Returns the offer of the card numbered `n`, of `priority`, where 0 says that no one has said one, whose turn asked at `asked`.
fn offer(n: u128, priority: u8, asked: Time) -> (AttemptRef, Queued) {
    let priority = priority.try_into().unwrap();
    (of_card(n), Queued { priority, asked })
}

/// Returns the numbers of the cards whose offers wait in `queue`, in the order in which they go at `now`.
fn order(queue: &[(AttemptRef, Queued)], now: Time) -> Vec<u128> {
    let ordered = claim_order(queue.to_vec(), now);
    ordered
        .iter()
        .map(|one| one.card.as_uuid().as_u128())
        .collect()
}

/// The cards that wait on a Monday morning start as their numbers say, each hour's first two as they stand then.
///
/// Scenario: at 09:00 on a Monday thirty cards wait for a pool that runs two turns at once, each of which takes an hour. Six with no priority asked at 08:30, as the cards 1 to 6; two of priority 2 at 08:00, as 7 and 8; twenty with no priority on Friday at 17:00, as 9 to 28; one of priority 4 a week before, as 29; and one of priority 1 at 08:50, as 30. At each hour from then on the first two of those that are left start.
///
/// Expected behavior:
/// - at 09:00 the urgent card starts, and the one that has waited a week;
/// - Friday's twenty start from 10:00 to 19:00, two an hour, by their ids, since they asked at once;
/// - the two of priority 2 start at 20:00, and the six of the morning from 21:00 to 23:00.
#[test]
fn the_thirty_cards_of_a_monday_start_in_the_order_of_their_numbers() {
    // The tests' noon is a Sunday's.
    let nine = at(21 * HOUR);
    let (half_past_eight, eight) = (nine.minus_seconds(HOUR / 2), nine.minus_seconds(HOUR));
    let (friday, a_week_before) = (
        nine.minus_seconds(64 * HOUR),
        nine.minus_seconds(168 * HOUR),
    );
    let mut waiting: Vec<_> = (1..=6).map(|n| offer(n, 0, half_past_eight)).collect();
    waiting.extend((7..=8).map(|n| offer(n, 2, eight)));
    waiting.extend((9..=28).map(|n| offer(n, 0, friday)));
    waiting.push(offer(29, 4, a_week_before));
    waiting.push(offer(30, 1, nine.minus_seconds(600)));

    let mut started = Vec::new();
    for hour in 0..15 {
        let first: Vec<_> = order(&waiting, nine.plus_seconds(hour * HOUR))
            .into_iter()
            .take(2)
            .collect();
        waiting.retain(|(one, _)| !first.contains(&one.card.as_uuid().as_u128()));
        started.push(first);
    }

    assert_eq!(
        started,
        [
            [30, 29],
            [9, 10],
            [11, 12],
            [13, 14],
            [15, 16],
            [17, 18],
            [19, 20],
            [21, 22],
            [23, 24],
            [25, 26],
            [27, 28],
            [7, 8],
            [1, 2],
            [3, 4],
            [5, 6],
        ]
    );
    assert_eq!(waiting, []);
}

/// Equals go by when their turn asked, and those that asked at once by their card's id; and so do those of priority 1 among themselves.
///
/// Scenario: four cards with no priority asked 10, 20, 30 and 30 minutes ago, in the order of their ids, and so did four of priority 1, whose ids come after.
///
/// Expected behavior:
/// - the four of priority 1 go first, and of each four the two that asked 30 minutes ago, by their ids, then the one that did 20 minutes ago, and last the one that did 10.
#[test]
fn equals_go_by_when_their_turn_asked_and_then_by_their_cards_id() {
    let now = at(HOUR);
    let asked = [10, 20, 30, 30].map(|minutes| now.minus_seconds(minutes * 60));
    let queue: Vec<_> = [0, 0, 0, 0, 1, 1, 1, 1]
        .into_iter()
        .zip(asked.into_iter().cycle())
        .zip(1..)
        .map(|((priority, asked), n)| offer(n, priority, asked))
        .collect();

    assert_eq!(order(&queue, now), [7, 8, 6, 5, 3, 4, 2, 1]);
}

/// A card that waits counts as one more urgent at each full four hours, and not a second before; and however long it waits, one of priority 1 goes before it.
///
/// Scenario: a card with no priority asked at noon, and one of priority 4 a second later; the order is asked a second before the first has waited four hours, as it has, and a second after. Forty days later a card of priority 1 asks.
///
/// Expected behavior:
/// - before the four hours the card of priority 4 goes first; at them the two are equals, and the one that asked first does; a second later the other has waited four hours too, and goes first again;
/// - the card of priority 1 goes before both.
#[test]
fn a_waiting_card_gains_one_at_each_full_four_hours_and_never_passes_priority_1() {
    let mut queue = vec![offer(1, 0, at(0)), offer(2, 4, at(1))];

    let orders = [14_399, 14_400, 14_401].map(|seconds| order(&queue, at(seconds)));
    let days_later = at(40 * 24 * HOUR);
    queue.push(offer(3, 1, days_later));

    assert_eq!(orders, [[2, 1], [1, 2], [2, 1]]);
    assert_eq!(order(&queue, days_later)[0], 3);
}

/// A card that no one gave a priority is passed by none that asked twelve hours after it or later, but one of priority 1.
///
/// Scenario: a card with no priority asked at noon. Another, whose id comes before, asked twelve hours later, with each of the priorities 2, 3, 4 and none; the order is asked at each minute of the day after. Then one of priority 2 asked a second less than twelve hours later, and the order is asked as it did.
///
/// Expected behavior:
/// - the first goes first at each minute, whatever the other's priority;
/// - the one that asked a second sooner passes it.
#[test]
fn a_card_of_no_priority_is_passed_by_those_that_asked_less_than_twelve_hours_after_it() {
    let first = offer(2, 0, at(0));
    for priority in [0, 2, 3, 4] {
        let queue = [offer(1, priority, at(12 * HOUR)), first];
        for minute in 0..24 * 60 {
            let now = at(12 * HOUR + minute * 60);
            assert_eq!(order(&queue, now), [2, 1], "{priority} at {minute}");
        }
    }

    let sooner = at(12 * HOUR - 1);
    assert_eq!(order(&[first, offer(1, 2, sooner)], sooner), [1, 2]);
}

/// Returns the log of a card whose first turn began at noon in session 1, for `occasion`, and ended, stopped, a minute later, after `between`.
fn stopped(occasion: Occasion, between: &[Event]) -> Log {
    let start = begun(1, 1, Kind::Build, occasion);
    let log = Log::default().program(start);
    let log = between
        .iter()
        .fold(log, |log, event| log.program(event.clone()));
    log.by(Via::Engine, 60, ended(1, 1, Ending::Stopped))
}

/// A turn that is begun again in the place of one that a stop ended before any pool claimed it asked when that one did, and each later attempt of it too; one in the place of a turn that a pool claimed, one for another occasion, and one that a later line owes anew ask as they begin.
///
/// Scenario: a card's build begins at noon and is stopped a minute later; ten minutes after noon the card's next build begins in the same session. It is so after a stop that came before any claim; after two such stops, one after the other; with an investigation that answered a question between the two builds; after a claim; for another occasion, an opening again; for an opening again where the stopped build was for an earlier one; and for a question that went unanswered, and for one that was answered, where the stopped build was for an earlier one. The one of the first case then loses an attempt.
///
/// Expected behavior:
/// - in the first three the second build asked at noon, and still did once an attempt of it was lost;
/// - in the other five it asked ten minutes after noon;
/// - each is the same as the engine reads it before the start is written.
#[test]
fn a_turn_begun_again_after_a_stop_before_any_claim_asked_when_the_first_did() {
    use Occasion::{Answered, Consulted, First, Reopened, Unanswered};
    let stops = |occasion| stopped(occasion, &[]);
    let twice = stops(First)
        .by(Via::Engine, 120, begun(2, 1, Kind::Build, First))
        .by(Via::Engine, 180, ended(2, 1, Ending::Stopped));
    let answered = stops(First)
        .by(Via::Engine, 120, begun(2, 2, Kind::Investigate, Consulted))
        .by(Via::Engine, 180, ended(2, 1, Ending::Completed));
    let after_a_claim = stopped(First, &[claimed(1, 1), stopping(1, 1)]);
    let opened = stops(Reopened).person(90, sample("card.reopened"));
    let unanswered = stops(Unanswered).by(Via::Engine, 90, sample("consult.unanswered"));
    let another = stops(Answered).by(Via::Turn, 90, sample("handover.given"));
    let cases = [
        ("a stop before any claim", stops(First), 2, First),
        ("two such stops", twice, 3, First),
        ("an answer between", answered, 3, First),
        ("a claim", after_a_claim, 2, First),
        ("another occasion", stops(First), 2, Reopened),
        ("an opening again, again", opened, 2, Reopened),
        ("another question unanswered", unanswered, 2, Unanswered),
        ("another question answered", another, 2, Answered),
    ];

    let mut asked = Vec::new();
    for (case, log, n, occasion) in cases {
        let read = log.run().asked(session(1), &Open::Known(occasion), at(600));
        let again = log.by(Via::Engine, 600, begun(n, 1, Kind::Build, occasion));
        let lost = again.clone().program(lost(n, 1, Loss::Crashed));
        for log in [again, lost] {
            match log.run().turn {
                Turn::Running(running) => assert_eq!(running.asked, read, "{case}"),
                Turn::Settled(ended) => panic!("{case}: no turn runs: {ended:?}"),
            }
        }
        asked.push(read);
    }

    assert_eq!(asked, [0, 0, 0, 600, 600, 600, 600, 600].map(at));
}
