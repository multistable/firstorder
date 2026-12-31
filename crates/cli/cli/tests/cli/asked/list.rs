// SPDX-License-Identifier: Apache-2.0
//! `ask list`: what a line asks the server for, the page that it prints with the line that lists the next, what it offers for an ask that the server's program does not read, how it names a card, and the values that it does not take.

use client::Stop;
use client::testing::{Answering, response};
use firstorder_cli::testing::{describe_action, next_lines};
use serde_json::{Value, json};
use wire::board::{CardView, ListedAsk, UnreadableAsk};
use wire::{Code, Envelope, Refusal, Sample};

use crate::cards::answered;

/// Returns the server that answers `results`, in their order, each in an envelope of its own.
fn answering(results: Vec<Value>) -> Answering {
    let body = |result| serde_json::to_vec(&Envelope::answered("asks", result, Vec::new()));
    let answers = results
        .into_iter()
        .map(|result| Ok(response(body(result).unwrap())));
    Answering::new(answers.collect())
}

/// Returns a page of what waits, of 3 in all, as a newer server writes it: an ask with a field that no program of today knows, beside a thing of another sort; the next begins after the line `after`, where it is given.
fn page(after: Option<&str>) -> Value {
    let mut ask = json!(ListedAsk::sample());
    ask["mood"] = json!("urgent");
    let mut page = json!({
        "items": [{"ask": ask}, {"budget": {"left": 3}}],
        "count": 2,
        "total": 3,
        "truncated": after.is_some(),
        "boards": ["factory", "ops"],
        "place": 140,
    });
    if let Some(after) = after {
        page["guidance"] = json!("More stand after these.");
        page["after"] = json!(after);
    }
    page
}

/// Returns the call that asks for `limit` asks of `card` after the line `after`.
fn asked(card: &Value, after: &Value, limit: usize) -> Value {
    json!({"asks": {"card": card, "after": after, "limit": limit}})
}

/// `ask list` asks for what its line says, prints the page whole as the server wrote it, and offers the line that lists the next, which asks the same after the page's last ask.
///
/// Scenario: `ask list` runs with nothing after it against a server that answers the last page of a list; and with every flag, against one that answers a page that more follow, after 118; then the line that the second offers runs, against one that nothing answered.
///
/// Expected behavior:
/// - the first asks for 100 of the caller's own from the one put first, prints the page as it was written, a sort and a field that this program does not know among it, exits 0, and offers nothing;
/// - the second asks for what each flag says, prints each argument, and offers its own line with `--after 118` alone;
/// - that line asks the same after 118; it is refused `away`, exit 7, and offers itself again first.
#[test]
fn a_line_asks_for_the_asks_that_it_names_and_offers_the_next_page() {
    let card = "6f9619ff-8b86-4011-b42d-00c04fc964ff";
    let away = Stop::new(Code::Away, "Nothing answered.", "List the asks again.");
    let server = answering(vec![page(None), page(Some("118"))]);
    let unanswering = Answering::new(vec![Err(Box::new(away))]);

    let (exit, last) = answered("ask list", &server);
    let line = format!("ask list --card {card} --after 120 --limit 1");
    let (_, cut) = answered(&line, &server);
    let next = next_lines(&cut);
    let again = next[0].strip_prefix("firstorder ").unwrap();
    let (status, unanswered) = answered(again, &unanswering);

    assert_eq!(exit, 0, "{last}");
    assert_eq!(
        last,
        json!({
            "ok": true,
            "command": "firstorder ask list",
            "result": page(None),
            "next_actions": [],
        })
    );
    assert_eq!(cut["result"], page(Some("118")));
    assert_eq!(
        cut["args"],
        json!({"card": card, "after": "120", "limit": "1"})
    );
    assert_eq!(next.len(), 1, "{cut}");
    assert_eq!(
        again,
        format!("ask list --card {card} --after 118 --limit 1")
    );
    assert_eq!(status, 7, "{unanswered}");
    assert_eq!(next_lines(&unanswered), [next[0], "firstorder describe"]);
    assert_eq!(
        server.calls(),
        [
            asked(&Value::Null, &Value::Null, 100),
            asked(&json!(card), &json!(120), 1),
        ]
    );
    assert_eq!(unanswering.calls(), [asked(&json!(card), &json!(118), 1)]);
}

