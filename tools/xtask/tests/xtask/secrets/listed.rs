// SPDX-License-Identifier: Apache-2.0
//! What the scan for secrets makes of a list of what to pass over.

use serde_json::Value;

use super::token;
use crate::tree::Tree;

/// A list of what to pass over that a variable names hides nothing from the scan, though the scanner reads it where it runs alone.
///
/// Scenario: a repository holds a token in one file, and a list that names the token as the scanner's own report does. The scanner runs alone with the variable that names the list, and then the scan runs with it.
///
/// Expected behavior:
/// - the scanner alone finds nothing, so the list is one that it reads;
/// - the scan names the file at its line, and exits 1.
#[test]
fn a_list_that_a_variable_names_hides_nothing_from_the_scan() {
    let tree = Tree::new("listed", "");
    for file in ["tools/xtask/tools.toml", "tools/xtask/betterleaks.toml"] {
        tree.takes(file, file);
    }
    tree.tools();
    tree.write(".gitignore", "/target/\n");
    tree.run("git init --quiet");
    tree.write("a.txt", &format!("a = \"{}\"\n", token()));
    let alone = "target/tools/bin/betterleaks filesystem --no-banner --validate=false --analyze=false --output - a.txt";
    let report: Value = serde_json::from_str(&tree.run(alone).out).unwrap();
    let mark = report.pointer("/findings/0/match/fingerprint").unwrap();
    tree.write("target/list", mark.as_str().unwrap());
    let listed = [("BETTERLEAKS_IGNORE_FILE", "target/list")];

    let alone = tree.run_with(alone, &listed);
    let line = format!("{} secrets", env!("CARGO_BIN_EXE_xtask"));
    let said = tree.run_with(&line, &listed);

    assert_eq!(alone.exit, Some(0), "{}", alone.err);
    let place = ["[betterleaks/github-pat] a.txt:1"];
    assert_eq!(said.placed(), place, "{}", said.err);
    assert_eq!(said.exit, Some(1));
}
