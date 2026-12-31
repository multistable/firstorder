// SPDX-License-Identifier: Apache-2.0
//! `ask show`: the ask that it picks out of its card's view, what it prints of one that is settled, the line that it offers to answer it, and an ask that it does not find.

use client::testing::{Answering, response};
use firstorder_cli::takes;
use firstorder_cli::testing::{next_lines, words};
use serde_json::{Value, json};
use wire::board::CardView;
use wire::{Envelope, Sample};

use crate::cards::answered;

/// The id of the ask that each line here names.
const ASK: &str = "0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f";

/// Returns [`ASK`] as a card's view holds it, open and in full: of the kind `kind`, with the options of the keys `options`.
fn ask(kind: &str, options: &[&str]) -> Value {
    let options: Vec<Value> = options
        .iter()
        .map(|key| json!({"key": key, "text": "An answer."}))
        .collect();
    json!({
        "ask": ASK,
        "to": "reporter",
        "private": false,
        "put": {
            "ask": ASK,
            "kind": kind,
            "to": "reporter",
            "private": false,
            "question": "Keep the column?",
            "options": options,
            "reversible": true,
            "blocking": false,
            "need": "product_decision",
        },
        "asker": "00000000-0000-0000-0000-000000000005",
    })
}

/// Returns the server that answers the sample card with the ask `held` after those of its own.
fn holding(held: Value) -> Answering {
    let mut view = json!(CardView::sample());
    view["asks"].as_array_mut().unwrap().push(held);
    let answered = Envelope::answered("card", view, Vec::new());
    let body = serde_json::to_vec(&answered).unwrap();
    Answering::new(vec![Ok(response(body))])
}

/// `ask show` reads the card once and prints the one ask that it names, as the server wrote it, a field and a kind of a newer server among it.
///
/// Scenario: `ask show ABC-1` runs with an ask that the card holds after others, of the kind `poll` and with a field `mood`.
///
/// Expected behavior:
/// - its one call reads the card;
/// - it exits 0 and prints the ask alone, as it was written, with the card and the ask as its arguments;
/// - it offers `card show` of the card alone, since how such a kind is answered is not known.
#[test]
fn one_ask_is_printed_as_the_server_wrote_it() {
    let mut newer = ask("poll", &["keep"]);
    newer["mood"] = json!("urgent");
    let server = holding(newer.clone());

    let (exit, said) = answered(&format!("ask show ABC-1 --ask {ASK}"), &server);

    assert_eq!(server.calls(), [json!({"read": "ABC-1"})]);
    assert_eq!(exit, 0, "{said}");
    assert_eq!(said["command"], "firstorder ask show");
    assert_eq!(said["args"], json!({"card": "ABC-1", "ask": ASK}));
    assert_eq!(said["result"], newer);
    assert_eq!(next_lines(&said), ["firstorder card show ABC-1"]);
}

/// An ask that is settled is printed with who settled it, when and every word that was said, none cut and none changed, as a comment's words are.
///
/// Scenario: `ask show ABC-1` runs with an ask that was answered by an option and by words of 262144 bytes, as many as the whole body of a request holds, which end in a tag character; and with one that was withdrawn for a reason.
///
/// Expected behavior:
/// - each exits 0 and prints the ask as it was written, who settled it, when, and the words or the reason, whole;
/// - each offers `card show` of the card alone, since nothing answers an ask that is settled.
#[test]
fn a_settled_ask_is_printed_with_every_word_that_was_said() {
    let settled = |how: Value| {
        let mut held = ask("question", &["keep"]);
        held["settled_by"] = json!("00000000-0000-0000-0000-000000000003");
        held["settled_at"] = json!("2026-12-19T10:00:00Z");
        held.as_object_mut()
            .unwrap()
            .extend(how.as_object().unwrap().clone());
        held
    };
    let tag = '\u{e0041}';
    let words = format!("{}{tag}", "w".repeat(262_144 - tag.len_utf8()));
    for held in [
        settled(json!({
            "settled": "answered",
            "option": "keep",
            "words": words,
            "settled_hides": true,
        })),
        settled(json!({"settled": "withdrawn", "reason": "The schema answers it."})),
    ] {
        let line = format!("ask show ABC-1 --ask {ASK}");
        let (exit, said) = answered(&line, &holding(held.clone()));

        assert_eq!(exit, 0, "{}", said["error"]);
        assert_eq!(said["result"], held);
        assert_eq!(next_lines(&said), ["firstorder card show ABC-1"]);
    }
}

