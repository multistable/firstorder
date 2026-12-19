// SPDX-License-Identifier: Apache-2.0
//! `dev cases`, run as a feeder runs it: recorded cases on standard input, one envelope back.

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

/// The schema of `dev cases`, as the repository holds it.
const SCHEMA: &str = include_str!("../../../../../contracts/dev-cases.json");

/// A diff of one text file. git 2.50 printed its ids, which [`each_case_is_answered_by_its_rule`] names, when the test was written.
const DIFF: &str = "diff --git a/greet.txt b/greet.txt\nindex 1111111..2222222 100644\n--- a/greet.txt\n+++ b/greet.txt\n@@ -1,3 +1,3 @@\n hello\n-world\n+there\n bye\n";

/// Runs `dev cases` with `input`, and returns its exit status and the one line that it printed, parsed.
fn cases(input: &str) -> (Option<i32>, Value) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_firstorder"))
        .args(["dev", "cases"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    (output.status.code(), serde_json::from_str(&text).unwrap())
}

/// Each case is answered by the rule that it names, its values read as a case writes them.
///
/// Scenario: three cases of the patch ids: a diff as text, the same diff as base64, and a text with no diff.
///
/// Expected behavior:
/// - the first two are answered with the ids that git prints, under the type's name;
/// - the third with null;
/// - the exit is 0, and the committed schema admits the answer.
#[test]
fn each_case_is_answered_by_its_rule() {
    let as_text = json!({"rule": "diffs.patch_ids", "args": {"diff": DIFF}, "defaults": {}});
    let as_bytes =
        json!({"rule": "diffs.patch_ids", "args": {"diff": {"$base64": base64(DIFF.as_bytes())}}});
    let no_diff = json!({"rule": "diffs.patch_ids", "args": {"diff": "no diff\n"}});
    let ids = json!({
        "$type": "PatchIds",
        "stable": "2117090503f10a5ecb34d5d7096c40ae08ff187c",
        "verbatim": "fa3c5b615283e662c0ca597578540a133b891da1",
    });

    let (exit, said) = cases(&format!("{as_text}\n{as_bytes}\n{no_diff}\n"));

    assert_eq!(exit, Some(0));
    assert_eq!(
        said["result"],
        json!([
            {"rule": "diffs.patch_ids", "ok": ids},
            {"rule": "diffs.patch_ids", "ok": ids},
            {"rule": "diffs.patch_ids", "ok": null},
        ])
    );
    let schema: Value = serde_json::from_str(SCHEMA).unwrap();
    assert!(jsonschema::validator_for(&schema).unwrap().is_valid(&said));
}

/// A value kept apart is refused, since a line carries its values in place.
///
/// Scenario: a case of the patch ids whose diff is a reference to a stored value.
///
/// Expected behavior:
/// - the answer is the refusal `not_a_case`, which names the line, and the exit is 6.
#[test]
fn a_value_by_reference_is_refused() {
    let case = json!({"rule": "diffs.patch_ids", "args": {"diff": {"$value": "0a"}}});

    let (exit, said) = cases(&format!("{case}\n"));

    assert_eq!(exit, Some(6));
    assert_eq!(said["error"]["code"], json!("not_a_case"));
    assert_eq!(
        said["error"]["message"],
        json!("Line 1 holds `diff` by reference, where a line carries every value in place.")
    );
}

/// Bytes that are no UTF-8 reach the rule whole, through `$base64`.
///
/// Scenario: a diff whose added line holds the byte 0xE9 alone, which is no UTF-8, sent as base64. git 2.50 printed its ids when the test was written.
///
/// Expected behavior:
/// - it is answered with those ids, and the exit is 0.
#[test]
fn bytes_that_are_no_text_are_read_through_base64() {
    let diff = DIFF.replace("+there", "+th\u{0}re");
    let mut bytes = diff.into_bytes();
    let at = bytes.iter().position(|byte| *byte == 0).unwrap();
    bytes[at] = 0xE9;
    let case = json!({"rule": "diffs.patch_ids", "args": {"diff": {"$base64": base64(&bytes)}}});

    let (exit, said) = cases(&format!("{case}\n"));

    assert_eq!(exit, Some(0));
    assert_eq!(
        said["result"][0]["ok"],
        json!({
            "$type": "PatchIds",
            "stable": "9d5e20b227ea0b0f65b08a4e701a6941ac5febfb",
            "verbatim": "f601ced05240fbb84fc33eecd4819c8e3e855962",
        })
    );
}

/// A case whose values cannot be read is refused with what is wrong.
///
/// Scenario: a case whose base64 does not decode, and one whose `args` is no object.
///
/// Expected behavior:
/// - each is the refusal `not_a_case`, whose sentence names the line and what is wrong, and the exit is 6.
#[test]
fn values_that_cannot_be_read_are_refused() {
    let refused = [
        (
            json!({"rule": "diffs.patch_ids", "args": {"diff": {"$base64": "not base64!"}}}),
            "Line 1 gives `diff` as base64 that does not decode.",
        ),
        (
            json!({"rule": "diffs.patch_ids", "args": ["diff"]}),
            "Line 1 gives `args` as no object.",
        ),
    ];
    for (case, message) in refused {
        let (exit, said) = cases(&format!("{case}\n"));

        assert_eq!(exit, Some(6), "{case}");
        assert_eq!(said["error"]["code"], json!("not_a_case"), "{case}");
        assert_eq!(said["error"]["message"], json!(message), "{case}");
    }
}

/// Returns `text` in standard base64, with its padding: three bytes to four letters.
fn base64(text: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in text.chunks(3) {
        let bits = chunk.iter().enumerate().fold(0_u32, |bits, (at, byte)| {
            bits | u32::from(*byte) << (16 - 8 * at)
        });
        for at in 0..4 {
            let letter = if at <= chunk.len() {
                char::from(LETTERS[usize::try_from(bits >> (18 - 6 * at) & 63).unwrap()])
            } else {
                '='
            };
            out.push(letter);
        }
    }
    out
}
