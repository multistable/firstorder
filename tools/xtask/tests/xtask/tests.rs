// SPDX-License-Identifier: Apache-2.0
//! How a test that fails is said, by the real runner with the repository's own settings.

use std::fs;
use std::path::Path;

use toml::Table;

use crate::tree::Tree;

/// A library whose tests each go wrong in their own way, but for one.
const TESTS: &str = "//! A planted library.

#[test]
fn it_holds() {}

#[test]
fn it_fails() {
    assert_eq!(1, 2, \"it is not\");
}

#[test]
fn it_waits() {
    std::thread::sleep(std::time::Duration::from_secs(60));
}
";

/// A test that fails is a finding at the line where it failed, and one that waits is ended, and a finding too.
///
/// Scenario: a library has one test that holds, one that fails, and one that sleeps for a minute. The check that runs them is the one of this repository, with its settings, and one more that would hide the test that fails. Then the library does not compile.
///
/// Expected behavior:
/// - the run exits 1 with the two, and neither waits for a minute;
/// - the compiler's error is a finding at its line.
#[test]
fn a_test_that_fails_or_waits_is_a_finding() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let read = |path: &str| fs::read_to_string(here.join(path)).unwrap();
    let members: Table = toml::from_str(&read("members.toml")).unwrap();
    let keys = members["member"]["crates"]["check"]["test"].as_table();
    let keys = keys
        .unwrap()
        .iter()
        .map(|(key, value)| match value.as_str() {
            // The runner refuses a filter of a package or a program that a workspace lacks, too.
            Some(words) => format!("{key} = {words:?}\n")
                .replace("=xtask", "=one")
                .replace(
                    "&!(binary_id(=firstorder::postgres)&!test(/^unasked::/))",
                    "",
                ),
            None => format!("{key} = {}\n", value.as_integer().unwrap()),
        });
    let keys: String = keys.collect();
    let check = format!("[member.one]\nholds = \"\"\n[member.one.check.test]\n{keys}");
    let tree = Tree::new("tests", &check);
    // The runner refuses settings for a package that a workspace lacks, as the tool's are here.
    let settings = read(".config/nextest.toml");
    let (settings, _) = settings
        .split_once("[[profile.default.overrides]]")
        .unwrap();
    let hidden = settings.replace("binary_id(=firstorder::postgres)", "test(it_fails)");
    assert_ne!(hidden, settings);
    tree.write(".config/nextest.toml", &hidden);
    let package = "[package]\nname = \"one\"\nedition = \"2024\"\n[workspace]\n";
    tree.write("Cargo.toml", package);
    tree.write("src/lib.rs", TESTS);
    tree.write("tools/xtask/tools.toml", &read("tools/xtask/tools.toml"));
    tree.tools();
    let locked = tree.run("cargo generate-lockfile --offline");
    assert_eq!(locked.exit, Some(0), "{}", locked.err);

    let ran = tree.xtask("verify");
    tree.write("src/lib.rs", "//! A planted library.\nfn one() -> u8 {}\n");
    let broken = tree.xtask("verify");

    assert_eq!(ran.exit, Some(1), "{}", ran.err);
    let said: Vec<&str> = ran.out.lines().collect();
    assert_eq!(said.len(), 2, "{}", ran.out);
    let waits =
        "[TEST-027] one:1: The test `one::one it_waits` ran for its limit, and was ended. — fix: ";
    assert!(said[0].starts_with(waits), "{}", said[0]);
    let fails = "[test] src/lib.rs:8: The test `one::one it_fails` failed: assertion `left == right` failed: it is not left: 1 right: 2. — fix: ";
    assert!(said[1].starts_with(fails), "{}", said[1]);
    assert!(
        broken.out.starts_with("[rustc/E0308] src/lib.rs:2: "),
        "{}",
        broken.out
    );
}

/// Each of the tool's tests is run by one member: those of the checks of the Terraform modules, which need Terraform and tflint, by `terraform`, and every other by `crates`; and each other test by one check of `crates`: those that start a real Postgres by the one that asks first, and the rest by the other.
///
/// Scenario: the filters that the two members' checks of tests give the runner are read from the repository's own `members.toml`.
///
/// Expected behavior:
/// - that of `terraform` takes the tool's tests that stand in a module `modules`, and no other;
/// - that of the check `server` of `crates` takes one test program of the host, but for its tests of the refusal of a run that nobody asked for, and no other, and the check asks for a variable;
/// - that of its check `test` takes every test but those of the two, so that none is run by neither.
#[test]
fn each_test_of_the_tool_is_run_by_one_member() {
    let members = concat!(env!("CARGO_MANIFEST_DIR"), "/../../members.toml");
    let members: Table = toml::from_str(&fs::read_to_string(members).unwrap()).unwrap();
    let filter = |member: &str, check: &str| {
        let run = members["member"][member]["check"][check]["run"].as_str();
        let (_, after) = run.unwrap().split_once(" -E ").unwrap();
        after.split(' ').next().unwrap().to_owned()
    };

    let [every_other, modules] = [filter("crates", "test"), filter("terraform", "cases")];
    let server = filter("crates", "server");
    let asks = members["member"]["crates"]["check"]["server"]["asks"].as_str();

    assert_eq!(modules, "package(=xtask)&test(/(^|::)modules::/)");
    assert_eq!(
        server,
        "binary_id(=firstorder::postgres)&!test(/^unasked::/)"
    );
    assert_eq!(asks, Some("FIRSTORDER_TEST_POSTGRES_SERVER"));
    assert_eq!(every_other, format!("!({modules})&!({server})"));
}
