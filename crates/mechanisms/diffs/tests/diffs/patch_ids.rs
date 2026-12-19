// SPDX-License-Identifier: Apache-2.0
//! Each expected id below was printed by `git patch-id --stable` or `git patch-id --verbatim` (git 2.50) for the diff beside it, once, when the test was written. No test runs git.

use firstorder_diffs::{PatchIds, patch_ids};

/// One file, one hunk: a line changed between two that stay.
const ONE_FILE: &str = "diff --git a/greet.txt b/greet.txt\nindex 1111111..2222222 100644\n--- a/greet.txt\n+++ b/greet.txt\n@@ -1,3 +1,3 @@\n hello\n-world\n+there\n bye\n";

/// Another file, one hunk.
const OTHER_FILE: &str = "diff --git a/other.txt b/other.txt\nindex 3333333..4444444 100644\n--- a/other.txt\n+++ b/other.txt\n@@ -1 +1 @@\n-one\n+two\n";

/// A binary file that changed, with its blob ids.
const BINARY: &str = "diff --git a/logo.png b/logo.png\nindex aaaaaaa..bbbbbbb 100644\nBinary files a/logo.png and b/logo.png differ\n";

/// The stable and verbatim ids of [`ONE_FILE`], as git prints them.
const ONE_FILE_IDS: (&str, &str) = (
    "2117090503f10a5ecb34d5d7096c40ae08ff187c",
    "fa3c5b615283e662c0ca597578540a133b891da1",
);

/// Returns the two ids of `diff` as text, or none where it has none.
fn ids(diff: &str) -> Option<(String, String)> {
    patch_ids(diff.as_bytes())
        .map(|PatchIds { stable, verbatim }| (stable.to_string(), verbatim.to_string()))
}

/// Returns `ids` as owned text, to compare with [`ids`].
fn owned(ids: (&str, &str)) -> (String, String) {
    (ids.0.to_owned(), ids.1.to_owned())
}

/// A diff of one file has the ids that git prints for it.
///
/// Scenario: a diff of one text file, with one hunk.
///
/// Expected behavior:
/// - its stable and verbatim ids are the ones git prints.
#[test]
fn a_diff_has_the_ids_that_git_prints() {
    assert_eq!(ids(ONE_FILE), Some(owned(ONE_FILE_IDS)));
}

/// An indent moves the verbatim id and keeps the stable one.
///
/// Scenario: the same diff, with the added line indented by four spaces.
///
/// Expected behavior:
/// - the stable id is the unindented diff's;
/// - the verbatim id is another, the one git prints.
#[test]
fn an_indent_moves_the_verbatim_id_alone() {
    let indented = ONE_FILE.replace("+there\n", "+    there\n");

    assert_eq!(
        ids(&indented),
        Some(owned((
            ONE_FILE_IDS.0,
            "ef94ca420cea79f04bd7d3b2bd484c2d0aea96e3"
        )))
    );
}

/// Where a hunk stands in its file does not count.
///
/// Scenario: the same hunk, at line 40 of both sides.
///
/// Expected behavior:
/// - both ids are the ones of the hunk at line 1.
#[test]
fn a_moved_hunk_keeps_both_ids() {
    let moved = ONE_FILE.replace("@@ -1,3 +1,3 @@", "@@ -40,3 +40,3 @@");

    assert_eq!(ids(&moved), Some(owned(ONE_FILE_IDS)));
}

/// The order of a diff's text files does not count.
///
/// Scenario: two text files, in one order and then in the other.
///
/// Expected behavior:
/// - both orders have the ids that git prints for them, and they are equal.
#[test]
fn the_order_of_text_files_does_not_count() {
    let both = Some(owned((
        "2dab4c5d7830da1a71c9a0220107c7ff58eea214",
        "9b2dae238af10b379ef883ecc416a8bcec021b1b",
    )));

    assert_eq!(ids(&format!("{ONE_FILE}{OTHER_FILE}")), both);
    assert_eq!(ids(&format!("{OTHER_FILE}{ONE_FILE}")), both);
}

