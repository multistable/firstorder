// SPDX-License-Identifier: Apache-2.0
//! The words of a test check, as a run given crates runs them.

use super::{Chosen, narrowed};

/// The tests' check of `members.toml`.
const TESTS: &str = "cargo-nextest nextest run --locked --workspace --ignore-default-filter";

/// Returns the crates `names`.
fn chosen(names: &[&str]) -> Chosen {
    Chosen(names.iter().map(|name| (*name).to_owned()).collect())
}

/// A run given crates filters nextest's run to their tests, and builds the workspace's as ever; any other check runs as it is.
///
/// Scenario: the tests' check, the examples' check and the tool's check of the programs are each given the crates `wire` and `firstorder`.
///
/// Expected behavior:
/// - the tests' check keeps every word, `--workspace` among them, passes where the crates hold no test, as a new crate's skeleton holds none, and takes a filter of each crate's tests after them, in the order given;
/// - the other two are unchanged.
#[test]
fn nextest_runs_the_tests_of_the_crates_given_alone() {
    let given = chosen(&["wire", "firstorder"]);

    assert_eq!(
        narrowed(TESTS, &given).as_deref(),
        Some(
            "cargo-nextest nextest run --locked --workspace --ignore-default-filter --no-tests=pass -E package(=wire) -E package(=firstorder)"
        )
    );
    for other in [
        "cargo test --locked --workspace --doc --no-fail-fast",
        "xtask programs --format json",
    ] {
        assert_eq!(narrowed(other, &given).as_deref(), Some(other));
    }
}

/// Nextest given no crate does not run, and another check runs as it is.
///
/// Scenario: the tests' check and the examples' check are given no crate.
///
/// Expected behavior:
/// - the tests' check does not run;
/// - the examples' check runs as it is.
#[test]
fn nextest_given_no_crate_does_not_run() {
    let none = chosen(&[]);
    let examples = "cargo test --locked --workspace --doc --no-fail-fast";

    assert_eq!(narrowed(TESTS, &none), None);
    assert_eq!(narrowed(examples, &none).as_deref(), Some(examples));
}