/// A question that is open and whose words are shown is offered to be answered, by one of its options or, where it has none, in words; any other ask offers its card alone, since a laptop's token answers no other, and no one answers what is settled or not shown.
///
/// Scenario: `ask show ABC-1` runs against a server whose card holds the ask as a question of two options; as one of none; and then as an acceptance, a sign-off and a trial, as a question that is withdrawn, and as a private one whose words are left out.
///
/// Expected behavior:
/// - the first offers `card answer` of the ask with `--option`, whose placeholder takes one of the two keys, and the second with `--words`; each line, its placeholder filled, is one that the program takes;
/// - each other offers `card show ABC-1`, and nothing else.
#[test]
fn an_open_question_offers_the_line_that_answers_it() {
    let shown = |held: Value| answered(&format!("ask show ABC-1 --ask {ASK}"), &holding(held)).1;
    let with = |mut held: Value, name: &str, value: Value| {
        held[name] = value;
        held
    };

    for (options, name, choices) in [
        (&["keep", "drop"][..], "option", json!(["keep", "drop"])),
        (&[], "words", Value::Null),
    ] {
        let said = shown(ask("question", options));

        let action = &said["next_actions"][0];
        let line = format!("card answer ABC-1 --ask {ASK} --{name}");
        assert_eq!(
            next_lines(&said),
            [format!("firstorder {line} <{name}>")],
            "{name}"
        );
        assert_eq!(action["params"][name]["enum"], choices, "{name}");
        assert!(takes(&words(&format!("{line} keep"))), "{line}");
    }
    let mut private = with(ask("question", &[]), "private", json!(true));
    private.as_object_mut().unwrap().remove("put");
    for held in [
        ask("acceptance", &[]),
        ask("signoff", &[]),
        ask("trial", &["keep"]),
        with(ask("question", &["keep"]), "settled", json!("withdrawn")),
        private,
    ] {
        assert_eq!(
            next_lines(&shown(held.clone())),
            ["firstorder card show ABC-1"],
            "{held}"
        );
    }
}

/// An ask that the card does not hold is refused as the board refuses it, with where to find those that it holds; and a line that names no ask, or gives one that is no id, is refused before any call.
///
/// Scenario: `ask show ABC-1` runs with an id of no ask of the card; then with no `--ask`, and with `--ask` as `s3cret`, each against a server that answers nothing.
///
/// Expected behavior:
/// - the first is `no_ask`, exit 3, in a sentence that names the card and the ask, and offers `card show` of the card first;
/// - the second is `usage`, exit 2, for the flag; the third is `usage` too, says how an id is written and where to find one, and never says the value back;
/// - neither of the two calls the server.
#[test]
fn an_ask_that_the_card_does_not_hold_is_refused() {
    let absent = "0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e10";
    let nothing = Answering::new(Vec::new());

    let line = format!("ask show ABC-1 --ask {absent}");
    let (exit, said) = answered(&line, &holding(ask("question", &[])));
    let (unnamed_exit, unnamed) = answered("ask show ABC-1", &nothing);
    let (unread_exit, unread) = answered("ask show ABC-1 --ask s3cret", &nothing);

    assert_eq!((exit, &said["error"]["code"]), (3, &json!("no_ask")));
    assert_eq!(
        said["error"]["message"],
        format!("The card `ABC-1` has no ask of the id `{absent}`.")
    );
    assert_eq!(
        said["fix"],
        "Give `--ask` the id of an ask that the card holds, as `card show` of the card gives it under `asks`."
    );
    assert_eq!(
        next_lines(&said),
        ["firstorder card show ABC-1", "firstorder describe"]
    );
    assert_eq!(
        (unnamed_exit, &unnamed["error"]["details"]),
        (2, &json!({"flag": "--ask"})),
        "{unnamed}"
    );
    assert_eq!(
        (unread_exit, &unread["error"]["details"]),
        (2, &json!({"argument": "--ask", "written": "a UUID"})),
        "{unread}"
    );
    assert!(!unread.to_string().contains("s3cret"), "{unread}");
    assert_eq!(nothing.calls(), Vec::<Value>::new());
}
