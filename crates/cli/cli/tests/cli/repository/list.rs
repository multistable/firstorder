// SPDX-License-Identifier: Apache-2.0
//! `repository list`: what a line asks the server for, the page that it prints with the line that lists the next, and the values that it does not take.

use client::Stop;
use client::testing::{Answering, response};
use firstorder_cli::testing::next_lines;
use serde_json::{Value, json};
use wire::object::{Object, RepositorySpec};
use wire::{Code, Sample};

use crate::cards::answered;

/// Returns the server that answers each of `pages`, in their order, in an envelope of its own.
fn answering(pages: &[Value]) -> Answering {
    let answers = pages.iter().map(|page| {
        let body =
            json!({"ok": true, "command": "repositories", "result": page, "next_actions": []});
        Ok(response(body.to_string().into_bytes()))
    });
    Answering::new(answers.collect())
}

/// Returns a page of the two sample repositories, of 3 in all, as a newer server writes it: the first has a field that no program of today knows, and so has the spec of the second, which merges in a way that none knows either; the next begins after `after`, where it is given.
fn page(after: Option<&str>) -> Value {
    let mut items = json!(Object::<RepositorySpec>::samples());
    items[0]["mood"] = json!("newer");
    items[1]["spec"]["mood"] = json!("newer");
    items[1]["spec"]["merge"] = json!("newer");
    let mut page = json!({"items": items, "count": 2, "total": 3, "truncated": after.is_some()});
    if let Some(after) = after {
        page["guidance"] = json!("More of the 3 stand after these.");
        page["after"] = json!(after);
    }
    page
}

/// Returns the call that asks for `limit` repositories after `after`.
fn asked(after: &Value, limit: usize) -> Value {
    json!({"repositories": {"after": after, "limit": limit}})
}

/// `repository list` asks for what its line says, prints the page whole as the server wrote it, and offers the line that lists the next, which asks the same after the page's last repository.
///
/// Scenario: `repository list` runs with nothing after it against a server that answers the last page of a list; and with both flags, against one that answers a page that more follow, after `infrastructure`; then the line that the second offers runs, against one that nothing answered.
///
/// Expected behavior:
/// - the first asks for 100 from the first, prints the page as it was written, each field and the way to merge that this program does not know among it, exits 0, and offers nothing;
/// - the second asks for what each flag says, prints each argument, and offers its own line with `--after infrastructure` alone;
/// - that line asks the same after `infrastructure`; it is refused `away`, exit 7, and offers itself again first.
#[test]
fn a_line_asks_for_the_page_that_it_names_and_offers_the_next() {
    let away = Stop::new(Code::Away, "Nothing answered.", "List them again.");
    let server = answering(&[page(None), page(Some("infrastructure"))]);
    let unanswering = Answering::new(vec![Err(Box::new(away))]);

    let (exit, last) = answered("repository list", &server);
    let (_, cut) = answered("repository list --limit 2 --after api", &server);
    let next = next_lines(&cut);
    let again = next[0].strip_prefix("firstorder ").unwrap();
    let (status, unanswered) = answered(again, &unanswering);

    assert_eq!(exit, 0, "{last}");
    assert_eq!(
        last,
        json!({
            "ok": true,
            "command": "firstorder repository list",
            "result": page(None),
            "next_actions": [],
        })
    );
    assert_eq!(cut["result"], page(Some("infrastructure")));
    assert_eq!(cut["args"], json!({"after": "api", "limit": "2"}));
    assert_eq!(
        next,
        ["firstorder repository list --after infrastructure --limit 2"]
    );
    assert_eq!(status, 7, "{unanswered}");
    assert_eq!(next_lines(&unanswered), [next[0], "firstorder describe"]);
    assert_eq!(
        server.calls(),
        [asked(&Value::Null, 100), asked(&json!("api"), 2)]
    );
    assert_eq!(unanswering.calls(), [asked(&json!("infrastructure"), 2)]);
}

/// `--after` takes the id of a repository, which is a slug, and never its name at the forge; any other value is refused before any call.
///
/// Scenario: `repository list` runs with `--after` of `acme/core`, of `Core` and of `core-`, against a server that answers nothing.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, with the flag and how its value is written in the details, and a fix that says where to find one, and calls nothing.
#[test]
fn an_after_that_is_no_id_is_refused_before_any_call() {
    let nothing = Answering::new(Vec::new());
    let slug = "[a-z]([a-z0-9-]{0,61}[a-z0-9])?";

    for after in ["acme/core", "Core", "core-"] {
        let (exit, said) = answered(&format!("repository list --after {after}"), &nothing);

        assert_eq!(
            (exit, &said["error"]["code"], &said["error"]["details"]),
            (
                2,
                &json!("usage"),
                &json!({"argument": "--after", "written": slug})
            ),
            "{after}"
        );
        assert_eq!(
            said["fix"],
            format!(
                "Give `repository list` each `--after` written `{slug}`, as an earlier page gives it under `after`."
            ),
            "{after}"
        );
    }
    assert_eq!(nothing.calls(), Vec::<Value>::new());
}
