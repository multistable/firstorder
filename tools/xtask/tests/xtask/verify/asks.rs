// SPDX-License-Identifier: Apache-2.0
//! A check that asks for a variable: it runs only where the caller has set it to `yes`, and any other run says so.

use std::fs;
use std::path::Path;

use toml::Table;

use crate::tree::{Said, Tree};

/// The variable that the checks here ask for.
const VARIABLE: &str = "FIRSTORDER_TEST_ASKED";

/// The member `crates`, with a lint, a test check that asks for nothing and one that asks for [`VARIABLE`]; and the member `other`, whose one check asks for it too. Each check adds a line to `ran`, its name and what it has in the variable.
const MEMBERS: &str = r#"
[member.crates]
holds = "The crates."
[member.crates.check.lints]
run = "sh ran.sh lints"
report = "files"
fix = "x"
[member.crates.check.test]
run = "sh ran.sh test"
kind = "test"
limit = 60
report = "files"
fix = "x"
[member.crates.check.server]
run = "sh ran.sh server"
kind = "test"
limit = 60
asks = "FIRSTORDER_TEST_ASKED"
report = "files"
fix = "x"
[member.other]
holds = "Another."
[member.other.check.server]
run = "sh ran.sh other"
kind = "test"
limit = 60
asks = "FIRSTORDER_TEST_ASKED"
report = "files"
fix = "x"
"#;

/// Returns the note of a run on the check `check`, which it left out.
fn note(check: &str) -> String {
    format!(
        "note: `{check}` did not run: it asks for `{VARIABLE}=yes`, any other value is as unset, and `members.toml` says why; set it so to run the check\n"
    )
}

/// Returns a repository of [`MEMBERS`].
fn asking(name: &str) -> Tree {
    let tree = Tree::new(name, MEMBERS);
    tree.write("ran.sh", "echo \"$1 $FIRSTORDER_TEST_ASKED\" >> ran\n");
    tree
}

/// Runs `verify` with `words` in `tree`, with the variables `with`, and returns what it said and the checks that ran, in the order of their names.
fn verified(tree: &Tree, words: &str, with: &[(&str, &str)]) -> (Said, Vec<String>) {
    tree.write("ran", "");
    let line = format!("{} verify {words}", env!("CARGO_BIN_EXE_xtask"));
    let said = tree.run_with(&line, with);
    let mut ran: Vec<String> = tree.read("ran").lines().map(str::to_owned).collect();
    ran.sort();
    (said, ran)
}

/// A check that asks for a variable runs where the caller has set it to `yes`, and with it; where it is unset, or holds anything else, the check does not run, and the run says so each time.
///
/// Scenario: two members, each with a check that asks for one variable, and one of them with two that ask for nothing; the members are checked with the variable unset, with it empty, with it set to `no`, `0`, `1`, `true`, `YES` and `yes` with a space after it, and with it set to `yes`.
///
/// Expected behavior:
/// - each run exits 0;
/// - in each case but the last, the two checks that ask for nothing run alone, and a note names each check that did not run, and the variable with the one value that asks;
/// - in the last, all four run, each with the variable, and no note says that one did not.
#[test]
fn a_check_that_asks_for_a_variable_runs_only_where_it_is_yes() {
    let tree = asking("asks-variable");

    let others = ["", "no", "0", "1", "true", "YES", "yes "];
    for other in [None].into_iter().chain(others.map(Some)) {
        let with: Vec<_> = other.map(|value| (VARIABLE, value)).into_iter().collect();
        let (said, ran) = verified(&tree, "", &with);
        assert_eq!(said.exit, Some(0), "{}", said.err);
        let had = other.unwrap_or_default();
        assert_eq!(ran, [format!("lints {had}"), format!("test {had}")]);
        let notes = note("crates/server") + &note("other/server");
        assert!(said.err.starts_with(&notes), "{}", said.err);
    }

    let (said, ran) = verified(&tree, "", &[(VARIABLE, "yes")]);
    assert_eq!(said.exit, Some(0), "{}", said.err);
    assert_eq!(ran, ["lints yes", "other yes", "server yes", "test yes"]);
    assert!(!said.err.contains("did not run"), "{}", said.err);
}

