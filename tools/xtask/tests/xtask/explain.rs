// SPDX-License-Identifier: Apache-2.0
//! What `explain` says of a rule, and what the list of rules points to.

use std::fs;
use std::path::Path;

use toml::Table;

use crate::tree::Tree;

/// `explain` prints a rule of ours as a finding of it, points to a tool's own page for a tool's rule, and refuses one that nothing names.
///
/// Scenario: one of ours by its id, the same by the lint that holds it, a lint of clippy's that no rule of ours is held by, the finding of ruff's formatter, ruff's name of code that does not parse, no rule at all, and a word that is no rule.
///
/// Expected behavior:
/// - ours prints the rule, why, its planted fault and what to do, at the first file that holds it; asked by the lint, it prints the lint's page too;
/// - clippy's prints its page alone;
/// - the formatter's names the command that lays out every file of its check, which takes no path, since a finding's path is from the root and the command's from `python/`;
/// - code that does not parse is pointed to its own message, and not to a rule of ruff's, which ruff has none of;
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
    assert_eq!(
        said("clippy/indexing_slicing"),
        (Some(0), page("indexing_slicing"))
    );
    let layout = "\nruff's formatter lays the file out otherwise: `uv run --directory python --locked ruff format` lays out every file that the check reads as the settings of `python/pyproject.toml` ask\n";
    let formatter = said("ruff/unformatted");
    assert_eq!(formatter.0, Some(0));
    assert!(formatter.1.ends_with(layout), "{}", formatter.1);
    let unparsed =
        "ruff could not read the file as Python: the message names what did not parse, and where\n";
    assert_eq!(said("ruff/invalid-syntax"), (Some(0), unparsed.to_owned()));
    let unseen = said("SECRET-001").1;
    assert!(unseen.contains(
        " It does not see: In `verify`, a secret that one commit adds and a later one takes out, "
    ));
    let unseen = " It does not see: A case of ours that a `use` names alone, without its set, and a form inside a macro but `matches!`. Nor a set of ours";
    assert!(said("SUM-001").1.contains(unseen));
    let (exit, listed) = said("");
    assert_eq!(exit, Some(0));
    assert!(listed.contains("\ncargo xtask explain NAME-005  # A function takes no "));
    assert!(!listed.contains("{most}"), "{listed}");
    let refused = tree.xtask("explain no-rule");
    assert_eq!((refused.exit, refused.out.as_str()), (Some(2), ""));
    let why = "No rule of ours and no tool's is named `no-rule`. — fix: ";
    assert!(refused.err.contains(why), "{}", refused.err);
}

/// A number that a tool's settings must repeat is the one that the rule gives.
///
/// Scenario: `most` of the two rules that another tool holds is read beside that tool's settings.
///
/// Expected behavior:
/// - the pattern and the message of ast-grep's rule say the first, and so does oxlint's setting;
/// - nextest ends a test after the second.
#[test]
fn a_tool_is_set_to_the_number_that_the_rule_gives() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let read = |path: &str| fs::read_to_string(root.join(path)).unwrap();
    let rules: Table = toml::from_str(&read("tools/xtask/rules.toml")).unwrap();
    let most = |rule: &str| rules[rule]["most"].as_integer().unwrap();

    let long = read("tools/xtask/rules/STRUCT-001.yml");
    let lines = most("STRUCT-001");
    assert!(long.contains(&format!(
        "\nmessage: The file holds more than {lines} lines.\n"
    )));
    assert!(long.contains(&format!("){{{lines}}}\\s*\\S'\n")), "{long}");
    let oxlint = read(".oxlintrc.jsonc");
    let setting = format!("\"eslint/max-lines\": [\"error\", {{ \"max\": {lines} }}]");
    assert!(oxlint.contains(&setting), "{oxlint}");
    let tests: Table = toml::from_str(&read(".config/nextest.toml")).unwrap();
    let slow = &tests["profile"]["default"]["slow-timeout"];
    let seconds = format!("{}s", most("TEST-027"));
    assert_eq!(slow["period"].as_str(), Some(&*seconds));
    assert_eq!(slow["terminate-after"].as_integer(), Some(1));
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
        // A planted case is the rule's own: its folder by its id, or a crate that names it, and it holds a fault.
        let faulted = |folder: &str, mark: &str| {
            let files = fs::read_dir(root.join(folder))
                .into_iter()
                .flatten()
                .flatten();
            let mut texts = files.map(|file| fs::read_to_string(file.path()).unwrap_or_default());
            texts.any(|text| {
                let lists = |line: &str| {
                    let (_, said) = line.split_once(mark)?;
                    let (rules, _) = said.split_once(": ")?;
                    let rules = rules.split(", shown at ").next()?;
                    Some(rules.split(" and ").any(|rule| rule.trim() == id))
                };
                // A file of a rule's folder is its fault, where it does not say that it is none.
                let named = mark.is_empty() || text.lines().any(|line| lists(line) == Some(true));
                named && !text.contains("No fault: ")
            })
        };
        let program = ["rust", "typescript"]
            .iter()
            .find_map(|faults| case.strip_prefix(&format!("tools/xtask/planted/{faults}/")));
        if let Some(rule) = program {
            // Or the folder of a lint that holds it, which its findings show.
            let shown = entry
                .get("shown")
                .and_then(|shown| shown.as_array())
                .into_iter()
                .flatten();
            let mut lints = shown.filter_map(|lint| lint.as_str()?.split_once('/'));
            let own = rule == id || lints.any(|(_, lint)| lint == rule);
            assert!(own, "{id}: its case is another rule's");
            assert!(faulted(case, ""), "{id}: no fault is planted in `{case}`");
        } else if case.starts_with("tools/xtask/planted/crates/") {
            let mark = "The fault of ";
            let crates = fs::read_dir(root.join(case))
                .into_iter()
                .flatten()
                .flatten();
            let deep = crates
                .filter(|one| one.path().is_dir())
                .any(|one| faulted(one.path().to_str().unwrap(), mark));
            assert!(
                faulted(case, mark) || deep,
                "{id}: no crate of `{case}` names it"
            );
        }
    }
}