/// What stands before the first `diff ` line is not hashed.
///
/// Scenario: a commit's mail header and message before the diff.
///
/// Expected behavior:
/// - both ids are the bare diff's.
#[test]
fn a_message_before_the_diff_does_not_count() {
    let mailed = format!(
        "From: Somebody <somebody@example.com>\nSubject: a change\n\nwhat it does\n---\n{ONE_FILE}"
    );

    assert_eq!(ids(&mailed), Some(owned(ONE_FILE_IDS)));
}

/// The no-newline marker counts in the verbatim id alone.
///
/// Scenario: the diff, followed by `\ No newline at end of file`.
///
/// Expected behavior:
/// - the stable id is the diff's without the marker;
/// - the verbatim id is the one git prints with it.
#[test]
fn the_no_newline_marker_counts_in_the_verbatim_id_alone() {
    let marked = format!("{ONE_FILE}\\ No newline at end of file\n");

    assert_eq!(
        ids(&marked),
        Some(owned((
            ONE_FILE_IDS.0,
            "470747fcfdbdd0a6cae3ffa6b0f8deca9318919b"
        )))
    );
}

/// A binary file is hashed by its blob ids.
///
/// Scenario: a binary file, then the same file with another new blob id.
///
/// Expected behavior:
/// - each has the ids that git prints for it, and they differ.
#[test]
fn a_binary_file_is_hashed_by_its_blob_ids() {
    let other_blob = BINARY.replace("bbbbbbb", "ccccccc");

    assert_eq!(
        ids(BINARY),
        Some(owned((
            "cb413a19c1b5b7c4cd98e449836348ae2283d54c",
            "80aab161ed3dacd542b79c8706826ecf07f64eed",
        )))
    );
    assert_eq!(
        ids(&other_blob),
        Some(owned((
            "5986c61542010bdcaf09f98e933d437be770d31b",
            "df826e4c910e65da322900ceb566015191cf2010",
        )))
    );
}

/// A text that git gives no id, or more than one, has none here.
///
/// Scenario: an empty text; a message with no `diff ` line; two commits, each with its patch.
///
/// Expected behavior:
/// - none of the three has ids.
#[test]
fn a_text_with_no_single_patch_has_no_ids() {
    let two_commits = format!(
        "From 0123456789abcdef0123456789abcdef01234567 Mon Sep 17 00:00:00 2001\n\n{ONE_FILE}From 89abcdef0123456789abcdef0123456789abcdef Mon Sep 17 00:00:00 2001\n\n{OTHER_FILE}"
    );

    assert_eq!(ids(""), None);
    assert_eq!(ids("Subject: a message\n\nno diff here\n"), None);
    assert_eq!(ids(&two_commits), None);
}

/// A hunk header's numbers are read past whatever C's `isspace` skips, vertical tab included.
///
/// Scenario: the hunk header `@@ -1,<vertical tab>3 +1,3 @@`.
///
/// Expected behavior:
/// - both ids are the plain header's, as git prints them.
#[test]
fn a_vertical_tab_before_a_count_is_skipped() {
    let tabbed = ONE_FILE.replace("@@ -1,3 +1,3 @@", "@@ -1,\u{b}3 +1,3 @@");

    assert_eq!(ids(&tabbed), Some(owned(ONE_FILE_IDS)));
}

/// Tabs inside lines and carriage returns at their ends are whitespace to the stable id.
///
/// Scenario: a diff whose lines hold tabs and end in a carriage return and a newline.
///
/// Expected behavior:
/// - both ids are the ones git prints.
#[test]
fn tabs_and_carriage_returns_are_whitespace() {
    let diff = "diff --git a/t.txt b/t.txt\r\nindex 1111111..2222222 100644\r\n--- a/t.txt\r\n+++ b/t.txt\r\n@@ -1,2 +1,2 @@\r\n \tkeep\tit\r\n-old\tline\r\n+new\tline\r\n";

    assert_eq!(
        ids(diff),
        Some(owned((
            "56200e151159a13cd585a5db74844b20d638a736",
            "063768f4aacffa8bc59cea78cf05f14efed63e13",
        )))
    );
}

