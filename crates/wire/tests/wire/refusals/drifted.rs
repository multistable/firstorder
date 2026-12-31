// SPDX-License-Identifier: Apache-2.0
//! The refusals of what a replay found, `drifted` and the `bug` that names each line that does not read, and the answer that they stand beside, `Replayed`, each written as the contract of `dev replay` says.

use firstorder_wire::board::{GREATEST_EXACT, ReplayFound, Replayed};
use firstorder_wire::{Code, Envelope, NextAction, Refusal, Sample};
use serde_json::{Value, json};

use crate::contracts::{DEV_REPLAY, admits, schema};

/// A replay that found nothing amiss refuses nothing; one that found cards that drifted names each by its organisation and its id, beside its counts; and one that met a line that does not read is a `bug`, which names each such line, and each card that drifted beside it.
///
/// Scenario: the refusal is asked of what a replay found of 2 organisations and of 3 cards of 12 lines, 1 of them left unfolded: nothing; two cards that drifted, and the first of them alone; two lines that do not read, of which one names no card and holds no number, and the second of them alone; and all four.
///
/// Expected behavior:
/// - nothing gives no refusal;
/// - cards alone give `drifted`, of the class `invalid`, and a line `bug`, of the class `bug`, none to be tried again;
/// - each message says how many cards differ and how many lines do not read, and that `details` says which;
/// - the `details` are the four counts under the answer's names, and the cards and the lines, each in the order given and with its organisation; a line says its number, its card and its kind, and leaves out the first two where it has none; and where there is no card, or no line, neither is named.
#[test]
fn a_replay_that_drifted_is_refused_with_each_card_by_its_id() {
    let [cards, lines, both, _, _] = ReplayFound::samples().try_into().unwrap();
    let nothing = ReplayFound {
        drifted: Vec::new(),
        ..cards.clone()
    };
    let mut card = cards.clone();
    card.drifted.truncate(1);
    let mut line = lines.clone();
    line.unread.remove(0);

    let refused = [card, cards, line, lines, both]
        .map(|found| serde_json::to_value(found.refusal().unwrap()).unwrap());

    assert_eq!(nothing.refusal(), None);
    let drifted = json!([
        {"organisation": "acme", "card": "00000000-0000-0000-0000-000000000001"},
        {"organisation": "acme", "card": "00000000-0000-0000-0000-000000000002"},
    ]);
    let numbered = json!({
        "organisation": "acme",
        "seq": 3,
        "card": "00000000-0000-0000-0000-000000000003",
        "kind": "card.created",
    });
    let unread = json!([{"organisation": "acme", "kind": "org.created"}, numbered]);
    let differs = "1 card as kept differs from the fold of its lines";
    let differ = "2 cards as kept differ from the fold of their lines";
    let one = "1 line does not read";
    let two = "2 lines do not read";
    let each = [
        (
            "drifted",
            "invalid",
            differs.to_owned(),
            json!({"drifted": [drifted[0]]}),
        ),
        (
            "drifted",
            "invalid",
            differ.to_owned(),
            json!({"drifted": drifted}),
        ),
        ("bug", "bug", one.to_owned(), json!({"unread": [numbered]})),
        ("bug", "bug", two.to_owned(), json!({"unread": unread})),
        (
            "bug",
            "bug",
            format!("{two}, and {differ}"),
            json!({"drifted": drifted, "unread": unread}),
        ),
    ];
    for (refused, (code, class, said, details)) in refused.into_iter().zip(each) {
        assert_eq!(refused, written(code, class, &said, details));
    }
}

/// Returns the refusal of `code`, of the class `class`, as it is written of what a sample's replay found: its message says `said`, and its `details` are the sample's counts beside `details`.
fn written(code: &str, class: &str, said: &str, mut details: Value) -> Value {
    for (name, count) in [
        ("organisations", 2),
        ("cards", 3),
        ("lines", 12),
        ("newer", 1),
    ] {
        details[name] = json!(count);
    }
    json!({
        "code": code,
        "class": class,
        "message": format!(
            "{said}; `details` says which, each with its organisation, beside the replay's counts."
        ),
        "retryable": false,
        "details": details,
    })
}

/// A replay that found a log whose chain is broken is refused as one that found a card that drifted is, naming the log by its organisation, the first line where its chain is broken, and how; and one that met a line that does not read names such a log beside it.
///
/// Scenario: the refusal is asked of what a replay found of 2 organisations and of 3 cards of 12 lines, 1 of them left unfolded: a log whose chain is broken; it and another; and both beside two cards that drifted and two lines that do not read.
///
/// Expected behavior:
/// - the logs alone give `drifted`, of the class `invalid`, and beside the lines `bug`, of the class `bug`, none to be tried again;
/// - each message says how many logs' chains are broken, the last after how many lines do not read and how many cards differ, and that `details` says which;
/// - the `details` are the four counts and the logs, each with its organisation, the number of a line and how, in the order given, and the cards and the lines where there are any.
#[test]
fn a_replay_that_found_a_broken_chain_is_refused_with_each_log_by_its_first_line() {
    let [_, _, both, logs, every] = ReplayFound::samples().try_into().unwrap();
    let mut log = logs.clone();
    log.broken.truncate(1);
    let beside = serde_json::to_value(&both).unwrap();

    let refused =
        [log, logs, every].map(|found| serde_json::to_value(found.refusal().unwrap()).unwrap());

    let broken = json!([
        {"organisation": "acme", "seq": 7, "how": "digest"},
        {"organisation": "beta", "seq": 12, "how": "head"},
    ]);
    let all = "2 lines do not read, 2 cards as kept differ from the fold of their lines, and 2 logs' chains are broken";
    assert_eq!(
        refused,
        [
            written(
                "drifted",
                "invalid",
                "1 log's chain is broken",
                json!({"broken": [broken[0]]}),
            ),
            written(
                "drifted",
                "invalid",
                "2 logs' chains are broken",
                json!({"broken": broken}),
            ),
            written(
                "bug",
                "bug",
                all,
                json!({
                    "drifted": beside["drifted"],
                    "broken": broken,
                    "unread": beside["unread"],
                }),
            ),
        ]
    );
}

