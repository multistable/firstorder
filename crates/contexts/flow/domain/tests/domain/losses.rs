// SPDX-License-Identifier: Apache-2.0
//! The judging of a loss: which kind of line (of the log) the loss of a turn's attempt is, as the turn's crashed attempts and its phase decide.

use firstorder_flow_domain::{AfterLoss, Running, Turn, judge_loss};
use serde_json::json;
use wire::Open;
use wire::access::Kind;
use wire::flow::{AttemptLost, Ending, Loss};
use wire::log::Event;

use crate::fixtures::{attempt, folded, lost, started, stopping, turn};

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
    }));
    let now = running(&log);

    assert_eq!((now.attempt, now.crashes), (attempt(10), 3));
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