/// A binary file in git's own patch form is hashed by its blob ids, and the next file's `diff ` line is not hashed.
///
/// Scenario: the binary file as a `GIT binary patch` block; then the binary file in the `Binary files` form, followed by a text file.
///
/// Expected behavior:
/// - the block has the ids of the `Binary files` form;
/// - the binary file and the text file have the ids that git prints.
#[test]
fn a_binary_patch_block_is_hashed_by_its_blob_ids() {
    let block = "diff --git a/logo.png b/logo.png\nindex aaaaaaa..bbbbbbb 100644\nGIT binary patch\nliteral 5\nMcmZ?wbNBo~000ow4FCWD\n\nliteral 5\nMcmZ?wbNBo~000ow4FCWD\n\n";

    assert_eq!(
        ids(block),
        Some(owned((
            "cb413a19c1b5b7c4cd98e449836348ae2283d54c",
            "80aab161ed3dacd542b79c8706826ecf07f64eed",
        )))
    );
    assert_eq!(
        ids(&format!("{BINARY}{OTHER_FILE}")),
        Some(owned((
            "f3b29de1ada4312eb82c604965f479f35db8997f",
            "48f132a5dde084cea6aab0b76f171f938ad275d1",
        )))
    );
}

/// A line of 40 hex digits opens another commit, after `commit ` or alone.
///
/// Scenario: a diff, a line that opens a commit, and another diff; with `commit ` before the digits, and with none.
///
/// Expected behavior:
/// - each text holds two patches, for which git prints two ids, so it has none here.
#[test]
fn a_commit_line_ends_the_patch() {
    let digits = "0123456789abcdef0123456789abcdef01234567";

    assert_eq!(
        ids(&format!("{ONE_FILE}commit {digits}\n{OTHER_FILE}")),
        None
    );
    assert_eq!(ids(&format!("{ONE_FILE}{digits}\n{OTHER_FILE}")), None);
}

/// A line after the last hunk that is no `diff ` line ends the patch, unhashed.
///
/// Scenario: a diff followed by a mail signature, `-- ` and a version.
///
/// Expected behavior:
/// - both ids are the bare diff's.
#[test]
fn a_signature_after_the_last_hunk_is_not_hashed() {
    assert_eq!(
        ids(&format!("{ONE_FILE}-- \n2.50.1\n")),
        Some(owned(ONE_FILE_IDS))
    );
}

/// A line that opens with `\ ` is the no-newline marker only from 13 bytes on.
///
/// Scenario: the diff followed by `\ ` lines of 12 and of 13 bytes, newline included.
///
/// Expected behavior:
/// - the 12-byte line changes neither id;
/// - the 13-byte line moves the verbatim id to the one git prints.
#[test]
fn the_marker_counts_from_its_least_length() {
    assert_eq!(
        ids(&format!("{ONE_FILE}\\ abcdefghi\n")),
        Some(owned(ONE_FILE_IDS))
    );
    assert_eq!(
        ids(&format!("{ONE_FILE}\\ abcdefghij\n")),
        Some(owned((
            ONE_FILE_IDS.0,
            "91c7a26003e64e502a608e37fecfbca8cc379b20",
        )))
    );
}

/// A header line that opens with no letter ends the patch.
///
/// Scenario: a file's header with a line that opens with a digit, before its `index` line and its hunk.
///
/// Expected behavior:
/// - both ids are the ones git prints, which hash the `diff ` line alone.
#[test]
fn a_header_line_with_no_letter_ends_the_patch() {
    let diff = "diff --git a/greet.txt b/greet.txt\n1 odd header\nindex 1111111..2222222 100644\n--- a/greet.txt\n+++ b/greet.txt\n@@ -1 +1 @@\n-a\n+b\n";

    assert_eq!(
        ids(diff),
        Some(owned((
            "674b0686d2f1e0194909ee325a58a8022019e3a9",
            "0999f8b08e369717c11a13421053614a85196a48",
        )))
    );
}
