// SPDX-License-Identifier: Apache-2.0
//! What a scripted turn does as it waits: it is heard of, and it hears a request to end.

use wire::Code;
use wire::flow::ToldEnding;

use crate::made::{InMemory, Met, end, given, goes_on, played, report, stops, taken, waiting};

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
        .map(|(seconds, outside)| played(&given(), waiting(seconds), outside));

    assert_eq!(ended, [ToldEnding::Completed, ToldEnding::Stopped]);
    assert_eq!(short.waits(), [30, 30, 10]);
    assert_eq!(
        short.calls(),
        [report(None), report(None), report(None), end("completed")]
    );
    assert_eq!(long.waits(), [30]);
    assert_eq!(long.calls(), [report(None), report(None), end("stopped")]);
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
    let waits = InMemory::meeting([goes_on(), taken()]).asking_in_the_first_wait();
    let rests = InMemory::meeting([Met::Refusal(Code::Away), taken()]).asking_in_the_first_wait();

    let ended = [&waits, &rests].map(|outside| played(&given(), waiting(3600), outside));

    assert_eq!(ended, [ToldEnding::Stopped; 2]);
    for outside in [&waits, &rests] {
        assert_eq!(outside.calls(), [report(None), end("stopped")]);
    }
}
