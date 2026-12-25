// SPDX-License-Identifier: Apache-2.0
//! A line (of a segment): read as one of three kinds, written back as it was read, and redacted in every text that it holds.

use firstorder_sessions::{Line, NotALine, Rules, Why};
use serde_json::json;

/// Returns `count` letters of `MadeUpForATest`, over and over: the body of a made-up credential.
fn made_up(count: usize) -> String {
    "MadeUpForATest".chars().cycle().take(count).collect()
}

/// Each of the three kinds of line is read, with what its member holds kept whole.
///
/// Scenario: an item that holds a field this crate does not know, a heartbeat, and an end of each of the four reasons, one with a field more.
///
/// Expected behavior:
/// - the item and the heartbeat hold their members' values as they were;
/// - each end says its reason, and keeps its whole object.
#[test]
fn each_kind_of_line_is_read() {
    assert_eq!(
        Line::read(r#"{"item":{"type":"note","new":true}}"#),
        Ok(Line::Item(json!({ "type": "note", "new": true })))
    );
    assert_eq!(
        Line::read(r#"{"heartbeat":{}}"#),
        Ok(Line::Heartbeat(json!({})))
    );
    for (word, why) in [
        ("limit", Why::Limit),
        ("time", Why::Time),
        ("closed", Why::Closed),
        ("failed", Why::Failed),
    ] {
        let text = format!(r#"{{"end":{{"why":"{word}","after":3}}}}"#);
        let value = json!({ "why": word, "after": 3 })
            .as_object()
            .cloned()
            .unwrap();
        assert_eq!(Line::read(&text), Ok(Line::End { why, value }), "{word}");
    }
}

/// A text that is not one of the three kinds is no line.
///
/// Scenario: no JSON; JSON that is no object; an empty object; an object of two members; a member of another name; an end that is no object, that has no reason, and whose reason is none of the four; an item, an end and a heartbeat whose member is written twice; and an item and a heartbeat that write one name twice inside their member, at its top and deeper down.
///
/// Expected behavior:
/// - each is no line.
#[test]
fn a_text_of_no_kind_is_no_line() {
    let texts = [
        "not json",
        "[1]",
        "{}",
        r#"{"item":1,"heartbeat":1}"#,
        r#"{"note":1}"#,
        r#"{"end":"closed"}"#,
        r#"{"end":{}}"#,
        r#"{"end":{"why":"bored"}}"#,
        r#"{"item":{"text":"first"},"item":{"text":"second"}}"#,
        r#"{"end":{"why":"closed"},"end":{"why":"failed"}}"#,
        r#"{"heartbeat":1,"heartbeat":1}"#,
        r#"{"item":{"text":"first","text":"second"}}"#,
        r#"{"heartbeat":{"list":[{"a":1,"b":2,"a":3}]}}"#,
    ];

    for text in texts {
        assert_eq!(Line::read(text), Err(NotALine), "{text}");
    }
}

/// A line is written back as one object of one member, its fields in the order in which they were read.
///
/// Scenario: an item whose fields are not in the order of their names, and an end with a field after its reason.
///
/// Expected behavior:
/// - each is written as it was read, with no space and no newline.
#[test]
fn a_line_is_written_as_it_was_read() {
    let item = r#"{"item":{"z":1,"a":[true,null,"x"]}}"#;
    let end = r#"{"end":{"why":"time","spent":2.5}}"#;

    assert_eq!(Line::read(item).unwrap().written(), item);
    assert_eq!(Line::read(end).unwrap().written(), end);
}

/// Every text of a line is redacted, a member's name among them, and nothing else changes.
///
/// Scenario: an item that holds a made-up credential in a text, in a text inside a list, and as a member's name, beside a number and a text that holds none; a heartbeat that holds one; and an end that holds one.
///
/// Expected behavior:
/// - each credential is blanked;
/// - the number, the other text and the end's reason stay as they were.
#[test]
fn every_text_of_a_line_is_redacted() {
    let rules = Rules::binary();
    let token = format!("{}{}", "gh".to_owned() + "p_", made_up(36));
    let item = Line::Item(json!({ "text": token, "list": [1, token], (token.clone()): "plain" }));
    let heartbeat = Line::Heartbeat(json!({ "note": token }));
    let end = json!({ "why": "failed", "said": format!("with {token}") });
    let end = Line::End {
        why: Why::Failed,
        value: end.as_object().cloned().unwrap(),
    };

    let blank = "[redacted:github-token]";
    let item_redacted = json!({ "text": blank, "list": [1, blank], (blank): "plain" });
    let end_redacted = json!({ "why": "failed", "said": format!("with {blank}") });
    assert_eq!(item.redacted(&rules), Line::Item(item_redacted));
    assert_eq!(
        heartbeat.redacted(&rules),
        Line::Heartbeat(json!({ "note": blank }))
    );
    assert_eq!(
        end.redacted(&rules),
        Line::End {
            why: Why::Failed,
            value: end_redacted.as_object().cloned().unwrap()
        }
    );
}

/// Members whose names redact alike are each kept, the later ones numbered.
///
/// Scenario: an item of four members: two named by two made-up credentials of one rule, one named by what those redact to, and one named plainly; then the redacted line, redacted again.
///
/// Expected behavior:
/// - the first keeps the blank as its name, the second and the third take it followed by ` 2` and ` 3`, in their order, and each keeps its value;
/// - the plain member stays as it was;
/// - a second redaction changes nothing.
#[test]
fn members_whose_names_redact_alike_are_each_kept() {
    let rules = Rules::binary();
    let opening = "gh".to_owned() + "p_";
    let one = format!("{opening}{}", made_up(36));
    let other = format!("{opening}{}", made_up(37));
    let blank = "[redacted:github-token]";
    let item =
        Line::Item(json!({ (one): "first", (other): "second", (blank): "third", "kept": 1 }));

    let redacted = item.redacted(&rules);

    let numbered = json!({
        (blank): "first",
        (format!("{blank} 2")): "second",
        (format!("{blank} 3")): "third",
        "kept": 1,
    });
    assert_eq!(redacted, Line::Item(numbered));
    assert_eq!(redacted.redacted(&rules), redacted);
}

/// Ten thousand members whose names redact alike are each numbered once, in time that grows with them and not with their square.
///
/// Scenario: an item whose first member is named by what a made-up credential redacts to and ` 2`, then ten thousand members named by made-up credentials of one rule, each its own, put together while the test runs.
///
/// Expected behavior:
/// - the first member keeps its name; the first credential's takes the blank, and each later one takes the blank and the next number that no member took, from ` 3` on, in their order, each with its value;
/// - the whole is done well inside the runner's limit of a test's time, which a search for a free number from ` 2` for each member does not end within.
#[test]
fn ten_thousand_names_that_redact_alike_are_each_numbered_once() {
    let rules = Rules::binary();
    let opening = "gh".to_owned() + "p_";
    let blank = "[redacted:github-token]";
    let count = 10_000;
    let mut members = serde_json::Map::new();
    members.insert(format!("{blank} 2"), json!("taken"));
    for place in 0..count {
        members.insert(format!("{opening}{}{place:08}", made_up(28)), json!(place));
    }

    let redacted = Line::Item(members.into()).redacted(&rules);

    let mut numbered = serde_json::Map::new();
    numbered.insert(format!("{blank} 2"), json!("taken"));
    numbered.insert(blank.to_owned(), json!(0));
    for place in 1..count {
        numbered.insert(format!("{blank} {}", place + 2), json!(place));
    }
    assert_eq!(redacted, Line::Item(numbered.into()));
}
