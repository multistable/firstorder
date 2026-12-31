// SPDX-License-Identifier: Apache-2.0
//! An answer to a turn, as it is written: no text of it holds a hidden character, wherever the text stands.

use serde_json::json;

use super::Unhidden;

/// An answer is written as its own JSON, each text without its hidden text.
///
/// Scenario: An answer that holds hidden characters in a field, in a list, in a value two levels down and in a field's name, beside a text of nothing else, an empty one, a joined emoji, a number, a yes or no, and nothing.
///
/// Expected behavior:
/// - No text holds one, at any depth, nor does the name.
/// - The text of nothing else is the mark of what was not carried over, and the empty one is empty still.
/// - The emoji and whatever is no text are as they were, and each field stands where it stood.
#[test]
fn every_text_of_an_answer_is_written_without_its_hidden_text() {
    let answer = json!({
        "title": "Ship\u{202e}it",
        "said": ["a\u{200b}b", {"words": "\u{feff}c"}],
        "na\u{2060}me": {"deep": [["\u{e0041}d"]]},
        "nothing_else": "\u{200b}\u{200b}",
        "empty": "",
        "emoji": "\u{1f469}\u{200d}\u{1f4bb}\u{fe0f}",
        "revision": 7,
        "private": true,
        "owner": null
    });
    assert_eq!(
        serde_json::to_string(&Unhidden(answer)).unwrap(),
        "{\"title\":\"Shipit\",\"said\":[\"ab\",{\"words\":\"c\"}],\"name\":{\"deep\":[[\"d\"]]},\"nothing_else\":\"\u{fffd}\",\"empty\":\"\",\"emoji\":\"\u{1f469}\u{200d}\u{1f4bb}\u{fe0f}\",\"revision\":7,\"private\":true,\"owner\":null}"
    );
}
