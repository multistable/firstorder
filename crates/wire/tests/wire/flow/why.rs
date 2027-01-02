// SPDX-License-Identifier: Apache-2.0
//! Why a card waits, as it is told, against `contracts/card-why.json`.

use firstorder_wire::flow::{
    AttemptIs, AttemptTold, CardWhy, DoingTold, StateCode, Station, WaitsOn,
};
use firstorder_wire::{Open, Sample};
use serde_json::{Value, json};

use crate::contracts::{CARD_WHY, admits, definition, schema};

/// Why a card waits is one object, whose words are those of the contract, and which leaves out what does not hold of the card.
///
/// Scenario: the three samples are written, checked against the object that the contract defines, and read again: a card that a tag of the policy holds, one that the program is late with, and one that is closed.
///
/// Expected behavior:
/// - each is admitted, and reads back as it was;
/// - the first is what this test writes out, with no `attempt`;
/// - the second holds no `policy`, and its `since` no `line`;
/// - the third holds no `station`, no `waits_on`, no `policy` and no `attempt`.
#[test]
fn why_a_card_waits_leaves_out_what_does_not_hold_of_the_card() {
    let shape = definition(&schema(CARD_WHY), "CardWhy");
    let samples = CardWhy::samples();

    let written: Vec<Value> = samples
        .iter()
        .map(|why| serde_json::to_value(why).unwrap())
        .collect();

    for (why, written) in samples.iter().zip(&written) {
        assert!(admits(&shape, written), "{written}");
        assert_eq!(
            serde_json::from_value::<CardWhy>(written.clone()).unwrap(),
            *why
        );
    }
    let [held, late, closed] = written.as_slice() else {
        panic!("three samples: {written:?}");
    };
    assert_eq!(
        *held,
        json!({
            "station": "build",
            "code": "paused",
            "says": "Why this card waits, in one sentence.",
            "waits_on": "engineer",
            "policy": {"key": "paused", "number": 1},
            "since": {"at": held["since"]["at"], "line": 12},
            "now": held["since"]["at"],
            "revision": 7,
        })
    );
    assert_eq!((&late["code"], late.get("policy")), (&json!("late"), None));
    assert_eq!(late["since"].get("line"), None);
    assert_eq!(closed["code"], "closed");
    for absent in ["station", "waits_on", "policy", "attempt"] {
        assert_eq!(closed.get(absent), None, "{closed}");
    }
}

/// What is told of an attempt is one object, which holds no field for what was not heard of the attempt, and no mark for words that hide nothing.
///
/// Scenario: the two samples of what is told of an attempt are written, checked against the object that the contract defines, and read again: one that runs and says what it does, and one that no pool has claimed; and so is the first with words that hide nothing.
///
/// Expected behavior:
/// - each is admitted, and reads back as it was;
/// - each is what this test writes out: the second its two numbers and where it is, and no more; and the third's words with no `says_hides`.
#[test]
fn an_attempt_is_told_with_nothing_that_was_not_heard_of_it() {
    let shape = definition(&schema(CARD_WHY), "AttemptTold");
    let mut told = AttemptTold::samples();
    let plain = DoingTold {
        says: "Reading the code.".to_owned(),
        says_hides: false,
        since: told[0].reported_at.unwrap(),
    };
    told.push(AttemptTold {
        doing: Some(plain),
        ..told[0].clone()
    });

    let written: Vec<Value> = told.iter().map(|told| json!(told)).collect();

    for (told, written) in told.iter().zip(&written) {
        assert!(admits(&shape, written), "{written}");
        let read: AttemptTold = serde_json::from_value(written.clone()).unwrap();
        assert_eq!(read, *told);
    }
    let at = &written[0]["reported_at"];
    let started = |doing: Value| json!({"turn": 1, "attempt": 1, "is": "started", "reported_at": at, "silent_at": at, "doing": doing});
    assert_eq!(
        written,
        [
            started(json!({"says": "Reading the code.\u{e0041}", "says_hides": true, "since": at})),
            json!({"turn": 1, "attempt": 1, "is": "offered"}),
            started(json!({"says": "Reading the code.", "since": at})),
        ]
    );
}

/// The answer of a program from before the attempt was told reads, as one that says nothing of an attempt, of its own time and of the card's revision.
///
/// Scenario: an answer of that program is read, as this test writes it out.
///
/// Expected behavior:
/// - it reads, with no time of its own, no revision and no attempt, and is written again as it came.
#[test]
fn an_older_programs_answer_reads_with_nothing_of_an_attempt() {
    let came = json!({
        "station": "build",
        "code": "at_work",
        "says": "Why this card waits, in one sentence.",
        "waits_on": "program",
        "since": {"at": "2026-12-20T10:00:00Z"},
    });

    let why: CardWhy = serde_json::from_value(came.clone()).unwrap();

    assert_eq!((why.now, why.revision, &why.attempt), (None, None, &None));
    assert_eq!(json!(why), came);
}

/// A station, a state and a role that a newer program tells are kept as they came, so that an older client still shows the sentence beside them.
///
/// Scenario: the sample of a card whose turn runs is written, and read with its station, its code, whom it waits on and where the turn's attempt is each replaced by a word that this program does not know.
///
/// Expected behavior:
/// - each is read as the word that came, and the contract admits the whole.
#[test]
fn a_word_that_a_newer_program_tells_is_kept_as_it_came() {
    let shape = definition(&schema(CARD_WHY), "CardWhy");
    let mut told = serde_json::to_value(CardWhy::samples().remove(1)).unwrap();
    told["station"] = json!("review");
    told["code"] = json!("spent");
    told["waits_on"] = json!("member");
    told["attempt"]["is"] = json!("waking");

    let why: CardWhy = serde_json::from_value(told.clone()).unwrap();

    assert!(admits(&shape, &told), "{told}");
    assert_eq!(why.station, Some(newer::<Station>("review")));
    assert_eq!(why.code, newer::<StateCode>("spent"));
    assert_eq!(why.waits_on, Some(newer::<WaitsOn>("member")));
    let attempt = why.attempt.unwrap();
    assert_eq!(attempt.is, newer::<AttemptIs>("waking"));
}

/// Returns the word `word` of a set that a newer program added to, as a reader keeps it.
fn newer<T>(word: &str) -> Open<T> {
    Open::Unknown(json!(word))
}
