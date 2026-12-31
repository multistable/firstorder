// SPDX-License-Identifier: Apache-2.0
//! What a scripted turn plays: the script that the program carries, and what a script's file may hold.

use std::num::NonZeroU32;

use firstorder_turn::{Script, Step, play};
use serde_json::json;
use wire::board::Seconds;
use wire::flow::ToldEnding;

use crate::made::{
    InMemory, SENTENCE, end, given, goes_on, opening, played, report, script, taken,
};

/// A turn that is played by the script that the program carries says that no agent runs, claims no work and no spend, and waits for nothing.
///
/// Scenario: a turn is played by that script, of a server that lets it go on at each report and takes its end.
///
/// Expected behavior:
/// - it says one line, the sentence that no agent runs;
/// - its calls are a report that is the same sentence, two that a script plays this, and its end as completed, each with nothing spent;
/// - it waited for nothing.
#[test]
fn the_carried_script_says_that_no_agent_runs_and_claims_no_work() {
    let outside = InMemory::meeting([goes_on(), goes_on(), goes_on(), taken()]);
    let mut said = Vec::new();

    let how = play(&given(), Ok(Script::default()), &outside, &mut said).unwrap();

    assert_eq!(how, ToldEnding::Completed);
    assert_eq!(String::from_utf8(said).unwrap(), format!("{SENTENCE}\n"));
    assert_eq!(
        outside.calls(),
        [
            opening(),
            report(Some("A script plays this, step 1 of 2.")),
            report(Some("A script plays this, step 2 of 2.")),
            end("completed"),
        ]
    );
    assert_eq!(outside.waits(), [0; 0]);
}

/// A script's steps are played in their order, after a first report that no script writes: that no agent runs.
///
/// Scenario: a turn is played by a script of three steps: a report that says that work was done, a wait of 5 seconds, and another report.
///
/// Expected behavior:
/// - its first report is the sentence that no agent runs;
/// - its calls after it are the two reports of the script in their order, as they are written, and its end as completed;
/// - it waited for the 5 seconds.
#[test]
fn a_scripts_steps_are_played_in_order() {
    let outside = InMemory::meeting([goes_on(), goes_on(), goes_on(), taken()]);
    let steps = script(&json!([
        {"step": "report", "doing": "The change is written and its tests pass."},
        {"step": "wait", "seconds": 5},
        {"step": "report", "doing": "Two."},
    ]));

    let how = played(&given(), steps, &outside);

    assert_eq!(how, ToldEnding::Completed);
    assert_eq!(
        outside.calls(),
        [
            opening(),
            report(Some("The change is written and its tests pass.")),
            report(Some("Two.")),
            end("completed"),
        ]
    );
    assert_eq!(outside.waits(), [5]);
}

/// A script that does not read fails its turn, and none of it is played.
///
/// Scenario: a script's file holds a report and then the step `proof`, which this program does not know; the turn is played with why it does not read in the script's place.
///
/// Expected behavior:
/// - the script does not read, for a reason that names the step;
/// - the turn's calls are its first report and its end as failed;
/// - it says the sentence that no agent runs, and then the reason.
#[test]
fn a_script_with_a_step_that_is_not_known_fails_its_turn_unplayed() {
    let text = r#"{"steps": [{"step": "report", "doing": "One."}, {"step": "proof"}]}"#;
    let outside = InMemory::meeting([goes_on(), taken()]);
    let mut said = Vec::new();

    let why = Script::read(text.as_bytes()).unwrap_err().to_string();
    let how = play(&given(), Err(why.clone()), &outside, &mut said).unwrap();

    assert!(why.contains("`proof`"), "{why}");
    assert_eq!(how, ToldEnding::Failed);
    assert_eq!(outside.calls(), [opening(), end("failed")]);
    assert_eq!(
        String::from_utf8(said).unwrap(),
        format!("{SENTENCE}\n{why}\n")
    );
}

/// A script's file holds steps alone, each whole, and what it may not hold is refused before any is played.
///
/// Scenario: the texts of six files are read: one of a report and a wait; one with no step; one with a field beside its steps; one with a report that says more than it may, 201 characters; one with a wait of no time; and one with a wait that has another field.
///
/// Expected behavior:
/// - the first reads as its two steps, and the second as none;
/// - each of the others does not read.
#[test]
fn a_script_reads_whole_or_not_at_all() {
    let read = |text: String| Script::read(text.as_bytes());
    let long = "a".repeat(201);

    let two = r#"{"steps": [{"step": "report", "doing": "One."}, {"step": "wait", "seconds": 9}]}"#;
    let two = read(two.to_owned()).unwrap();
    let none = read(r#"{"steps": []}"#.to_owned()).unwrap();
    let refused = [
        r#"{"steps": [], "later": 1}"#.to_owned(),
        format!(r#"{{"steps": [{{"step": "report", "doing": "{long}"}}]}}"#),
        r#"{"steps": [{"step": "wait", "seconds": 0}]}"#.to_owned(),
        r#"{"steps": [{"step": "wait", "seconds": 9, "for": "news"}]}"#.to_owned(),
    ];

    let doing = "One.".to_owned().try_into().unwrap();
    let seconds = Seconds::new(NonZeroU32::new(9).unwrap());
    assert_eq!(two.steps, [Step::Report { doing }, Step::Wait { seconds }]);
    assert_eq!(none.steps, []);
    for text in refused {
        assert!(read(text.clone()).is_err(), "{text}");
    }
}
