// SPDX-License-Identifier: Apache-2.0
//! A pull as the forge was read, written in landing's words and read back.

use firstorder_wire::landing::{NamedStatus, PullRead, StatusState};
use firstorder_wire::{Open, Sample};
use serde_json::json;

/// A pull as read is written in landing's words: its repository and number, its state beside them, and of an open pull each field that a law reads; each sample reads back as it was written.
///
/// Scenario: the samples of a pull as read are written, and read back: an open one whose statuses have each state, with a thread and a dismissed request for changes; one whose dismissal the forge did not say; a merged one; and a closed one.
///
/// Expected behavior:
/// - the open one is written as the JSON below, a run that has not finished with no time;
/// - the one whose dismissal is unsaid writes no `dismissal`, the merged one is its pull and `"state": "merged"`, and the closed one `"state": "closed"`;
/// - each reads back as the same sample.
#[test]
fn a_pull_as_read_is_written_in_landings_words() {
    let samples = PullRead::samples();
    let written: Vec<_> = samples
        .iter()
        .map(|read| serde_json::to_value(read).unwrap())
        .collect();
    let at = "2026-12-19T08:00:00Z";
    let ada = json!({"person": "ada"});

    assert_eq!(
        written[0],
        json!({
            "pull": {"repository": "multistable/firstorder", "number": 12},
            "state": "open",
            "author": {"bot": "firstorder"},
            "draft": false,
            "fork": false,
            "base": "main",
            "main": "main",
            "behind": 3,
            "conflict": false,
            "statuses": [
                {"name": "ci-ok", "state": "pending"},
                {"name": "ci-ok", "state": "passed", "at": at},
                {"name": "ci-ok", "state": "skipped", "at": at},
                {"name": "ci-ok", "state": "cancelled", "at": at},
                {"name": "ci-ok", "state": "failed", "at": at},
            ],
            "threads": [{"by": ada}],
            "reviews": [
                {"by": ada, "said": "changes_asked"},
                {"by": ada, "said": "dismissed", "dismissal": {"was": "changes_asked", "by": ada, "rights": "write"}},
            ],
        })
    );
    assert_eq!(
        written[1]["reviews"],
        json!([{"by": ada, "said": "dismissed"}])
    );
    assert_eq!(
        written[2],
        json!({"pull": {"repository": "multistable/firstorder", "number": 12}, "state": "merged"})
    );
    assert_eq!(written[3]["state"], json!("closed"));
    for (sample, value) in samples.iter().zip(written) {
        assert_eq!(&serde_json::from_value::<PullRead>(value).unwrap(), sample);
    }
}

/// A state of a status that the program does not know is kept as it came, and written back the same.
///
/// Scenario: a run of `ci-ok` whose state is `stale` is read, and written.
///
/// Expected behavior:
/// - its state is unknown, holding `stale`;
/// - it is written back as it came.
#[test]
fn a_state_that_the_program_does_not_know_is_kept_as_it_came() {
    let run = json!({"name": "ci-ok", "state": "stale"});

    let read: NamedStatus = serde_json::from_value(run.clone()).unwrap();

    assert_eq!(read.state, Open::<StatusState>::Unknown(json!("stale")));
    assert_eq!(serde_json::to_value(&read).unwrap(), run);
}
