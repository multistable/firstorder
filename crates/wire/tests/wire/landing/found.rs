// SPDX-License-Identifier: Apache-2.0
//! What `dev read` answers: each pull asked, as found or not found, written in landing's words and held to its committed contract; and a pull, read from the form that `dev read` takes.

use firstorder_wire::landing::{ForgeAnswers, PullRef};
use firstorder_wire::{Code, Sample};
use serde_json::{Value, json};

use crate::contracts::{DEV_READ, admits, definition, schema};

/// Returns the pull `n` of the samples' repository, as it is written.
fn pull(n: u32) -> Value {
    json!({"repository": "multistable/firstorder", "number": n})
}

/// What the forge answered is written in landing's words: a pull as found with its state beside its other fields, and a pull not found with why, under `why`.
///
/// Scenario: the sample answer is written: an open pull that is a person's draft from a fork with no text, a merged pull and a closed one, each a bot's with a card line in its text; then a pull not found for each failure (of the forge).
///
/// Expected behavior:
/// - it is written as the JSON below: a found pull under `found`, its `state` among its fields and a merged one's `commit` beside it; a pull not found under `not_found`, with its `pull` and its `failure`, whose `why` names the case and whose `until` says when a limit ends;
/// - the committed contract of `dev read` admits it.
#[test]
fn what_the_forge_answered_is_written_in_landings_words() {
    let latest = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
    let text = "Mends the reminder.\n\nCard: FO-12";
    let bots = |n: u32, state: Value| {
        let mut found = json!({
            "pull": pull(n), "draft": false, "latest": latest, "branch": "reminder",
            "fork": false, "author": {"bot": "firstorder"}, "text": text,
        });
        found
            .as_object_mut()
            .unwrap()
            .extend(state.as_object().unwrap().clone());
        json!({"found": found})
    };
    let not_found =
        |n: u32, failure: Value| json!({"not_found": {"pull": pull(n), "failure": failure}});
    let expected = json!([
        {"found": {
            "pull": pull(12), "state": "open", "draft": true, "latest": latest, "branch": "reminder",
            "fork": true, "author": {"person": "ada"}, "text": "",
        }},
        bots(13, json!({"state": "merged", "commit": "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391"})),
        bots(14, json!({"state": "closed"})),
        not_found(15, json!({"why": "missing"})),
        not_found(16, json!({"why": "refused"})),
        not_found(17, json!({"why": "limited", "until": "2026-12-19T08:00:00Z"})),
        not_found(18, json!({"why": "unreachable"})),
        not_found(19, json!({"why": "unreadable"})),
    ]);

    let written = serde_json::to_value(&ForgeAnswers::samples()[0]).unwrap();

    assert_eq!(written, expected);
    assert!(admits(
        &definition(&schema(DEV_READ), "ForgeAnswers"),
        &written
    ));
}

/// The contract of `dev read` takes a failure (of the forge) that a newer program names, and no state (of a pull) but the three, no account but a person's or a bot's, and no repository that is not `owner/name`.
///
/// Scenario: the contract is given a pull not found whose `why` no program knows yet; then a found pull whose state is `locked`, one whose author is an organisation's, one whose repository is `firstorder` alone, and a merged one with no `commit`.
///
/// Expected behavior:
/// - it admits the failure that no program knows;
/// - it refuses each of the four found pulls.
#[test]
fn a_failure_may_grow_and_a_state_an_account_and_a_repository_may_not() {
    let answers = definition(&schema(DEV_READ), "ForgeAnswers");
    let found = |change: &dyn Fn(&mut Value)| {
        let mut written = serde_json::to_value(&ForgeAnswers::samples()[0]).unwrap();
        change(&mut written[1]["found"]);
        written
    };
    let newer = json!([{"not_found": {"pull": pull(15), "failure": {"why": "unsettled"}}}]);

    assert!(admits(&answers, &newer));
    for planted in [
        found(&|pull| {
            pull["state"] = json!("locked");
            pull.as_object_mut().unwrap().remove("commit");
        }),
        found(&|pull| pull["author"] = json!({"organization": "multistable"})),
        found(&|pull| pull["pull"]["repository"] = json!("firstorder")),
        found(&|pull| {
            pull.as_object_mut().unwrap().remove("commit");
        }),
    ] {
        assert!(!admits(&answers, &planted), "{planted}");
    }
}

/// A pull is read from the form it is displayed in, `owner/name#number`, its number from 1 in digits alone, and from no other.
///
/// Scenario: a pull is read from `multistable/firstorder#12`; then from a number of 0, a number with a sign, a number with a space before it, no number, no `#`, and a repository with no owner.
///
/// Expected behavior:
/// - the first is the pull 12 of `multistable/firstorder`, and is displayed as it was written;
/// - each other is refused with `bad_ref`.
#[test]
fn a_pull_is_read_as_it_is_displayed() {
    let pull: PullRef = "multistable/firstorder#12".parse().unwrap();

    assert_eq!(
        (pull.repository.as_str(), pull.number.get()),
        ("multistable/firstorder", 12)
    );
    assert_eq!(pull.to_string(), "multistable/firstorder#12");
    for text in [
        "multistable/firstorder#0",
        "multistable/firstorder#+12",
        "multistable/firstorder# 12",
        "multistable/firstorder#",
        "multistable/firstorder",
        "firstorder#12",
    ] {
        assert_eq!(
            text.parse::<PullRef>().unwrap_err().code(),
            Code::BadRef,
            "{text}"
        );
    }
}
