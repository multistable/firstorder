// SPDX-License-Identifier: Apache-2.0
//! Law 19, the judging of a loss: which kind of line (of the log) the loss of a turn's attempt is, as the way of the loss, the turn's counted losses and its phase decide.

use firstorder_flow_domain::{AfterLoss, GoneLine, Running, Turn, counts, judge_loss, lost_line};
use proptest::prelude::*;
use serde_json::json;
use wire::Open;
use wire::access::Kind;
use wire::flow::{AttemptLost, Ending, Loss};
use wire::log::Event;

use crate::fixtures::{attempt, claimed, folded, lost, started, stopping, turn};

/// Returns the turn that runs after `events`.
fn running(events: &[Event]) -> Running {
    match folded(events).turn {
        Turn::Running(running) => running,
        Turn::Settled(ended) => panic!("no turn runs: {ended:?}"),
    }
}

/// A going turn survives three crashed attempts, and the fourth crash ends it, lost.
///
/// Scenario: a turn starts, and its attempts crash one by one; before each crash, the crash of the running attempt is judged.
///
/// Expected behavior:
/// - after none, one and two crashes, the crash is judged to go on, and the turn's next attempt runs;
/// - after three, it is judged to end the turn, lost.
#[test]
fn a_going_turn_survives_three_crashed_attempts_and_ends_lost_at_the_fourth() {
    let mut log = vec![started(1, 1, Kind::Build)];
    let mut judged = Vec::new();

    for a in 1..=4 {
        judged.push(judge_loss(&running(&log), Loss::Crashed));
        log.push(lost(1, a, Loss::Crashed));
    }

    assert_eq!(
        judged,
        [
            AfterLoss::GoesOn,
            AfterLoss::GoesOn,
            AfterLoss::GoesOn,
            AfterLoss::Ends(Ending::Lost),
        ]
    );
}

/// A preempted attempt never counts against its turn, nor one taken in a way that this program does not know.
///
/// Scenario: a turn starts and three of its attempts crash; then five are preempted, and one is taken in a way that no program knows yet, `newer`; the preemption and the crash of the next attempt are judged.
///
/// Expected behavior:
/// - the turn runs its tenth attempt, with three counted;
/// - a preemption is judged to go on;
/// - a crash is judged to end the turn, lost.
#[test]
fn a_preempted_attempt_never_counts_against_its_turn() {
    let mut log = vec![started(1, 1, Kind::Build)];
    for a in 1..=3 {
        log.push(lost(1, a, Loss::Crashed));
    }
    for a in 4..=8 {
        log.push(lost(1, a, Loss::Preempted));
    }
    log.push(Event::AttemptLost(AttemptLost {
        turn: turn(1),
        attempt: attempt(9),
        how: Open::Unknown(json!("newer")),
        spend: None,
    }));
    let now = running(&log);

    assert_eq!((now.attempt, now.counted), (attempt(10), 3));
    assert_eq!(judge_loss(&now, Loss::Preempted), AfterLoss::GoesOn);
    assert_eq!(
        judge_loss(&now, Loss::Crashed),
        AfterLoss::Ends(Ending::Lost)
    );
}

/// A stopping turn whose attempt goes ends stopped, whatever took the attempt and however few it lost.
///
/// Scenario: a turn starts, the program asks it to stop, and the crash and the preemption of its attempt are judged.
///
/// Expected behavior:
/// - each is judged to end the turn, stopped.
#[test]
fn a_stopping_turn_whose_attempt_goes_ends_stopped() {
    let now = running(&[started(1, 1, Kind::Build), stopping(1, 1)]);

    assert_eq!(
        judge_loss(&now, Loss::Crashed),
        AfterLoss::Ends(Ending::Stopped)
    );
    assert_eq!(
        judge_loss(&now, Loss::Preempted),
        AfterLoss::Ends(Ending::Stopped)
    );
}

/// The six ways of a loss, each with whether it counts against its turn, as the flow's page says of each.
const WAYS: [(Loss, bool); 6] = [
    (Loss::NeverStarted, true),
    (Loss::Crashed, true),
    (Loss::Vanished, true),
    (Loss::Preempted, false),
    (Loss::Unreachable, false),
    (Loss::Lapsed, false),
];

