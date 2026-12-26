// SPDX-License-Identifier: Apache-2.0
//! Each shell and each form of starting one that SEC-001 lists, planted in a program of its own, beside what looks like one and starts none. The folder `planted/rust/SEC-001/` holds the rule's faults as a program writes them.

use crate::tree::Tree;

/// The cases of `each_shell_is_refused_in_each_form_that_the_rule_lists`, a line each: the program's file, the line of its finding or `-` for none, and the code that its one line holds.
const SHELLS: &str = r##"
crates/sh.rs | 2 | Command::new("sh")
crates/bash.rs | 2 | Command::new("bash")
crates/dash.rs | 2 | Command::new("dash")
crates/zsh.rs | 2 | Command::new("zsh")
crates/at.rs | 2 | Command::new("/usr/bin/sh")
crates/raw.rs | 2 | Command::new(r"sh")
crates/hashed.rs | 2 | Command::new(r#"sh"#)
crates/whole.rs | 2 | std::process::Command::new("sh")
crates/listed.rs | 2 | ["exec", "a", "sh", "-c", title]
crates/flags.rs | 2 | ["exec", "a", "sh", "-euc", title]
crates/raw-flag.rs | 2 | ["exec", "a", "sh", r#"-c"#, title]
tools/xtask/src/a.rs | 2 | Command::new("sh")
crates/ends.rs | - | Command::new("refresh")
crates/own.rs | - | ["git", "-c", "color.ui=false"]
crates/names.rs | - | ["bash", "dash", "sh", "zsh"]
crates/other.rs | - | Other::new("sh")
crates/tests/a.rs | - | Command::new("sh")
crates/a/tests.rs | - | Command::new("sh")
"##;

/// A program that starts a shell is refused, whichever of the listed shells it is, and in each form that the rule lists.
///
/// Scenario: the check of our rules, as `members.toml` runs it, reads one program for each case. In the refused ones a `Command`, named alone or by its path, is given a shell by its bare name, by a path or as a raw string, or a list of arguments hands a shell a script; one stands in the tool's own sources. In the others a program's name ends as a shell's does, `-c` follows another program's name, shells' names stand in a list, something other than a `Command` is given one, or the file is a test's.
///
/// Expected behavior:
/// - each refused program holds one finding, SEC-001's, at the line of the shell, which says what `explain SEC-001` says to do;
/// - no other program holds one.
#[test]
fn each_shell_is_refused_in_each_form_that_the_rule_lists() {
    let tree = Tree::ruled("planted-shells", "crates", "SEC-001");
    let mut refused = Vec::new();
    for case in SHELLS.trim().lines() {
        let [file, line, code] =
            <[&str; 3]>::try_from(case.split(" | ").collect::<Vec<_>>()).unwrap();
        tree.write(file, &format!("fn main() {{\n    let _ = {code};\n}}\n"));
        if line != "-" {
            refused.push(format!("[SEC-001] {file}:{line}"));
        }
    }
    refused.sort();

    let said = tree.xtask("verify");

    assert_eq!(said.exit, Some(1), "{}{}", said.out, said.err);
    assert_eq!(said.placed(), refused, "{}", said.out);
    tree.says_explained(&said.out, "[SEC-001] ", "SEC-001");
}
