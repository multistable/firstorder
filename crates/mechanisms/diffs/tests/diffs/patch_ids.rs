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
