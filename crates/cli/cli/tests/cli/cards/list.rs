// SPDX-License-Identifier: Apache-2.0
//! `card list`: what a line asks the server for, the page that it prints with the line that lists the next, and the values that it does not take.

use firstorder_cli::Program;
use firstorder_cli::testing::{answered_json, next_lines, program, shell_words};
use serde_json::{Value, json};
use wire::Sample;
use wire::board::ListedCard;

use super::{
    ROLES, RefusedLine, answering, assert_refused_before_any_call, nothing_answered, recording,
};

/// Runs `line`, written as a caller types it in a shell, against `server`, and returns the exit status and the line printed, read as JSON.
fn answered(line: &str, server: &client::testing::Answering) -> (u8, Value) {
    let program = Program {
        transport: server,
        ..program()
    };
    answered_json(&program, &shell_words(line).unwrap(), std::io::empty()).unwrap()
}

/// Returns a page of one card of 3, beside the count of a role that no program of today knows, as a newer server writes it; the next begins after the line `after`, where it is given.
fn page(after: Option<&str>) -> Value {
    let mut page = json!({
        "items": [ListedCard::sample()],
        "count": 1,
        "total": 3,
        "truncated": after.is_some(),
        "columns": [{"role": "shelved", "cards": 3, "oldest": "2026-08-30T00:00:00Z", "newest": 1}],
    });
    if let Some(after) = after {
        page["guidance"] = json!("More stand after it.");
        page["after"] = json!(after);
    }
    page
}

/// Returns the call that asks for the cards that nothing narrows, 100 at the most, from the newest.
fn asked() -> Value {
    json!({"list": {
        "board": null,
        "role": null,
        "owner": null,
        "holder": null,
        "tag": null,
        "type": null,
        "after": null,
        "limit": 100,
    }})
}

/// `card list` asks for what its line narrows the list by, prints the page whole as the server wrote it, and offers the line that lists the next, which asks the same after the page's last card.
///
/// Scenario: `card list` runs with nothing after it against a server that answers the last page of a list; and with every flag, against one that answers a page that more follow, after 118; then the line that the second offers runs, against one that nothing answered.
///
/// Expected behavior:
/// - the first asks for 100 cards from the newest, narrowed by nothing, prints the page as it was written, a role and a field that this program does not know among it, exits 0, and offers nothing;
/// - the second asks for what each flag says, prints each argument, and offers its own line with `--after 118` alone;
/// - that line asks the same after 118; it is refused `away`, exit 7, and offers itself again first.
#[test]
fn a_line_asks_for_what_it_narrows_the_list_by_and_offers_the_next_page() {
    let owner = "00000000-0000-0000-0000-000000000005";
    let narrowed = format!(
        "card list --board ABC --role working --owner {owner} --holder no_one --tag log --type bug"
    );
    let server = recording(vec![
        Ok(answering(page(None))),
        Ok(answering(page(Some("118")))),
        Err(Box::new(nothing_answered())),
    ]);

    let (exit, last) = answered("card list", &server);
    let (_, cut) = answered(&format!("{narrowed} --after 120 --limit 1"), &server);
    let next = next_lines(&cut);
    let (status, unanswered) = answered(next[0].strip_prefix("firstorder ").unwrap(), &server);

    assert_eq!(exit, 0, "{last}");
    assert_eq!(last["result"], page(None));
    assert_eq!(last.get("args"), None);
    assert_eq!(last["next_actions"], json!([]));
    assert_eq!(cut["result"], page(Some("118")));
    assert_eq!(
        cut["args"],
        json!({
            "board": "ABC",
            "role": "working",
            "owner": owner,
            "holder": "no_one",
            "tag": "log",
            "type": "bug",
            "after": "120",
            "limit": "1",
        })
    );
    let again = format!("firstorder {narrowed} --after 118 --limit 1");
    assert_eq!(next, [again.as_str()]);
    assert_eq!(status, 7, "{unanswered}");
    assert_eq!(next_lines(&unanswered)[0], again);
    let after = |line: u64| {
        json!({"list": {
            "board": "ABC",
            "role": "working",
            "owner": owner,
            "holder": {"who": "no_one"},
            "tag": "log",
            "type": "bug",
            "after": line,
            "limit": 1,
        }})
    };
    assert_eq!(server.calls(), [asked(), after(120), after(118)]);
}

