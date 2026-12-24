// SPDX-License-Identifier: Apache-2.0
//! Law 15's lists, one by one: the characters that hide text, and the test lines.

use firstorder_landing_domain::{Does, HIDDEN, TEST_LINES, Touch, Touched, hides, touches};
use serde_json::json;
use wire::landing::PullFiles;

use crate::fixtures::read;

/// Each character that the law's word for hidden text names hides text, and each that it leaves out, or that stands next to a range of the list and is not in another, does not.
///
/// Scenario: the bidirectional controls, the zero-width space and non-joiner, the word joiner, the byte-order mark, the first, a middle and the last tag character, and the first and the last supplementary variation selector are asked, each alone and inside a word; then the zero-width joiner, the two selectors of emoji, the first of the other selectors, a narrow space, a letter and an accented one; then each range's first and last character, and the characters just outside it.
///
/// Expected behavior:
/// - each named character hides text, alone and inside a word;
/// - the joiner, the selectors of emoji and the other selectors, the space and the letters hide nothing;
/// - each range's ends hide text, and a character just outside it that no other range holds hides nothing.
#[test]
fn each_character_that_hides_text_is_known_and_none_that_shows() {
    let named = [
        '\u{061c}',
        '\u{200e}',
        '\u{200f}',
        '\u{202a}',
        '\u{202b}',
        '\u{202c}',
        '\u{202d}',
        '\u{202e}',
        '\u{2066}',
        '\u{2067}',
        '\u{2068}',
        '\u{2069}',
        '\u{200b}',
        '\u{200c}',
        '\u{2060}',
        '\u{feff}',
        '\u{e0001}',
        '\u{e0041}',
        '\u{e007f}',
        '\u{e0100}',
        '\u{e01ef}',
    ];
    let shown = [
        '\u{200d}', '\u{fe0e}', '\u{fe0f}', '\u{fe00}', '\u{202f}', 'a', '\u{e9}',
    ];
    let held = |letter: char| HIDDEN.iter().any(|range| range.contains(&letter));

    for letter in named {
        assert!(hides(&letter.to_string()), "{letter:?}");
        assert!(hides(&format!("ab{letter}c")), "{letter:?}");
    }
    for letter in shown {
        assert!(!hides(&format!("ab{letter}c")), "{letter:?}");
    }
    for range in HIDDEN {
        assert!(hides(&range.start().to_string()), "{range:?}");
        assert!(hides(&range.end().to_string()), "{range:?}");
        let outside = [
            char::from_u32(u32::from(*range.start()) - 1),
            char::from_u32(u32::from(*range.end()) + 1),
        ];
        for letter in outside
            .into_iter()
            .flatten()
            .filter(|letter| !held(*letter))
        {
            assert!(!hides(&letter.to_string()), "{letter:?}");
        }
    }
}

/// Returns what a pull, listed whole, touches where it modifies the file at `path` by the part of the patch `text`.
fn touched(path: &str, text: &str) -> Vec<Touched> {
    let files: PullFiles = read(json!({
        "listed": [{"path": path, "edit": "modified", "patch": text}],
        "whole": true,
    }));
    touches(Some(&files))
}

/// Each test line reads a line that begins with its text after any white space, in a file of each of its extensions whatever their case, and no line that holds its text after anything else, nor any line of a file of an extension that no test line reads; and a pull that adds a skip, or removes a declaration, touches the tests.
///
/// Scenario: for each test line and each of its extensions, the test line is asked of its own text, of its text after spaces and a tab with more after it in an extension in capitals, of its text after a letter, and of its text in a file of the extension `txt`; then a pull modifies a file of the extension, adding the test line's text where it skips and removing it where it declares, and another pull modifies a file of the extension `txt` alike.
///
/// Expected behavior:
/// - there are test lines, and each holds an extension;
/// - each reads its text, alone and after white space in capitals;
/// - each reads neither its text after a letter nor in a file of the extension `txt`;
/// - each pull of a file of the test line's extension touches the tests, and each of the extension `txt` touches nothing.
#[test]
fn each_test_line_reads_its_lines_and_no_other() {
    assert_ne!(TEST_LINES.len(), 0);
    for test_line in TEST_LINES {
        assert_ne!(test_line.extensions.len(), 0, "{test_line:?}");
        let sign = match test_line.does {
            Does::Skips => '+',
            Does::Declares => '-',
        };
        let patch = format!("@@ -1 +1 @@\n{sign}{}", test_line.begins);
        for extension in test_line.extensions {
            assert!(
                test_line.reads(extension, test_line.begins),
                "{test_line:?}"
            );
            assert!(
                test_line.reads(
                    &extension.to_uppercase(),
                    &format!("  \t{}x", test_line.begins)
                ),
                "{test_line:?}"
            );
            assert!(
                !test_line.reads(extension, &format!("x{}", test_line.begins)),
                "{test_line:?}"
            );
            assert!(!test_line.reads("txt", test_line.begins), "{test_line:?}");
            assert_eq!(
                touched(&format!("src/a.{extension}"), &patch),
                [Touched::File {
                    touch: Touch::Tests,
                    path: format!("src/a.{extension}").parse().unwrap(),
                }],
                "{test_line:?}"
            );
            assert_eq!(touched("src/a.txt", &patch), Vec::new(), "{test_line:?}");
        }
    }
}