/// Where a page holds an ask that the server's program does not read, the command offers the view of its card, which says what holds the card up, each card once and after the line that lists the next page.
///
/// Scenario: `ask list` runs against a server that answers a page that more follow, after 118, with two such asks on the card `FO-1` and one on `FO-7`, the last of a reason that no program of today knows, among the page's ask and its thing of another sort.
///
/// Expected behavior:
/// - it prints the page whole as the server wrote it, and exits 0;
/// - it offers its own line after 118, then `card show FO-1`, and then `card show FO-7`.
#[test]
fn the_card_of_an_ask_that_does_not_read_is_offered_once() {
    let mut written = page(Some("118"));
    let [newer, spoilt] = UnreadableAsk::samples().try_into().unwrap();
    let mut another = json!(spoilt);
    another["card"]["key"] = json!("FO-7");
    another["why"] = json!("sealed");
    let items = written["items"].as_array_mut().unwrap();
    for (at, ask) in [json!(newer), json!(spoilt), another]
        .into_iter()
        .enumerate()
    {
        items.insert(at, json!({ "unreadable": ask }));
    }
    let server = answering(vec![written.clone()]);

    let (exit, said) = answered("ask list", &server);

    assert_eq!(exit, 0, "{said}");
    assert_eq!(said["result"], written);
    assert_eq!(
        next_lines(&said),
        [
            "firstorder ask list --after 118",
            "firstorder card show FO-1",
            "firstorder card show FO-7",
        ]
    );
}

/// `--card` takes a card's key too: the asks are asked for by the id of the card that is read by it; and a refusal of that read is the command's own.
///
/// Scenario: `ask list --card ABC-1` runs against a server that answers the sample card and then a page that more follow, after 118; then `ask list --card ABC-9`, against one that refuses the read of the card `no_card`.
///
/// Expected behavior:
/// - the card is read first, and the asks are asked for of that card's id; the line offered next names the card by its key, as the line did;
/// - the second is the server's refusal, its sentence and its fix, exit 3, and no ask is asked for.
#[test]
fn a_card_is_named_by_its_key_too() {
    let view = CardView::sample();
    let card = json!(view.id);
    let by_key = answering(vec![json!(view), page(Some("118"))]);
    let refusal = Refusal::new(Code::NoCard, "The server's sentence.");
    let refused = Envelope::<()>::refused("card", refusal, "The server's fix.", Vec::new());
    let missing = Answering::new(vec![Ok(response(serde_json::to_vec(&refused).unwrap()))]);

    let (exit, said) = answered("ask list --card ABC-1", &by_key);
    let (status, none) = answered("ask list --card ABC-9", &missing);

    assert_eq!(exit, 0, "{said}");
    assert_eq!(
        by_key.calls(),
        [json!({"read": "ABC-1"}), asked(&card, &Value::Null, 100)]
    );
    assert_eq!(
        next_lines(&said),
        ["firstorder ask list --card ABC-1 --after 118"]
    );
    assert_eq!(missing.calls(), [json!({"read": "ABC-9"})]);
    assert_eq!(
        (status, none),
        (
            3,
            json!({
                "ok": false,
                "command": "firstorder ask list",
                "args": {"card": "ABC-9"},
                "error": {"code": "no_card", "class": "not_found", "message": "The server's sentence.", "retryable": false},
                "fix": "The server's fix.",
                "next_actions": [describe_action()],
            })
        )
    );
}

/// `--limit` takes a whole number from 1 to 100, and `--after` a line's number; any other value of either is refused before any call.
///
/// Scenario: `ask list` runs with a limit of 0, of 101 and of `ten`, and with `--after` of 0, of `-1` and of 2^53, against a server that answers nothing.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, with the flag and how its value is written in the details, and calls nothing;
/// - its fix says how to write it, and, for `--after`, where to find one.
#[test]
fn a_limit_and_a_line_that_are_none_are_refused_before_any_call() {
    let nothing = answering(Vec::new());
    let limit = ("--limit", "a whole number from 1 to 100", "");
    let after = (
        "--after",
        "a line's number, from 1",
        ", as an earlier page gives it under `after`",
    );

    for ((flag, how, found), values) in [
        (limit, ["0", "101", "ten"]),
        (after, ["0", "-1", "9007199254740992"]),
    ] {
        for value in values {
            let (exit, said) = answered(&format!("ask list {flag} {value}"), &nothing);

            assert_eq!(
                (exit, &said["error"]["code"], &said["error"]["details"]),
                (
                    2,
                    &json!("usage"),
                    &json!({"argument": flag, "written": how})
                ),
                "{flag} {value}"
            );
            assert_eq!(
                said["fix"],
                format!("Give `ask list` each `{flag}` written `{how}`{found}."),
                "{value}"
            );
        }
    }
    assert_eq!(nothing.calls(), Vec::<Value>::new());
}
