// SPDX-License-Identifier: Apache-2.0
//! The tests of `cargo xtask ci owed`: what a change owes, read from a workspace's manifests and its crates' literal includes.

use super::commit;
use crate::tree::Tree;

/// Two members: `crates` publishes the contracts, and `packaging` reads it.
const MEMBERS: &str = r#"
[member.crates]
holds = "The code."
publishes = ["contracts"]
[member.crates.check.a]
run = "true"
report = "files"
fix = "a"
[member.packaging]
holds = "The packages."
reads = ["crates"]
[member.packaging.check.a]
run = "true"
report = "files"
fix = "a"
"#;

/// Returns a repository with one commit: a workspace of three crates, where `b` imports `a` and `lone` imports nothing, whose tests include a contract.
fn repository(name: &str) -> Tree {
    let tree = Tree::new(name, MEMBERS);
    tree.run("git init --quiet --initial-branch main");
    tree.write(".gitignore", "/target\n");
    tree.write("tools/xtask/door.toml", "held = [\"tools/xtask\"]\n");
    tree.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"3\"\nmembers = [\"crates/a\", \"crates/b\", \"crates/lone\"]\n",
    );
    let manifest = |name: &str, imports: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n{imports}")
    };
    tree.write("crates/a/Cargo.toml", &manifest("a", ""));
    tree.write(
        "crates/b/Cargo.toml",
        &manifest("b", "[dependencies]\na = { path = \"../a\" }\n"),
    );
    tree.write("crates/lone/Cargo.toml", &manifest("lone", ""));
    for name in ["a", "b", "lone"] {
        tree.write(&format!("crates/{name}/src/lib.rs"), "//! A crate.\n");
    }
    tree.write(
        "crates/a/tests/a.rs",
        "const X: &str = include_str!(\"../../../contracts/x.json\");\n",
    );
    tree.write("contracts/x.json", "{}\n");
    tree.write("README.md", "a\n");
    commit(&tree);
    tree
}

/// Returns what `ci owed` prints of a change to `file`.
fn owed(name: &str, file: &str) -> String {
    let tree = repository(name);
    let from = tree.run("git rev-parse HEAD").out.trim().to_owned();
    tree.write(file, "b\n");
    let to = commit(&tree);
    let said = tree.xtask(&format!("ci owed --between {from} {to}"));
    assert_eq!(said.exit, Some(0), "{}", said.err);
    said.out
}

/// A change owes the crates that it reaches, read from the workspace's manifests and from what a crate includes.
///
/// Scenario: a change to a file of `a`, which `b` imports; one to the contract that `a`'s tests include, which `crates` publishes; one to a file at the root that no member, crate or include holds; one to the tool, which the door holds.
///
/// Expected behavior:
/// - `a`'s file owes `crates` with `a` and `b`, and not `lone`;
/// - the contract owes `packaging`, which reads what `crates` publishes, with `a` and `b`, and so `crates`, which holds them;
/// - the root's file owes no member's checks and no test;
/// - the tool owes everything.
#[test]
fn a_change_owes_the_crates_that_it_reaches() {
    assert_eq!(
        owed("owed-crate", "crates/a/src/lib.rs"),
        "whole=no\nmembers=crates\ncrates=a b\n"
    );
    assert_eq!(
        owed("owed-contract", "contracts/x.json"),
        "whole=no\nmembers=crates packaging\ncrates=a b\n"
    );
    assert_eq!(
        owed("owed-root", "README.md"),
        "whole=no\nmembers=\ncrates=\n"
    );
    assert_eq!(
        owed("owed-held", "tools/xtask/a.rs"),
        "whole=yes\nmembers=\ncrates=\n"
    );
}

/// A change to a crate's manifest owes every crate's tests, read from the workspace's manifests, since one manifest can switch on a feature that another crate is built with.
///
/// Scenario: the manifest of `a`, which `lone` does not reach, gains a description.
///
/// Expected behavior:
/// - it owes `crates` with every crate, `lone` among them, and not `packaging`.
#[test]
fn a_crate_s_manifest_owes_every_crate() {
    let tree = repository("owed-manifest");
    let from = tree.run("git rev-parse HEAD").out.trim().to_owned();
    tree.write(
        "crates/a/Cargo.toml",
        "[package]\nname = \"a\"\nversion = \"0.0.0\"\nedition = \"2024\"\ndescription = \"A crate.\"\n",
    );
    let to = commit(&tree);

    let said = tree.xtask(&format!("ci owed --between {from} {to}"));

    assert_eq!(said.exit, Some(0), "{}", said.err);
    assert_eq!(said.out, "whole=no\nmembers=crates\ncrates=a b lone\n");
}