/// A type's name is any text, so a line's is asked for as it stands, and offered again as one word of a shell: a space, a plus and a percent sign in it are its own.
///
/// Scenario: `card list --type` runs with `bug fix`, `bug+fix` and `bug%2Bfix` against a server that answers each with a page that more follow, after 118; and then the line that each offers runs.
///
/// Expected behavior:
/// - each asks for the type as its line gave it, and so does the line that it offers, after 118.
#[test]
fn a_types_name_is_asked_for_as_its_line_gives_it() {
    for named in ["bug fix", "bug+fix", "bug%2Bfix"] {
        let server = recording(vec![Ok(answering(page(Some("118")))); 2]);

        let (_, first) = answered(&format!("card list --type '{named}'"), &server);
        let offered = next_lines(&first);
        answered(offered[0].strip_prefix("firstorder ").unwrap(), &server);

        let (mut one, mut next) = (asked(), asked());
        one["list"]["type"] = json!(named);
        next["list"]["type"] = json!(named);
        next["list"]["after"] = json!(118);
        assert_eq!(server.calls(), [one, next], "{named}");
    }
}

/// The published sentence of `card list` says which open cards that its caller may read it leaves out, and how to list them, since its page says nothing of them.
///
/// Scenario: `describe card list` runs.
///
/// Expected behavior:
/// - its sentence says that the cards of a board that the policy hides are listed and counted only where `--board` names that board.
#[test]
fn the_commands_sentence_says_how_a_hidden_boards_cards_are_listed() {
    let (exit, described) = answered("describe card list", &recording(Vec::new()));

    assert_eq!(exit, 0, "{described}");
    let says = described["result"]["command"]["says"].as_str().unwrap();
    let left_out = "The cards of a board that the policy hides are listed and counted only where `--board` names that board.";
    assert!(says.contains(left_out), "{says}");
}

/// A value that no list is narrowed by is refused before any call, with how it is written and where to find one.
///
/// Scenario: `card list` runs with a role of no column, an owner and a holder that are no ids, a tag that is no slug, a line and a limit of 0, and an empty board and an empty type, each against a server that answers nothing.
///
/// Expected behavior:
/// - each is refused as this test writes out, and calls nothing.
#[test]
fn a_value_that_narrows_no_list_is_refused_before_any_call() {
    let unwritten = |flag, how, found| RefusedLine::unwritten("card list", flag, how, found);
    let empty = |message, fix, args| RefusedLine::new((6, "bad_ref"), message, fix).printing(args);

    assert_refused_before_any_call([
        (
            "card list --role sideways",
            RefusedLine::outside("card list", "--role", &json!(ROLES)),
        ),
        (
            "card list --owner s3cret",
            unwritten(
                "--owner",
                "a UUID",
                ", as `card show` of a card that they own gives it under `owner`",
            ),
        ),
        (
            "card list --holder s3cret",
            unwritten(
                "--holder",
                "program, no_one or a person's UUID",
                ", as `card show` of a card that they hold gives it under `holder`",
            ),
        ),
        (
            "card list --tag s3cret_",
            unwritten(
                "--tag",
                "[a-z]([a-z0-9-]{0,61}[a-z0-9])?",
                ", as `card show` of a card that carries it gives it under `tags`",
            ),
        ),
        (
            "card list --after 0",
            unwritten(
                "--after",
                "a line's number, from 1",
                ", as an earlier page gives it under `after`",
            ),
        ),
        (
            "card list --limit 0",
            unwritten("--limit", "a whole number from 1 to 100", ""),
        ),
        (
            "card list --board ''",
            empty(
                "A board's id is never empty.",
                "Give `--board` a board's id, or leave it out.",
                json!({"board": ""}),
            ),
        ),
        (
            "card list --type ''",
            empty(
                "A card's type is never empty.",
                "Give `--type` a type's name, or leave it out.",
                json!({"type": ""}),
            ),
        ),
    ]);
}
