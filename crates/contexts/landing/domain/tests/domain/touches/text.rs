// SPDX-License-Identifier: Apache-2.0
//! Law 15's test lines, one by one.

use firstorder_landing_domain::{Does, TEST_LINES, Touch, Touched, touches};
use serde_json::json;
use wire::landing::PullFiles;

use crate::fixtures::read;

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