/// Each way of a loss counts against its turn as the word loss says, and only one that counts ends a turn that survived three.
///
/// Scenario: each of the six ways is asked whether it counts; then a turn whose three attempts crashed has the loss of its fourth judged in each way.
///
/// Expected behavior:
/// - `never_started`, `crashed` and `vanished` count, and `preempted`, `unreachable` and `lapsed` do not;
/// - the loss of the fourth attempt ends the turn, lost, in each way that counts, and goes on in each that does not.
#[test]
fn each_way_of_a_loss_counts_as_the_word_says() {
    let mut log = vec![started(1, 1, Kind::Build)];
    for a in 1..=3 {
        log.push(lost(1, a, Loss::Crashed));
    }
    let now = running(&log);

    for (how, counted) in WAYS {
        assert_eq!(counts(how), counted, "{how:?}");
        let judged = if counted {
            AfterLoss::Ends(Ending::Lost)
        } else {
            AfterLoss::GoesOn
        };
        assert_eq!(judge_loss(&now, how), judged, "{how:?}");
    }
}

/// A loss taken in a way that the program does not know is written as it came, and counts none: it never ends a going turn, and it ends a stopping one, stopped.
///
/// Scenario: a turn's attempt is lost in the way `newer`: its first, then its fourth, the three before it crashed, and then its first once the turn is stopping.
///
/// Expected behavior:
/// - the first and the fourth are each written as the attempt's loss, `newer`, and the run that folds the fourth has three counted;
/// - the stopping turn's is its end, stopped.
#[test]
fn a_loss_in_a_way_not_known_is_written_as_it_came_and_counts_none() {
    let newer = || Open::Unknown("newer".into());
    let start = started(1, 1, Kind::Build);
    let mut worn = vec![start.clone()];
    worn.extend([1, 2, 3].map(|a| lost(1, a, Loss::Crashed)));
    let asked = vec![start.clone(), claimed(1, 1), stopping(1, 1)];
    let gone = |log: &[Event], a| lost_line(&folded(log).turn, turn(1), attempt(a), newer(), None);
    let loss = |a| AttemptLost {
        turn: turn(1),
        attempt: attempt(a),
        how: newer(),
        spend: None,
    };

    assert_eq!(gone(&[start], 1), Some(GoneLine::Lost(loss(1))));
    assert_eq!(gone(&worn, 4), Some(GoneLine::Lost(loss(4))));
    worn.push(Event::AttemptLost(loss(4)));
    assert_eq!(running(&worn).counted, 3);
    let ends = gone(&asked, 1).and_then(|line| match line {
        GoneLine::Ended(ended) => Some(ended.how),
        GoneLine::Lost(_) => None,
    });
    assert_eq!(ends, Some(Open::Known(Ending::Stopped)));
}

proptest! {
    /// A going turn survives three counted losses, in any ways and among any losses that count none, and the fourth counted loss ends it, lost.
    ///
    /// Scenario: a turn starts, and its attempts are lost one by one, each in any of the six ways, up to 16 of them; before each loss is written, it is judged.
    ///
    /// Expected behavior:
    /// - each loss is judged to go on until the fourth that counts, as the page counts them;
    /// - the fourth that counts is judged to end the turn, lost.
    #[test]
    fn a_going_turn_survives_three_counted_losses_and_ends_lost_at_the_fourth(
        ways in prop::collection::vec(prop::sample::select(WAYS.to_vec()), 0..16)
    ) {
        let mut log = vec![started(1, 1, Kind::Build)];
        let mut counted = 0;

        for (a, (how, counts)) in (1..).zip(ways) {
            counted += u32::from(counts);
            let expected = if counts && counted == 4 {
                AfterLoss::Ends(Ending::Lost)
            } else {
                AfterLoss::GoesOn
            };
            prop_assert_eq!(judge_loss(&running(&log), how), expected, "loss {} {:?}", a, how);
            if expected != AfterLoss::GoesOn {
                break;
            }
            log.push(lost(1, a, how));
        }
    }
}
