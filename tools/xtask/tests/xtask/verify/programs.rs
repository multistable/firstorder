// SPDX-License-Identifier: Apache-2.0
//! The programs that the tests start, run once before any test is timed: `cargo xtask programs`. A stand-in for nextest writes down its words and prints a listing, and a stand-in for a program of the workspace writes down that it ran.

use std::path::Path;

use toml::Table;

use crate::tree::{Said, Tree};

/// A stand-in for nextest. It writes its words and the folder that cargo builds in as a line of `nextest.log`; then fails as a build that fails does, where the file `build.fails` is there; or prints what `listing.json` holds.
const NEXTEST: &str = "#!/bin/sh\necho \"$* CARGO_TARGET_DIR=$CARGO_TARGET_DIR\" >> nextest.log\n[ -e build.fails ] && { echo 'error[E0308]: mismatched types' >&2; exit 101; }\ncat listing.json\n";

/// A listing as nextest prints one: the build's folder is the root, and it names the program `built/one`, and a library that is no program.
const LISTING: &str = r#"{"rust-build-meta": {"target-directory": "{root}", "non-test-binaries": {"one": [
    {"name": "one", "kind": "bin-exe", "path": "built/one"},
    {"name": "one", "kind": "cdylib", "path": "built/libone.dylib"}
]}}, "rust-suites": {}}"#;

/// A stand-in for a program of the workspace, which writes its words and whether it was given any input as a line of `one.ran`.
const ONE: &str =
    "#!/bin/sh\nread -r given && said=input || said=none\necho \"words=$# $said\" >> one.ran\n";

/// Returns a repository in whose root the stand-in for nextest stands, with `listing` as what it prints.
fn listed(name: &str, listing: &str) -> Tree {
    let tree = Tree::new(name, "");
    tree.write("cargo-nextest", NEXTEST);
    tree.write("listing.json", listing);
    tree.write("built/one", ONE);
    tree.write("built/libone.dylib", ONE);
    tree.run("chmod +x cargo-nextest built/one built/libone.dylib");
    tree
}

/// Runs the command in `tree`, and returns what it said, what nextest was given, and how the program ran.
fn ran(tree: &Tree) -> (Said, String, String) {
    let said = tree.xtask("programs");
    let read = |name: &str| tree.run(&format!("cat {name}")).out;
    (said, read("nextest.log"), read("one.ran"))
}

/// Each program that the listing names runs once, after nextest has listed the tests as its run builds them, and nothing else that the listing names runs.
///
/// Scenario: the command runs where nextest's listing names one program and a library.
///
/// Expected behavior:
/// - it exits 0, and prints nothing;
/// - nextest is given its listing of the workspace, in JSON, with the lockfile held, building in the checkout's own folder;
/// - the program runs once, with no words and no input, and the library never.
#[test]
fn each_program_that_the_listing_names_runs_once() {
    let tree = listed("programs-run", LISTING);

    let (said, given, run) = ran(&tree);

    assert_eq!(
        (said.exit, said.out.as_str()),
        (Some(0), ""),
        "{}",
        said.err
    );
    let target = tree.run("pwd").out.trim().to_owned() + "/target";
    let words = format!(
        "nextest list --locked --workspace --message-format json CARGO_TARGET_DIR={target}\n"
    );
    assert_eq!(given, words);
    assert_eq!(run, "words=0 none\n");
}

/// Crates that are named are listed alone, each in the place of the workspace, and their programs run as the workspace's do.
///
/// Scenario: the command runs for the crates `one` and `two`, with its form after them.
///
/// Expected behavior:
/// - it exits 0, and prints nothing;
/// - nextest is given its listing of `one` and `two`, each by `--package`, where it names the workspace otherwise;
/// - the program runs once.
#[test]
fn named_crates_are_listed_alone() {
    let tree = listed("programs-named", LISTING);

    let said = tree.xtask("programs --package one --package two --format json");
    let given = tree.run("cat nextest.log").out;

    assert_eq!(
        (said.exit, said.out.as_str()),
        (Some(0), ""),
        "{}",
        said.err
    );
    assert!(
        given.starts_with(
            "nextest list --locked --package one --package two --message-format json "
        ),
        "{given}"
    );
    assert_eq!(tree.run("cat one.ran").out, "words=0 none\n");
}

/// A build that fails runs nothing, and is left to the tests' check to say; a listing that cannot be read is a failed tool.
///
/// Scenario: the command runs where the build fails; and where nextest prints a line that is no listing.
///
/// Expected behavior:
/// - where the build fails, it exits 0 and prints nothing, and the program never runs;
/// - where the listing cannot be read, it exits 2, and says that nextest failed, and why.
#[test]
fn a_build_that_fails_runs_nothing_and_a_listing_that_cannot_be_read_fails() {
    let fails = listed("programs-build-fails", LISTING);
    fails.write("build.fails", "");
    let unread = listed("programs-unread", "error: no listing\n");

    let (built, _, run) = ran(&fails);
    let (read, _, _) = ran(&unread);

    assert_eq!(
        (built.exit, built.out.as_str()),
        (Some(0), ""),
        "{}",
        built.err
    );
    assert_eq!(run, "");
    assert_eq!(read.exit, Some(2), "{}", read.err);
    let failed = "tool `cargo-nextest` failed: What `cargo-nextest nextest list --locked --workspace --message-format json` printed is not a listing that names its programs.";
    assert!(read.err.contains(failed), "{}", read.err);
}

/// The repository runs the programs before any test is timed: of the checks of `crates`, which `verify` runs one after another in the file's order, `programs` comes before `test`.
///
/// Scenario: the repository's own `members.toml` is read.
///
/// Expected behavior:
/// - `crates` has both checks, and `programs` stands before `test`.
#[test]
fn the_programs_run_before_the_tests() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let members = std::fs::read_to_string(here.join("members.toml")).unwrap();
    let members: Table = toml::from_str(&members).unwrap();

    let checks = members["member"]["crates"]["check"].as_table().unwrap();

    let at = |name: &str| checks.keys().position(|check| check == name);
    let (programs, test) = (at("programs"), at("test"));
    assert!(programs.is_some() && test.is_some(), "{checks:?}");
    assert!(programs < test, "{programs:?} {test:?}");
}
