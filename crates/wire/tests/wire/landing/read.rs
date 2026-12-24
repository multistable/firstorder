// SPDX-License-Identifier: Apache-2.0
//! A pull as the forge was read, written in landing's words and read back.

use firstorder_wire::landing::{FileEdit, PullFile, PullRead, StatusRun, StatusState};
use firstorder_wire::{Open, Sample};
use serde_json::{Value, json};

/// A pull as read is written in landing's words: its repository and number, its state beside them, and of an open pull each field that a law reads; each sample reads back as it was written.
///
/// Scenario: the samples of a pull as read are written, and read back: an open one whose statuses have each state, with a thread, a dismissed request for changes, and its files, a modified one, a removed one, a renamed one with nothing to show and an added one whose text the forge left out; one whose dismissal the forge did not say, and whose files were not read; a merged one whose merge's commit reported one status; and a closed one.
///
/// Expected behavior:
/// - the open one is written as the JSON below, its latest commit by its id, a run that has not finished with no time, a file that was not renamed with no `was`, and the file whose text was left out with no `patch`;
/// - the one whose dismissal is unsaid writes no `dismissal`, and no `files`; the merged one is its pull, `"state": "merged"` and the statuses of its merge's commit, and the closed one `"state": "closed"`;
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
            "latest": "4b825dc642cb6eb9a060e54bf8d69288fbee4904",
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
            "files": {
                "listed": [
                    {"path": "src/lib.rs", "edit": "modified", "patch": "@@ -1 +1 @@\n-old\n+new"},
                    {"path": "tests/old.rs", "edit": "removed", "patch": "@@ -1 +0,0 @@\n-old"},
                    {"path": "src/new.rs", "was": "src/old.rs", "edit": "renamed", "patch": ""},
                    {"path": "logo.png", "edit": "added"},
                ],
                "whole": true,
            },
        })
    );
    assert_eq!(
        written[1]["reviews"],
        json!([{"by": ada, "said": "dismissed"}])
    );
    assert_eq!(written[1].get("files"), None);
    assert_eq!(
        written[2],
        json!({
            "pull": {"repository": "multistable/firstorder", "number": 12},
            "state": "merged",
            "statuses": [{"name": "apply/production", "state": "passed", "at": at}],
        })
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

    let read: StatusRun = serde_json::from_value(run.clone()).unwrap();

    assert_eq!(read.state, Open::<StatusState>::Unknown(json!("stale")));
    assert_eq!(serde_json::to_value(&read).unwrap(), run);
}

/// An edit (of a file) that the program does not know is kept as it came, and written back the same; a file's path is never empty.
///
/// Scenario: a file `src/lib.rs` whose edit is `merged` is read, and written; then a file whose path is empty is read.
///
/// Expected behavior:
/// - the first file's edit is unknown, holding `merged`, and the file is written back as it came;
/// - the second is refused, saying that a file's path is never empty.
#[test]
fn an_edit_that_the_program_does_not_know_is_kept_as_it_came() {
    let file = json!({"path": "src/lib.rs", "edit": "merged", "patch": ""});
    let empty = json!({"path": "", "edit": "added"});

    let read: PullFile = serde_json::from_value(file.clone()).unwrap();
    let refused = serde_json::from_value::<PullFile>(empty).unwrap_err();

    assert_eq!(read.edit, Open::<FileEdit>::Unknown(json!("merged")));
    assert_eq!(serde_json::to_value(&read).unwrap(), file);
    assert!(
        refused
            .to_string()
            .contains("A file's path is never empty."),
        "{refused}"
    );
}

/// Returns the JSON pointer of each object at or below `value`, which is at `at`.
fn objects(value: &Value, at: &str) -> Vec<String> {
    match value {
        Value::Object(fields) => std::iter::once(at.to_owned())
            .chain(
                fields
                    .iter()
                    .flat_map(|(key, inner)| objects(inner, &format!("{at}/{key}"))),
            )
            .collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .flat_map(|(index, inner)| objects(inner, &format!("{at}/{index}")))
            .collect(),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => Vec::new(),
    }
}

/// Each shape of a pull as read refuses a key that it does not know, so that a misspelt key, as a run's time written under another name, never reads as one left out.
///
/// Scenario: in each object of each sample of a pull as read, written, the key `planted` is put in turn, and the pull is read: the read itself, its pull's name, each account, each run, the thread, each review, the dismissal, the list of files and each file.
///
/// Expected behavior:
/// - each planting is refused;
/// - the four samples hold 21, 12, 3 and 2 such objects.
#[test]
fn each_shape_of_a_pull_as_read_refuses_a_key_that_it_does_not_know() {
    let mut counted = Vec::new();

    for sample in PullRead::samples() {
        let written = serde_json::to_value(&sample).unwrap();
        let found = objects(&written, "");
        for pointer in &found {
            let mut planted = written.clone();
            planted
                .pointer_mut(pointer)
                .unwrap()
                .as_object_mut()
                .unwrap()
                .insert("planted".to_owned(), json!(true));
            assert!(
                serde_json::from_value::<PullRead>(planted).is_err(),
                "{pointer}"
            );
        }
        counted.push(found.len());
    }

    assert_eq!(counted, [21, 12, 3, 2]);
}

/// An open pull's latest commit and a merged pull's statuses are never left out, so that a read from a reader that did not say them is refused rather than read as a commit unknown or as no status reported.
///
/// Scenario: the sample open pull is read without its `latest`; the sample merged pull without its `statuses`; and then the merged pull with no status, written as an empty list.
///
/// Expected behavior:
/// - the first two are refused, each naming the key that is missing;
/// - the third is read, a merged pull with no status.
#[test]
fn an_open_pulls_commit_and_a_merged_pulls_statuses_are_never_left_out() {
    let samples = PullRead::samples();
    let mut open = serde_json::to_value(&samples[0]).unwrap();
    let mut merged = serde_json::to_value(&samples[2]).unwrap();
    open.as_object_mut().unwrap().remove("latest");
    merged.as_object_mut().unwrap().remove("statuses");
    let none = json!({
        "pull": {"repository": "multistable/firstorder", "number": 12},
        "state": "merged",
        "statuses": [],
    });

    for (read, key) in [(open, "`latest`"), (merged, "`statuses`")] {
        let refused = serde_json::from_value::<PullRead>(read).unwrap_err();
        assert!(refused.to_string().contains(key), "{refused}");
    }
    assert!(matches!(
        serde_json::from_value::<PullRead>(none).unwrap(),
        PullRead::Merged { pull: _, statuses } if statuses.is_empty()
    ));
}
