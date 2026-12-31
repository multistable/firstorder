// SPDX-License-Identifier: Apache-2.0
//! What ends a scripted turn before its script does: a stop, the turn's limit, and words that the server refuses.

use std::iter::repeat_n;
use std::num::NonZeroU32;

use firstorder_turn::{Given, play};
use serde_json::json;
use wire::Code;
use wire::flow::ToldEnding;

use crate::made::{
    InMemory, Met, SENTENCE, end, given, goes_on, opening, played, report, script, start, stops,
    taken, waiting,
};

/// Returns what a launcher gives for a turn whose work order gives it one minute.
fn of_one_minute() -> Given {
    let mut given = given();
    given.order.limits.minutes = NonZeroU32::MIN;
    given
}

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
        [opening(), report(Some("One.")), end("stopped")]
    );
    assert_eq!(first.calls(), [opening(), end("stopped")]);
    assert_eq!(ended, [ToldEnding::Stopped; 2]);
}

/// A turn ends over its deadline once the minutes of its work order are over, counted from its claim, whether or not its script is: after its first report, which it makes all the same, its next call is its end.
///
/// Scenario: a turn whose order gives it one minute is played by a script that waits for an hour, three times: it starts 50 seconds after its claim, an hour after it, and with no word of when it was claimed.
///
/// Expected behavior:
/// - it ends as over its deadline each time;
/// - it waited for the 10 seconds that were left of its minute; for nothing, since none was left; and, counted from its start, for the whole minute;
/// - it made its first report and its end, and none between them as its minute was over; and, where it had the whole minute, the report of its 30th second between them.
#[test]
fn a_turn_ends_over_its_deadline_once_its_minutes_from_its_claim_are_over() {
    let mut given = of_one_minute();
    let claim = Some(start());

    let met = [(claim, 50), (claim, 3600), (None, 0)].map(|(claimed, late)| {
        // More than it is to make, each read as an answer to a report and to an end alike.
        let outside = InMemory::meeting(repeat_n(goes_on(), 9)).starting_after(late);
        given.claimed = claimed;
        let how = played(&given, waiting(&[3600]), &outside);
        (how, outside.waits(), outside.calls())
    });

    let over = ToldEnding::OverDeadline;
    let told = vec![opening(), end("over_deadline")];
    let heard = vec![opening(), report(None), end("over_deadline")];
    assert_eq!(
        met,
        [
            (over, vec![10], told.clone()),
            (over, vec![], told),
            (over, vec![30, 30], heard),
        ]
    );
}

/// A report that is not answered is made no more once the turn's limit is reached: its next call is its end.
///
/// Scenario: a turn whose order gives it one minute is played by a script that waits for an hour, twice: of a server that answers its first report and none after it, and an hour after its claim, of one that does not answer its first.
///
/// Expected behavior:
/// - it ends as over its deadline both times, and the server takes that;
/// - the first made the report of its 30th second five times, resting for 1, 2, 4 and 8 seconds, and then for the 15 that were left of its minute and not for 16;
/// - the second made its first report once, and rested for nothing.
#[test]
fn a_report_that_is_not_answered_is_made_no_more_at_the_limit() {
    // What each server answers in the end is read as an answer to a report and to an end alike.
    let met = [goes_on()]
        .into_iter()
        .chain(repeat_n(Met::Refusal(Code::Away), 5));
    let within = InMemory::meeting(met.chain([goes_on(), goes_on()]));
    let met = [Met::Refusal(Code::Away), goes_on(), goes_on()];
    let late = InMemory::meeting(met).starting_after(3600);
    let mut claimed = of_one_minute();
    claimed.claimed = Some(start());

    let ended = [(of_one_minute(), &within), (claimed, &late)]
        .map(|(given, outside)| played(&given, waiting(&[3600]), outside));

    assert_eq!(ended, [ToldEnding::OverDeadline; 2]);
    let mut told = vec![opening()];
    told.extend(vec![report(None); 5]);
    told.push(end("over_deadline"));
    assert_eq!(within.calls(), told);
    assert_eq!(within.waits(), [30, 1, 2, 4, 8, 15]);
    assert_eq!(late.calls(), [opening(), end("over_deadline")]);
    assert_eq!(late.waits(), [0; 0]);
}

/// A report whose words the server refuses ends its turn as failed, and the end is told, so that the attempt is not lost and played again, alike.
///
/// Scenario: a turn is played by a script of two reports, the first of which holds a NUL character, of a server that refuses that one as `holds_nul` and takes the end.
///
/// Expected behavior:
/// - it ends as failed, by the call after the report that was refused, with no rest between them, and the second step is not played;
/// - it says the sentence that no agent runs, and then why its report was refused.
#[test]
fn a_report_whose_words_are_refused_ends_its_turn_as_failed() {
    let steps = script(&json!([
        {"step": "report", "doing": "a\u{0}b"},
        {"step": "report", "doing": "Two."},
    ]));
    let outside = InMemory::meeting([goes_on(), Met::Refusal(Code::HoldsNul), taken()]);
    let mut said = Vec::new();

    let how = play(&given(), Ok(steps), &outside, &mut said);

    assert_eq!(how.map_err(|why| *why), Ok(ToldEnding::Failed));
    assert_eq!(
        outside.calls(),
        [opening(), report(Some("a\u{0}b")), end("failed")]
    );
    assert_eq!(outside.waits(), [0; 0]);
    assert_eq!(
        String::from_utf8(said).unwrap(),
        format!("{SENTENCE}\nThe server does not take what the turn reports: It was refused.\n")
    );
}