/// A run that leaves out the checks that run tests says nothing of one that asks for a variable, and a run of nothing but such a check is refused: it never passes as a run.
///
/// Scenario: with the variable unset, the members are checked with `--fast`; then the member whose one check asks for it is checked alone.
///
/// Expected behavior:
/// - the first exits 0, runs the lint alone, and names no check that did not run;
/// - the second exits 2, runs nothing, names the check, and says that nothing was checked.
#[test]
fn a_run_of_nothing_but_a_check_that_asks_is_refused() {
    let tree = asking("asks-alone");

    let (fast, ran) = verified(&tree, "--fast", &[]);
    assert_eq!(fast.exit, Some(0), "{}", fast.err);
    assert_eq!(ran, ["lints "]);
    assert!(!fast.err.contains("did not run"), "{}", fast.err);

    let (alone, ran) = verified(&tree, "--member other", &[]);
    assert_eq!((alone.exit, ran), (Some(2), Vec::new()), "{}", alone.err);
    let refused = note("other/server") + "xtask: Nothing was checked: ";
    assert!(alone.err.starts_with(&refused), "{}", alone.err);
}

/// A run that leaves a check out is no whole run, so it does not say that an entry of the list of known findings covers less than it says, since only that check may meet what the entry names.
///
/// Scenario: the list, as `main` holds it, names one finding that no check makes; the members are checked with the variable unset, and with it set.
///
/// Expected behavior:
/// - unset, the run exits 0 and finds nothing;
/// - set, it finds that the entry covers less than it says (`KNOWN-001`).
#[test]
fn a_run_that_leaves_a_check_out_judges_no_known_finding() {
    let tree = asking("asks-known");
    tree.run("git init --quiet");
    tree.write(
        "known.toml",
        "[[known]]\nrule = \"test\"\npath = \"gone.rs\"\ncount = 1\nreason = \"old\"\n",
    );
    tree.run("git add --all");
    tree.run("git commit --quiet --message base");
    tree.run("git update-ref refs/remotes/origin/main HEAD");

    let (part, _) = verified(&tree, "", &[]);
    let (whole, _) = verified(&tree, "", &[(VARIABLE, "yes")]);

    assert_eq!((part.exit, &*part.out), (Some(0), ""), "{}", part.err);
    assert_eq!(
        whole.placed(),
        ["[KNOWN-001] known.toml:1"],
        "{}",
        whole.err
    );
}

/// The value by which a caller asks the tool for a check is the one by which the tests that start a real Postgres are asked for, and so is the variable: the two are written once each, in the tool and in those tests, since neither can read the other's code.
///
/// Scenario: the variable and the value that those tests read are taken from their own source, and the variable that their check asks for from the repository's `members.toml`; the members are checked with that value in the variable that the checks here ask for.
///
/// Expected behavior:
/// - the variable is the one of `members.toml`;
/// - every check that asks runs.
#[test]
fn the_tests_of_a_real_postgres_are_asked_for_by_the_tools_own_value() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let read = |path: &str| fs::read_to_string(here.join(path)).unwrap();
    let place = read("crates/hosts/firstorder/tests/postgres/place.rs");
    let constant = |name: &str| {
        let (_, after) = place
            .split_once(&format!("\nconst {name}: &str = \""))
            .unwrap();
        after.split_once('"').unwrap().0
    };
    let members: Table = toml::from_str(&read("members.toml")).unwrap();
    let asks = &members["member"]["crates"]["check"]["server"]["asks"];
    let tree = asking("asks-by-one-value");

    let (said, ran) = verified(&tree, "", &[(VARIABLE, constant("YES"))]);

    assert_eq!(asks.as_str(), Some(constant("ASKS")));
    assert_eq!(said.exit, Some(0), "{}", said.err);
    let names: Vec<&str> = ran
        .iter()
        .filter_map(|line| line.split(' ').next())
        .collect();
    assert_eq!(names, ["lints", "other", "server", "test"]);
}
