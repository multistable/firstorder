// SPDX-License-Identifier: Apache-2.0
//! What ends a scripted turn before its script does: a stop, and the turn's limit.

use std::iter::repeat_n;
use std::num::NonZeroU32;

use serde_json::json;
use wire::flow::ToldEnding;

use crate::made::{
    InMemory, end, given, goes_on, played, report, script, start, stops, taken, waiting,
};

/// A turn that a report's answer has stop plays no step more: its next call is its end.
///
/// Scenario: a turn is played twice by a script of three reports: of a server that has it stop at the report of its first step, and of one that has it stop at the report that it makes before any step.
///
/// Expected behavior:
/// - its call after the answer that has it stop is its end, both times, so that no other step of the script was played;
/// - it ended as stopped both times.
#[test]
fn a_turn_that_is_stopped_plays_no_step_more() {
    let steps = script(&json!([
        {"step": "report", "doing": "One."},
        {"step": "report", "doing": "Two."},
        {"step": "report", "doing": "Three."},
    ]));
    let later = InMemory::meeting([goes_on(), stops(), taken(), taken()]);
    let first = InMemory::meeting([stops(), taken(), taken()]);

    let ended = [&later, &first].map(|outside| played(&given(), steps.clone(), outside));

    assert_eq!(
        later.calls(),
        [report(None), report(Some("One.")), end("stopped")]
    );
    assert_eq!(first.calls(), [report(None), end("stopped")]);
    assert_eq!(ended, [ToldEnding::Stopped; 2]);
}

/// A turn ends over its deadline once the minutes of its work order are over, counted from its claim, whether or not its script is.
///
/// Scenario: a turn whose order gives it one minute is played by a script that waits for an hour, three times: it starts 50 seconds after its claim, an hour after it, and with no word of when it was claimed.
///
/// Expected behavior:
/// - it ends as over its deadline each time, and tells it;
/// - it waited for the 10 seconds that were left of its minute; for nothing, since none was left; and, counted from its start, for the whole minute.
#[test]
fn a_turn_ends_over_its_deadline_once_its_minutes_from_its_claim_are_over() {
    let mut given = given();
    given.order.limits.minutes = NonZeroU32::MIN;
    let claim = Some(start());

    let met = [(claim, 50, 2), (claim, 3600, 1), (None, 0, 3)].map(|(claimed, late, reports)| {
        let heard = repeat_n(goes_on(), reports).chain([taken()]);
        let outside = InMemory::meeting(heard).starting_after(late);
        given.claimed = claimed;
        let how = played(&given, waiting(3600), &outside);
        (how, outside.waits(), outside.calls().pop())
    });

    let over = ToldEnding::OverDeadline;
    let told = Some(end("over_deadline"));
    assert_eq!(
        met,
        [
            (over, vec![10], told.clone()),
            (over, vec![], told.clone()),
            (over, vec![30, 30], told),
        ]
    );
}
