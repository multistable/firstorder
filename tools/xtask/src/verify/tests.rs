// SPDX-License-Identifier: Apache-2.0
//! The words of a test check, as a run given crates runs them, and the crates that are refused to a run.

use super::{Chosen, narrowed};
use crate::members::Member;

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
        narrowed(TESTS, &given),
        "cargo-nextest nextest run --locked --workspace --ignore-default-filter --no-tests=pass -E package(=wire) -E package(=firstorder)"
    );
    for other in [
        "cargo test --locked --workspace --doc --no-fail-fast",
        "xtask programs --format json",
    ] {
        assert_eq!(narrowed(other, &given), other);
    }
}

/// Returns the member `name` with one check of the test kind, which runs `run`.
fn testing(name: &str, run: &str) -> Result<(String, Member), toml::de::Error> {
    let text = format!(
        "holds = \"\"\n[check.t]\nrun = \"{run}\"\nkind = \"test\"\nreport = \"cargo\"\nfix = \"x\"\n"
    );
    Ok((name.to_owned(), toml::from_str(&text)?))
}

/// No crate is refused to a run of a member whose tests nextest runs, so that a list of crates lost on its way never passes as a run that ran nothing; it is not refused to a member whose tests another tool runs, nor are crates that are named.
///
/// Scenario: no crate, given to the member `crates`, whose tests nextest runs, beside `packaging`, whose tests run otherwise; then to `packaging` alone; then the crate `wire`, given to both.
///
/// Expected behavior:
/// - the first is refused, and the refusal names `crates` and says what to name;
/// - the other two are not.
#[test]
fn no_crate_is_refused_where_nextest_runs() {
    let crates = testing("crates", TESTS).unwrap();
    let packaging = testing("packaging", "python3 -m unittest").unwrap();
    let (none, wire) = (chosen(&[]), chosen(&["wire"]));
    let both = [crates, packaging];

    let refused = none.none_for(&both).unwrap_or_default();
    assert!(
        refused.contains("`crates`") && refused.contains("`*` for every crate's"),
        "{refused}"
    );
    assert_eq!(none.none_for(&both[1..]), None);
    assert_eq!(wire.none_for(&both), None);
}
