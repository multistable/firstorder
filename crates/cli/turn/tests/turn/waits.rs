// SPDX-License-Identifier: Apache-2.0
//! What a scripted turn does as it waits, and between two steps: it is heard of, and it hears a request to end.

use serde_json::json;
use wire::Code;
use wire::flow::ToldEnding;

use crate::made::{
    Comes, InMemory, Met, end, given, goes_on, opening, played, report, script, stops, taken,
    waiting,
};

/// A turn that waits is heard of at least once a minute, and learns by it that it is to stop.
///
/// Scenario: a turn waits for 70 seconds, of a server that lets it go on; and for an hour, of one that has it stop at its second report.
///
/// Expected behavior:
/// - the first waits for 30 seconds, for 30 and for 10, with a report that says nothing of what it does between each two, and completes;
/// - the second waits for 30 seconds, reports, and ends as stopped.
#[test]
fn a_turn_that_waits_reports_within_each_minute() {
    let short = InMemory::meeting([goes_on(), goes_on(), goes_on(), taken()]);
    let long = InMemory::meeting([goes_on(), stops(), taken()]);

    let ended = [(70, &short), (3600, &long)]
        .map(|(seconds, outside)| played(&given(), waiting(&[seconds]), outside));

    assert_eq!(ended, [ToldEnding::Completed, ToldEnding::Stopped]);
    assert_eq!(short.waits(), [30, 30, 10]);
    assert_eq!(
        short.calls(),
        [opening(), report(None), report(None), end("completed")]
    );
    assert_eq!(long.waits(), [30]);
    assert_eq!(long.calls(), [opening(), report(None), end("stopped")]);
}

/// A turn whose steps each wait for less than it may be quiet is heard of all the same: what it was quiet for goes over from one step to the next.
///
/// Scenario: a turn is played twice, of a server that lets it go on: by three waits of 30 seconds, and by four of 20.
///
/// Expected behavior:
/// - each completes, and made two reports between its first and its end;
/// - the first made them after 30 and 60 seconds, as its second and its third step began; and the second after 30 and 60 too, so that its second step was cut in two by one.
#[test]
fn a_turn_of_several_short_waits_reports_across_them() {
    let met = [goes_on(), goes_on(), goes_on(), taken()];
    let even = InMemory::meeting(met.clone());
    let uneven = InMemory::meeting(met);

    let ended = [
        ([30, 30, 30].as_slice(), &even),
        (&[20, 20, 20, 20], &uneven),
    ]
    .map(|(seconds, outside)| played(&given(), waiting(seconds), outside));

    assert_eq!(ended, [ToldEnding::Completed; 2]);
    for outside in [&even, &uneven] {
        assert_eq!(
            outside.calls(),
            [opening(), report(None), report(None), end("completed")]
        );
    }
    assert_eq!(even.waits(), [30, 30, 30]);
    assert_eq!(uneven.waits(), [20, 10, 10, 20, 20]);
}

/// A turn that is asked to end as it waits ends as stopped, and its next call tells it.
///
/// Scenario: a turn whose script waits for an hour is asked to end twice: in that wait, and in the rest after its first report, which nothing answered.
///
/// Expected behavior:
/// - each ends as stopped;
/// - its call after its first report is that end, both times.
#[test]
fn a_request_to_end_cuts_a_wait_short() {
    let asked = Comes::AskedInWait(1);
    let waits = InMemory::meeting([goes_on(), taken()]).where_there(asked);
    let rests = InMemory::meeting([Met::Refusal(Code::Away), taken()]).where_there(asked);

    let ended = [&waits, &rests].map(|outside| played(&given(), waiting(&[3600]), outside));

    assert_eq!(ended, [ToldEnding::Stopped; 2]);
    for outside in [&waits, &rests] {
        assert_eq!(outside.calls(), [opening(), end("stopped")]);
    }
}

/// A turn that is asked to end plays no step more, though its script waits for nothing.
///
/// Scenario: a turn is played by a script of three reports, and is asked to end during the call that makes the first of them.
///
/// Expected behavior:
/// - its call after that one is its end, as stopped;
/// - it waited for nothing.
#[test]
fn a_request_to_end_is_heard_between_two_steps() {
    let steps = script(&json!([
        {"step": "report", "doing": "One."},
        {"step": "report", "doing": "Two."},
        {"step": "report", "doing": "Three."},
    ]));
    let met = [goes_on(), goes_on(), taken()];
    let outside = InMemory::meeting(met).where_there(Comes::AskedInCall(2));

    let how = played(&given(), steps, &outside);

    assert_eq!(how, ToldEnding::Stopped);
    assert_eq!(
        outside.calls(),
        [opening(), report(Some("One.")), end("stopped")]
    );
    assert_eq!(outside.waits(), [0; 0]);
}
