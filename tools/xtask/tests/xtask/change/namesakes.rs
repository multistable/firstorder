// SPDX-License-Identifier: Apache-2.0
//! A test whose name stands in another file too: judged first in its own file, and followed by its name to another only where it left its own.

use super::{TESTS, branch};

/// A third test, which the file of [`TESTS`] may gain.
const THIRD: &str = "
#[test]
fn three_holds() {
    assert!(true);
}
";

/// What each finding below ends with.
const UNSAID: &str = "and no commit of the change says why.";

/// Returns the exit and the findings, each without its fix, of the check of the tests, where `origin/main` holds `src/a.rs` as [`TESTS`] and the change writes each of `changed` with its text, or deletes it where it has none.
fn said(name: &str, changed: &[(&str, Option<&str>)]) -> (Option<i32>, Vec<String>) {
    let tree = branch(name, &[("src/a.rs", TESTS)]);
    for (path, text) in changed {
        match text {
            Some(text) => tree.write(path, text),
            None => assert_eq!(tree.run(&format!("rm {path}")).exit, Some(0)),
        }
    }
    let said = tree.xtask("tests");
    let findings = said
        .out
        .lines()
        .map(|line| line.split(" — fix: ").next().unwrap_or(line).to_owned());
    (said.exit, findings.collect())
}

/// Returns the finding that the change alters the attributes of the test `name`, at `at`.
fn altered(at: &str, name: &str) -> String {
    format!(
        "[TEST-016] {at}: The change alters the attributes of the test `{name}`, or of its module, which can skip it or let it pass, {UNSAID}"
    )
}

/// A new test whose name a test of another file holds is a new test, and no finding.
///
/// Scenario: `src/a.rs` gains a third test and keeps its two as they were, and a new file `src/b.rs` holds a test of the same name as each of the two.
///
/// Expected behavior:
/// - the check exits 0, with no finding.
#[test]
fn a_new_test_whose_name_stands_in_another_file_is_no_finding() {
    let grown = format!("{TESTS}{THIRD}");
    let changed = [
        ("src/a.rs", Some(grown.as_str())),
        ("src/b.rs", Some(TESTS)),
    ];

    assert_eq!(said("namesake", &changed), (Some(0), Vec::new()));
}

/// A test that is weakened in its own file is a finding there, though a test of its name is added in another.
///
/// Scenario: a new file `src/b.rs` holds a test of the same name as each of `src/a.rs`'s two, and in each case `src/a.rs`'s first test, `one_holds`, is weakened in place: it gains `#[ignore]`; then, instead, it loses one of its two assertions.
///
/// Expected behavior:
/// - with `#[ignore]`, the one finding is that the change alters the attributes of `one_holds`, at its line in `src/a.rs`;
/// - with one assertion gone, the one finding is that `one_holds` holds 1 assertion where it held 2, at its line in `src/a.rs`.
#[test]
fn a_test_weakened_in_its_own_file_is_a_finding_beside_a_new_namesake() {
    let skipped = TESTS.replace("#[test]\nfn one_holds", "#[test]\n#[ignore]\nfn one_holds");
    let loose = TESTS.replace("    assert!(true);\n", "");
    let found =
        |name: &str, text: &str| said(name, &[("src/a.rs", Some(text)), ("src/b.rs", Some(TESTS))]);

    assert_eq!(
        found("skipped", &skipped),
        (Some(1), vec![altered("src/a.rs:3", "one_holds")])
    );
    let fewer = format!(
        "[TEST-016] src/a.rs:2: The test `one_holds` holds 1 assertions, and held 2, {UNSAID}"
    );
    assert_eq!(found("loose", &loose), (Some(1), vec![fewer]));
}

/// A test that leaves its file for another, as it was, is the same test, and no finding.
///
/// Scenario: `src/a.rs` is deleted, and its two tests stand in a new file `src/b.rs`, as they were.
///
/// Expected behavior:
/// - the check exits 0, with no finding.
#[test]
fn a_test_that_moves_as_it_was_is_no_finding() {
    let changed = [("src/a.rs", None), ("src/b.rs", Some(TESTS))];

    assert_eq!(said("moved", &changed), (Some(0), Vec::new()));
}

/// A test that leaves its file for another, and gains an attribute that can skip it on the way, is a finding where it went.
///
/// Scenario: `src/a.rs` is deleted, and its two tests stand in a new file `src/b.rs`, where `one_holds` has gained `#[ignore]`.
///
/// Expected behavior:
/// - the one finding is that the change alters the attributes of `one_holds`, at its line in `src/b.rs`.
#[test]
fn a_test_that_moves_and_gains_an_attribute_is_a_finding() {
    let skipped = TESTS.replace("#[test]\nfn one_holds", "#[test]\n#[ignore]\nfn one_holds");
    let changed = [("src/a.rs", None), ("src/b.rs", Some(skipped.as_str()))];

    assert_eq!(
        said("moved-skipped", &changed),
        (Some(1), vec![altered("src/b.rs:3", "one_holds")])
    );
}
