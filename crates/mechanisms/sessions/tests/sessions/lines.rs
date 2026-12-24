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
/// Scenario: no JSON; JSON that is no object; an empty object; an object of two members; a member of another name; an end that is no object, that has no reason, and whose reason is none of the four.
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
/// Scenario: an item that holds a made-up credential in a text, in a text inside a list, and as a member's name, beside a number and a text that holds none; and an end that holds one.
///
/// Expected behavior:
/// - each credential is blanked;
/// - the number, the other text and the end's reason stay as they were.
#[test]
fn every_text_of_a_line_is_redacted() {
    let rules = Rules::binary();
    let token = format!("{}{}", "gh".to_owned() + "p_", made_up(36));
    let item = Line::Item(json!({ "text": token, "list": [1, token], (token.clone()): "plain" }));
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
        end.redacted(&rules),
        Line::End {
            why: Why::Failed,
            value: end_redacted.as_object().cloned().unwrap()
        }
    );
}
