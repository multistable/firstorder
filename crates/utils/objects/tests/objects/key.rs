// SPDX-License-Identifier: Apache-2.0
//! The key (of an object): what is read as one, and what is refused.

use firstorder_objects::{Key, NoKey};

/// A key is segments of lower-case letters, digits, `-`, `_` and `.`, joined by `/`, and is written as it was read.
///
/// Scenario: texts of one segment and of several, of each kind of character, a segment and a key at their longest.
///
/// Expected behavior:
/// - each is read, and written back as the same text.
#[test]
fn a_key_is_read_as_it_is_written() {
    let segment = "a".repeat(Key::LONGEST_SEGMENT);
    let rest = "b".repeat(Key::LONGEST - 4 * (Key::LONGEST_SEGMENT + 1));
    let longest = [segment.as_str(), &segment, &segment, &segment, &rest].join("/");
    assert_eq!(longest.len(), Key::LONGEST);
    for text in [
        "a",
        "log/000000000042-1-42.jsonl.zst",
        "turns/org-card-1-2/segments/0.jsonl.zst",
        "tables/work/cards/parts/2026-12-24/1-42-0.parquet",
        "a_b.c-d/0",
        "...",
        segment.as_str(),
        longest.as_str(),
    ] {
        let key = Key::read(text).unwrap();
        assert_eq!(key.as_str(), text);
        assert_eq!(key.to_string(), text);
    }
}

/// A text is refused where a store could read it otherwise than as written, or where it climbs out of the store: by a segment that is empty, `.` or `..`, by a character outside the set, and past a bound.
///
/// Scenario: the empty text, `/` at either end and twice, `.` and `..` as segments, a capital, a space, `#`, `%`, `\`, a control, a letter outside ASCII, a segment of 241 bytes and a key of 1025.
///
/// Expected behavior:
/// - each is refused, with the sentence that says what a key is.
#[test]
fn a_text_that_a_store_could_read_otherwise_is_no_key() {
    let segment = "a".repeat(Key::LONGEST_SEGMENT + 1);
    let longest = "a/".repeat(Key::LONGEST / 2) + "a";
    assert_eq!(longest.len(), Key::LONGEST + 1);
    for text in [
        "",
        "/a",
        "a/",
        "a//b",
        ".",
        "..",
        "a/../b",
        "a/./b",
        "../a",
        "A",
        "log/A",
        "a b",
        "a#1",
        "a%2F",
        "a\\b",
        "a\tb",
        "caf\u{e9}",
        segment.as_str(),
        longest.as_str(),
    ] {
        assert_eq!(Key::read(text), Err(NoKey), "{text:?}");
    }
    assert!(
        NoKey
            .to_string()
            .starts_with("A key is segments joined by `/`")
    );
}
