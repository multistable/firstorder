// SPDX-License-Identifier: Apache-2.0
//! The file `kinds.toml`: what each kind of session may read, as access's law 68 states, what an absent file, table or key means, and where the file is refused.

use firstorder_wire::access::{Classification, Kind};
use firstorder_wire::policy::Policy;
use serde_json::{Value, json};

use crate::policy_check::{files, refused};

/// Returns what a build and what an investigation may read under the sample policy with each of `changed` beside its three files.
fn under(changed: &[(&str, &str)]) -> [Classification; 2] {
    let kinds = Policy::read(&files(changed, &[])).unwrap().kinds;
    [Kind::Build, Kind::Investigate].map(|kind| kinds.may_read(kind))
}

/// Returns what a build and what an investigation may read where `text` is the policy's `kinds.toml`.
fn read(text: &str) -> [Classification; 2] {
    under(&[("kinds.toml", text)])
}

/// Returns the text of a file that lets the kind `kind` read what `written` says, on its second line.
fn lets(kind: &str, written: &str) -> String {
    format!("[kind.{kind}]\nmay_read = \"{written}\"\n")
}

/// Asserts that `text`, as the policy's `kinds.toml`, is refused for one problem, of that file, at `line` and `column`, whose message is `said`.
#[track_caller]
fn assert_refused(text: &str, line: u32, column: u32, said: &str) {
    let (_, problems) = refused(&files(&[("kinds.toml", text)], &[]));
    let problem: Value = json!({
        "file": "kinds.toml",
        "location": "text",
        "line": line,
        "column": column,
        "message": said,
    });
    assert_eq!(problems, json!([problem]), "{text}");
}

/// What the policy does not say of a kind is the program's own, whether its file, its table or its key is absent: a build may read internal data, and an investigation restricted data.
///
/// Scenario: the policy is read from its three required files alone; then with a `kinds.toml` that is empty, that holds the table `[kind]` alone, and that holds a table of each kind with no key in it; then with one that says what one kind may read, and nothing of the other.
///
/// Expected behavior:
/// - each of the first four gives a build internal and an investigation restricted;
/// - each of the last two gives the kind that it names what it says, and the other its own.
#[test]
fn what_a_kind_may_read_is_the_programs_own_where_the_policy_does_not_say_it() {
    let own = [Classification::Internal, Classification::Restricted];

    assert_eq!(under(&[]), own);
    for text in ["", "[kind]\n", "[kind.build]\n\n[kind.investigate]\n"] {
        assert_eq!(read(text), own, "{text:?}");
    }
    assert_eq!(
        read(&lets("build", "public")),
        [Classification::Public, Classification::Restricted]
    );
    assert_eq!(
        read(&lets("investigate", "confidential")),
        [Classification::Internal, Classification::Confidential]
    );
}

/// Each kind may read what the policy says: an investigation each of the four classifications, and a build each up to internal.
///
/// Scenario: a `kinds.toml` lets an investigation read public, internal, confidential and restricted data in turn; then lets a build read public data, and internal data.
///
/// Expected behavior:
/// - each is read as it is written, and the four stand in that order, from the least restricted.
#[test]
fn each_kind_may_read_what_the_policy_says() {
    let all = [
        ("public", Classification::Public),
        ("internal", Classification::Internal),
        ("confidential", Classification::Confidential),
        ("restricted", Classification::Restricted),
    ];

    for (written, read_as) in all {
        assert_eq!(read(&lets("investigate", written))[1], read_as, "{written}");
    }
    for (written, read_as) in &all[..2] {
        assert_eq!(read(&lets("build", written))[0], *read_as, "{written}");
    }
    assert!(all.is_sorted_by(|(_, less), (_, more)| less < more));
}

/// No policy lets a build read confidential data, since a build changes code: one that would is refused, where it says so.
///
/// Scenario: a `kinds.toml` lets a build read confidential data, and then restricted data.
///
/// Expected behavior:
/// - each is one problem of the file, at line 2, column 12, where the value opens, in the sentence that this test writes out, which says what to write.
#[test]
fn a_build_never_reads_above_internal() {
    for written in ["confidential", "restricted"] {
        assert_refused(
            &lets("build", written),
            2,
            12,
            "A build changes code, and what changes code reads no confidential data: write `public` or `internal`.",
        );
    }
}

/// What no kind has is refused at its place, so that a policy never seems to say what nothing obeys.
///
/// Scenario: a `kinds.toml` holds a table of a kind that is none, `plan`; a table whose name is misspelt; what an investigation may not do; how many minutes its turn may take; and a classification of a name that is none.
///
/// Expected behavior:
/// - each is one problem of the file, where the name or the value opens, which names it and what is known there.
#[test]
fn what_no_kind_has_is_refused_at_its_place() {
    let of_an_investigation = |line: &str| format!("[kind.investigate]\n{line}\n");

    assert_refused(
        &lets("plan", "internal"),
        1,
        7,
        "Unknown field `plan`, expected `build` or `investigate`.",
    );
    assert_refused(
        "[kinds.build]\nmay_read = \"internal\"\n",
        1,
        2,
        "Unknown field `kinds`, expected `kind`.",
    );
    assert_refused(
        &of_an_investigation("may_not = [\"card.create\"]"),
        2,
        1,
        "Unknown field `may_not`, expected `may_read`.",
    );
    assert_refused(
        &of_an_investigation("minutes = 60"),
        2,
        1,
        "Unknown field `minutes`, expected `may_read`.",
    );
    assert_refused(
        &lets("investigate", "secret"),
        2,
        12,
        "Unknown variant `secret`, expected one of `public`, `internal`, `confidential`, `restricted`.",
    );
}

/// A list in the place of a table is refused, so that what a kind may read is never read by its position.
///
/// Scenario: a `kinds.toml` writes `kind` as a list, which would let a build, and then an investigation, read what stands at its place; then `kind.build` as a list; and then `kind.investigate` as one.
///
/// Expected behavior:
/// - each is one problem of the file, at its first line, where the list opens, which says that a table was expected, and shows one.
#[test]
fn a_list_in_the_place_of_a_table_of_kinds_is_refused() {
    for (text, column) in [
        ("kind = [[\"public\"], [\"public\"]]\n", 8),
        ("kind.build = [\"internal\"]\n", 14),
        ("kind.investigate = [\"public\"]\n", 20),
    ] {
        assert_refused(
            text,
            1,
            column,
            "Invalid type: sequence, expected a table, as `[kind.investigate]` is, with `may_read = \"internal\"` under it.",
        );
    }
}
