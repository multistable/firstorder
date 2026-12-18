// SPDX-License-Identifier: Apache-2.0
//! What `explain` says of a rule, and what the list of rules points to.

use std::fs;
use std::path::Path;

use toml::Table;

use crate::tree::Tree;

/// `explain` prints a rule of ours as a finding of it, points to a tool's own page for a tool's rule, and refuses one that nothing names.
///
/// Scenario: one of ours by its id, the same by the lint that holds it, a lint of clippy's that no rule of ours is held by, no rule at all, and a word that is no rule.
///
/// Expected behavior:
/// - ours prints the rule, why, its planted fault and what to do, at the first file that holds it; asked by the lint, it prints the lint's page too;
/// - clippy's prints its page alone;
/// - one with a gap says what it does not see;
/// - no rule lists ours, each as the command that explains it;
/// - the word exits 2, with what to give.
#[test]
fn a_rule_is_explained_by_what_the_list_says() {
    let tree = Tree::new("explain", "");
    let said = |rule: &str| {
        let said = tree.xtask(&format!("explain {rule}"));
        (said.exit, said.out)
    };
    let ours = "[NAME-005] Cargo.toml:1: A function takes no `bool` parameter: an enum names the choice, so that a call says what it chooses. Its findings carry the name of the lint that holds it: `clippy/fn_params_excessive_bools`. A fault that it refuses: `tools/xtask/planted/rust/fn_params_excessive_bools`. — fix: Replace the `bool` parameter with an enum of two named cases.\n";
    let page =
        |lint: &str| format!("https://rust-lang.github.io/rust-clippy/stable/index.html#{lint}\n");

    assert_eq!(said("NAME-005"), (Some(0), ours.to_owned()));
    assert_eq!(
        said("clippy/fn_params_excessive_bools"),
        (
            Some(0),
            ours.to_owned() + &page("fn_params_excessive_bools")
        )
    );
    assert_eq!(said("clippy/unwrap_used"), (Some(0), page("unwrap_used")));
    let unseen = said("SECRET-001").1;
    assert!(
        unseen.contains(
            " It does not see: A secret that one commit adds and a later one takes out, "
        )
    );
    let (exit, listed) = said("");
    assert_eq!(exit, Some(0));
    assert!(listed.contains("\ncargo xtask explain NAME-005  # A function takes no "));
    let refused = tree.xtask("explain no-rule");
    assert_eq!((refused.exit, refused.out.as_str()), (Some(2), ""));
    let why = "No rule of ours and no tool's is named `no-rule`. — fix: ";
    assert!(refused.err.contains(why), "{}", refused.err);
}

/// Every rule of the list points to what is there.
///
/// Scenario: each entry's files and its planted fault are looked up from the repository's root.
///
/// Expected behavior:
/// - each file that holds a rule exists;
/// - each planted fault is a folder, or a test that its file holds.
#[test]
fn every_rule_names_what_holds_it_and_a_fault_that_it_refuses() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let rules = fs::read_to_string(root.join("tools/xtask/rules.toml")).unwrap();
    let rules: Table = toml::from_str(&rules).unwrap();

    for (id, entry) in rules {
        for held in entry["held"].as_array().unwrap() {
            assert!(
                root.join(held.as_str().unwrap()).is_file(),
                "{id}: {held:?}"
            );
        }
        let case = entry["case"].as_str().unwrap();
        let there = case.split_once("::").map_or_else(
            || root.join(case).is_dir(),
            |(file, test)| {
                let text = fs::read_to_string(root.join(file)).unwrap_or_default();
                text.contains(&format!("\nfn {test}() {{"))
            },
        );
        assert!(there, "{id}: {case}");
    }
}