/// A count is at most 2^53 − 1, as a line's number is, so that every reader of JSON holds it exactly.
///
/// Scenario: a replay is made with each count at 2^53 − 1, and then with each in turn one past it.
///
/// Expected behavior:
/// - the first is a replay;
/// - each of the others is none.
#[test]
fn a_count_past_the_greatest_exact_number_is_no_replay() {
    let most = GREATEST_EXACT;
    let past = GREATEST_EXACT + 1;

    assert!(Replayed::new(most, most, most, most).is_some());
    for (organisations, cards, lines, newer) in [
        (past, 0, 0, 0),
        (0, past, 0, 0),
        (0, 0, past, 0),
        (0, 0, 0, past),
    ] {
        assert_eq!(
            Replayed::new(organisations, cards, lines, newer),
            None,
            "{organisations} {cards} {lines} {newer}"
        );
    }
}

/// What `dev replay` answers, and what it refuses of what it found, are written as its contract says, which states the refusal's `details` and takes a newer field beside them; and a `bug` of another sort, which names no line, keeps details of its own.
///
/// Scenario: the sample answer is written in an envelope, and so are the refusals of a replay that found two cards that drifted, of one that met two lines that do not read too, and of one that found two logs whose chains are broken, and a `bug` that names its database alone. Then the answer is planted with a count missing and with one past 2^53 − 1; the first refusal with no `details`, with no list of cards, with its list of cards empty, with a count missing, with a card that is no id and with one of no organisation; the second with its list of lines empty, with a line of no kind and with one whose number is 0; and the third with no list of logs, with that list empty, and with a log of no line. Then the answer and the refusals are each given a field that no program knows, and a log a way of being broken that none knows.
///
/// Expected behavior:
/// - the answer and the four refusals are admitted;
/// - each planted value is refused;
/// - each newer value is admitted.
#[test]
fn the_answer_and_the_refusal_of_a_replay_are_written_as_its_contract_says() {
    let contract = schema(DEV_REPLAY);
    let command = "firstorder dev replay";
    let replayed = Replayed::samples().remove(0);
    let answer = serde_json::to_value(Envelope::answered(command, replayed, Vec::new())).unwrap();
    let refused = |refusal: Refusal| {
        let describe = NextAction::literal("firstorder describe", "Say what the program is.");
        let fix = "Stop acting on the cards named.";
        let envelope = Envelope::<Replayed>::refused(command, refusal, fix, vec![describe]);
        serde_json::to_value(envelope).unwrap()
    };
    let [cards, _, both, logs, _] = ReplayFound::samples().try_into().unwrap();
    let drifted = refused(cards.refusal().unwrap());
    let unread = refused(both.refusal().unwrap());
    let broken = refused(logs.refusal().unwrap());
    let other = Refusal::new(Code::Bug, "The replay did not run.")
        .with_shape(&json!({"database": "db.example/firstorder"}));
    let changed = |value: &Value, pointer: &str, by: Value| {
        let mut changed = value.clone();
        *changed.pointer_mut(pointer).unwrap() = by;
        changed
    };
    let without = |value: &Value, pointer: &str| {
        let mut without = value.clone();
        let (parent, field) = pointer.rsplit_once('/').unwrap();
        without
            .pointer_mut(parent)
            .unwrap()
            .as_object_mut()
            .unwrap()
            .remove(field);
        without
    };
    let beside = |value: &Value, pointer: &str, field: &str, by: Value| {
        let mut beside = value.clone();
        beside
            .pointer_mut(pointer)
            .unwrap()
            .as_object_mut()
            .unwrap()
            .insert(field.to_owned(), by);
        beside
    };

    for written in [&answer, &drifted, &unread, &broken, &refused(other)] {
        assert!(admits(&contract, written), "{written}");
    }
    for planting in [
        without(&answer, "/result/organisations"),
        without(&answer, "/result/lines"),
        changed(&answer, "/result/cards", json!(GREATEST_EXACT + 1)),
        without(&drifted, "/error/details"),
        without(&drifted, "/error/details/drifted"),
        changed(&drifted, "/error/details/drifted", json!([])),
        without(&drifted, "/error/details/newer"),
        changed(&drifted, "/error/details/drifted/0/card", json!("no id")),
        without(&drifted, "/error/details/drifted/0/organisation"),
        changed(&unread, "/error/details/unread", json!([])),
        without(&unread, "/error/details/unread/0/kind"),
        changed(&unread, "/error/details/unread/1/seq", json!(0)),
        without(&broken, "/error/details/broken"),
        changed(&broken, "/error/details/broken", json!([])),
        without(&broken, "/error/details/broken/0/seq"),
    ] {
        assert!(!admits(&contract, &planting), "{planting}");
    }
    for newer in [
        beside(&answer, "/result", "folded_twice", json!(0)),
        beside(&drifted, "/error/details", "differs", json!({})),
        beside(&unread, "/error/details/unread/0", "why", json!("spoilt")),
        changed(&broken, "/error/details/broken/0/how", json!("newer")),
    ] {
        assert!(admits(&contract, &newer), "{newer}");
    }
}