/// Where the tool's tests are owed and not everything is, each member that runs a part of them is owed, so that all of them run.
///
/// Scenario: the members are the repository's own, the tool's crate stands in the workspace beside the others, and the manifest of `a`, which the door does not hold, gains a description.
///
/// Expected behavior:
/// - it owes every crate, the tool among them, with `crates`, and with the two members that run the tool's tests, which `crates` leaves out: `tools`, and `terraform`, whose check `cases` runs those of the modules' checks.
#[test]
fn the_tool_s_tests_owe_each_member_that_runs_a_part_of_them() {
    let tree = repository("owed-tool");
    tree.takes("members.toml", "members.toml");
    let manifest = |name: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n")
    };
    let root = tree.read("Cargo.toml");
    let root = root.replace("\"crates/lone\"]", "\"crates/lone\", \"tools/xtask\"]");
    tree.write("Cargo.toml", &root);
    tree.write("tools/xtask/Cargo.toml", &manifest("xtask"));
    tree.write("tools/xtask/src/lib.rs", "//! The tool.\n");
    let from = commit(&tree);
    let described = format!("{}description = \"A crate.\"\n", manifest("a"));
    tree.write("crates/a/Cargo.toml", &described);
    let to = commit(&tree);

    let said = tree.xtask(&format!("ci owed --between {from} {to}"));

    assert_eq!(said.exit, Some(0), "{}", said.err);
    assert_eq!(
        said.out,
        "whole=no\nmembers=crates terraform tools\ncrates=a b lone xtask\n"
    );
}

/// A change to the TypeScript client's code alone owes the tests of the app, which imports it by its name.
///
/// Scenario: the members are the repository's own, and one file of the client's code changes.
///
/// Expected behavior:
/// - it owes `typescript`, which holds the file, and `ui`, which reads what `typescript` publishes, and no crate.
#[test]
fn the_client_s_code_owes_the_app_s_tests() {
    let tree = repository("owed-client");
    tree.takes("members.toml", "members.toml");
    let from = commit(&tree);
    tree.write("typescript/firstorder/src/send.ts", "b\n");
    let to = commit(&tree);

    let said = tree.xtask(&format!("ci owed --between {from} {to}"));

    assert_eq!(said.exit, Some(0), "{}", said.err);
    assert_eq!(said.out, "whole=no\nmembers=typescript ui\ncrates=\n");
}

/// A lock that is not of its form is a failure that names it, whether the change's head holds it or its base, and nothing is owed by what it says.
///
/// Scenario: a change writes a lock that is a table that never closes, and the next change writes a right one in its place.
///
/// Expected behavior:
/// - each change exits 2, with nothing on its output;
/// - each says first that the lock is not of its form, in the parser's words, and last to take an earlier one, have cargo write it, and commit it.
#[test]
fn a_lock_of_a_wrong_form_is_a_failure() {
    let tree = repository("owed-lock");
    let mut from = tree.run("git rev-parse HEAD").out.trim().to_owned();
    for lock in ["[open\n", "version = 4\n"] {
        tree.write("Cargo.lock", lock);
        let to = commit(&tree);

        let said = tree.xtask(&format!("ci owed --between {from} {to}"));

        let (exit, out, err) = said.whole();
        assert_eq!((exit, out.as_str()), (Some(2), ""), "{lock:?}: {err}");
        let opening = "tool `xtask` failed: `Cargo.lock` is not of its form: TOML parse error at ";
        assert!(err.starts_with(opening), "{lock:?}: {err}");
        let fix = " — fix: Take `Cargo.lock` from the last commit that holds one of its form, run `cargo metadata`, and commit the lock that it writes.\n";
        assert!(err.ends_with(fix), "{lock:?}: {err}");
        from = to;
    }
}

/// `ci owed` reads a change only between two commits that it is given by their ids.
///
/// Scenario: `ci owed` with no `--between`.
///
/// Expected behavior:
/// - it is refused, and says what it needs.
#[test]
fn owed_needs_its_two_commits() {
    let tree = Tree::new("owed-unasked", MEMBERS);
    let said = tree.xtask("ci owed");

    assert_eq!(said.exit, Some(2));
    assert!(
        said.err.contains("`ci owed` needs `--between`"),
        "{}",
        said.err
    );
}
