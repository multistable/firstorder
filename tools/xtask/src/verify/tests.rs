// SPDX-License-Identifier: Apache-2.0
//! The words of a test check, as a run given crates runs them.

use std::collections::BTreeSet;

use super::{Chosen, narrowed};

/// The tests' check of `members.toml`, as it names the workspace.
const TESTS: &str =
    "cargo-nextest nextest run --locked --workspace --message-format libtest-json-plus";

/// The run of the workspace's examples.
const EXAMPLES: &str = "cargo test --locked --workspace --doc --no-fail-fast";

/// Returns the crates `names`, of which `libraries` have a library.
fn chosen(names: &[&str], libraries: &[&str]) -> Chosen {
    Chosen {
        names: names.iter().map(|name| (*name).to_owned()).collect(),
        libraries: libraries
            .iter()
            .map(|name| (*name).to_owned())
            .collect::<BTreeSet<_>>(),
    }
}

/// A run given crates names each by `--package` where a check names the workspace, gives the tool's own check the same words after its own, and runs any other check as it is.
///
/// Scenario: the tests' check, the tool's check of the programs and a check of another tool's are each given the crates `wire` and `firstorder`.
///
/// Expected behavior:
/// - the tests' check names both crates in the place of `--workspace`, in the order given;
/// - the tool's check takes them after its own words;
/// - the other check is unchanged.
#[test]
fn a_check_of_the_workspace_names_each_crate_in_its_place() {
    let given = chosen(&["wire", "firstorder"], &["wire"]);

    assert_eq!(
        narrowed(TESTS, &given).as_deref(),
        Some(
            "cargo-nextest nextest run --locked --package wire --package firstorder --message-format libtest-json-plus"
        )
    );
    assert_eq!(
        narrowed("xtask programs --format json", &given).as_deref(),
        Some("xtask programs --format json --package wire --package firstorder")
    );
    let other = "pnpm --dir typescript/firstorder run test";
    assert_eq!(narrowed(other, &given).as_deref(), Some(other));
}

/// The examples are run only for the crates that have a library, since cargo refuses one that has none, and a check that is left no crate does not run, while another runs as it is.
///
/// Scenario: the examples' check is given `wire`, which has a library, with `firstorder`, which has none; then `firstorder` alone. The tests' check and the tool's check are given no crate, and so is another tool's check.
///
/// Expected behavior:
/// - the examples' check names `wire` alone, and with `firstorder` alone does not run;
/// - the tests' check and the tool's check given no crate do not run;
/// - the other check runs as it is.
#[test]
fn a_check_that_is_left_no_crate_does_not_run() {
    assert_eq!(
        narrowed(EXAMPLES, &chosen(&["wire", "firstorder"], &["wire"])).as_deref(),
        Some("cargo test --locked --package wire --doc --no-fail-fast")
    );
    assert_eq!(narrowed(EXAMPLES, &chosen(&["firstorder"], &[])), None);
    let none = chosen(&[], &[]);
    assert_eq!(narrowed(TESTS, &none), None);
    assert_eq!(narrowed("xtask queries --format json", &none), None);
    let other = "uv run packaging/package.py check";
    assert_eq!(narrowed(other, &none).as_deref(), Some(other));
}
