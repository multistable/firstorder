// SPDX-License-Identifier: Apache-2.0
//! `token list` and `token end`: what a line asks the server for, what it prints with what can be run next, and the words that it does not take, a token's own text among them.

use client::Stop;
use client::testing::{Answering, response};
use firstorder_cli::testing::next_lines;
use serde_json::{Value, json};
use wire::access::{TokenId, TokenView};
use wire::{Code, Sample};

use crate::cards::answered;

/// The id of the token that the lines name.
const TOKEN: &str = "00000000-0000-0000-0000-000000000008";

/// Returns the server that answers each of `results`, in their order, in an envelope of its own, and then that it is away, with a fix of its own.
fn answering(results: &[Value]) -> Answering {
    let answers = results.iter().map(|result| {
        let body = json!({"ok": true, "command": "tokens", "result": result, "next_actions": []});
        Ok(response(body.to_string().into_bytes()))
    });
    let away = Stop::new(Code::Away, "Nothing answered.", "Ask again.");
    Answering::new(answers.chain([Err(Box::new(away))]).collect())
}

/// Returns a page of the three sample tokens, of 4 in all, as a newer server writes it: the first has a field that no program of today knows, and the second is of a type that none knows; the next begins after `after`, where it is given.
fn page(after: Option<&str>) -> Value {
    let mut items = json!(TokenView::samples());
    items[0]["mood"] = json!("newer");
    items[1]["type"] = json!("newer");
    let mut page = json!({"items": items, "count": 3, "total": 4, "truncated": after.is_some()});
    if let Some(after) = after {
        page["guidance"] = json!("More of the 4 stand after these.");
        page["after"] = json!(after);
    }
    page
}

/// `token list` asks for the page that its line names, prints it whole as the server wrote it, and offers the line that lists the next.
///
/// Scenario: `token list` runs with nothing after it against a server that answers the last page of a list; then, with both flags, one that more follow, after the token numbered 8; and then the line that the second offers, which nothing answers.
///
/// Expected behavior:
/// - the first asks for 100 from the first, prints the page as it was written, the field and the type that this program does not know among it, exits 0, and offers nothing;
/// - the second asks for what each flag says, and offers its own line from after that token alone;
/// - that line asks the same from there; it is refused `away`, exit 7, and offers itself again first.
#[test]
fn a_line_lists_the_page_that_it_names_and_offers_the_next() {
    let server = answering(&[page(None), page(Some(TOKEN))]);
    let seventh = TokenId::numbered(7);

    let (exit, last) = answered("token list", &server);
    let (_, more) = answered(&format!("token list --limit 3 --after {seventh}"), &server);
    let next = next_lines(&more);
    let again = next[0].strip_prefix("firstorder ").unwrap();
    let (status, unanswered) = answered(again, &server);

    assert_eq!(exit, 0, "{last}");
    assert_eq!(
        last,
        json!({
            "ok": true,
            "command": "firstorder token list",
            "result": page(None),
            "next_actions": [],
        })
    );
    assert_eq!(more["result"], page(Some(TOKEN)));
    let following = format!("firstorder token list --after {TOKEN} --limit 3");
    assert_eq!(next, [following]);
    assert_eq!(status, 7, "{unanswered}");
    assert_eq!(next_lines(&unanswered), [next[0], "firstorder describe"]);
    assert_eq!(
        server.calls(),
        [
            json!({"tokens": {"after": null, "limit": 100}}),
            json!({"tokens": {"after": seventh, "limit": 3}}),
            json!({"tokens": {"after": TOKEN, "limit": 3}}),
        ]
    );
}

/// `token end` ends the one token that its line names, prints it as the server then tells it, and offers the list; and one whose answer was lost offers its own line again.
///
/// Scenario: `token end` of the token numbered 8 runs twice, against a server that answers the first with a pool's token, and the second with nothing.
///
/// Expected behavior:
/// - each makes one call, the end of that token;
/// - the first exits 0, and prints the token whole with its argument, and `token list` to run next;
/// - the second is refused `away`, exit 7, and offers itself again first.
#[test]
fn a_token_is_ended_by_its_id_and_the_list_is_offered() {
    let pools = json!(TokenView::samples()[1]);
    let server = answering(std::slice::from_ref(&pools));
    let line = format!("token end {TOKEN}");

    let (exit, ended) = answered(&line, &server);
    let (status, lost) = answered(&line, &server);

    assert_eq!(exit, 0, "{ended}");
    assert_eq!(ended["command"], "firstorder token end");
    assert_eq!(ended["args"], json!({"token": TOKEN}));
    assert_eq!(ended["result"], pools);
    assert_eq!(next_lines(&ended), ["firstorder token list"]);
    assert_eq!((status, &lost["error"]["code"]), (7, &json!("away")));
    let again = format!("firstorder {line}");
    assert_eq!(next_lines(&lost), [again.as_str(), "firstorder describe"]);
    let call = json!({"end_token": TOKEN});
    assert_eq!(server.calls(), [call.clone(), call]);
}

/// A token is named by its id, and never by its text: a word that is no id is refused before any call, and is not said back, since it may be a token's own text.
///
/// Scenario: `token end` runs with a token's text, and then with no word; and `token list` with that text as its `--after`; each against a server that would say that it is away.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, and the two that were given the text say how an id is written and where to find one;
/// - no answer holds the text, and nothing is called.
#[test]
fn a_tokens_text_is_no_id_and_is_refused_before_any_call_and_never_said_back() {
    let server = answering(&[]);
    let text = "fo_laptop_acme_0123456789";

    let by_text = answered(&format!("token end {text}"), &server);
    let after_text = answered(&format!("token list --after {text}"), &server);
    let none = answered("token end", &server);

    for ((exit, said), details, fix) in [
        (
            &by_text,
            json!({"argument": "token", "written": "a UUID"}),
            "Give `token end` each `token` written `a UUID`, as `token list` gives it under `id`.",
        ),
        (
            &after_text,
            json!({"argument": "--after", "written": "a UUID"}),
            "Give `token list` each `--after` written `a UUID`, as an earlier page gives it under `after`.",
        ),
        (
            &none,
            json!({"places": 0}),
            "Give `token end` and one token, by its id.",
        ),
    ] {
        assert_eq!((*exit, &said["error"]["code"]), (2, &json!("usage")));
        assert_eq!(said["error"]["details"], details, "{said}");
        assert_eq!(said["fix"], fix);
        assert!(!said.to_string().contains(text), "{said}");
    }
    assert_eq!(server.calls(), Vec::<Value>::new());
}
