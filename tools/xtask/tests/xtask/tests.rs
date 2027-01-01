// SPDX-License-Identifier: Apache-2.0
//! How a test that fails is said, by the real runner with the repository's own settings; and which checks run the tests, and in what turn.

use std::fs;

use toml::Table;

use crate::tree::{ROOT, Tree};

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
/// Scenario: a library has one test that holds, one that fails, and one that sleeps for a minute. The check that runs them is the one of this repository that runs the tool's own, with its settings, and one more that would hide the test that fails. Then the library does not compile.
///
/// Expected behavior:
/// - the run exits 1 with the two, and neither waits for a minute;
/// - the compiler's error is a finding at its line.
#[test]
fn a_test_that_fails_or_waits_is_a_finding() {
    let read = |path: &str| fs::read_to_string(format!("{ROOT}/{path}")).unwrap();
    let members: Table = toml::from_str(&read("members.toml")).unwrap();
    let keys = members["member"]["tools"]["check"]["test"].as_table();
    let keys = keys
        .unwrap()
        .iter()
        .map(|(key, value)| match value.as_str() {
            // The runner refuses a filter of a package that a workspace lacks, too.
            Some(words) => format!("{key} = {words:?}\n").replace("=xtask", "=one"),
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

/// Each of the tool's tests is run by one member: those of the checks of the Terraform modules, which need Terraform and tflint, by `terraform`, and every other by `tools`; and each other test by one check of `crates`: those that start a real Postgres by the one that asks first, and the rest by the other.
///
/// Scenario: the filters that the three members' checks of tests give the runner are read from the repository's own `members.toml`.
///
/// Expected behavior:
/// - that of `terraform` takes the tool's tests that stand in a module `modules`, and no other, and that of `tools` every other of the tool's;
/// - that of the check `server` of `crates` takes one test program of the host, but for its tests of the refusal of a run that nobody asked for, and no other, and the check asks for a variable;
/// - that of its check `test` takes every test but the tool's and those of `server`, so that none is run by no check.
#[test]
fn each_test_of_the_tool_is_run_by_one_member() {
    let members = fs::read_to_string(format!("{ROOT}/members.toml")).unwrap();
    let members: Table = toml::from_str(&members).unwrap();
    let filter = |member: &str, check: &str| {
        let run = members["member"][member]["check"][check]["run"].as_str();
        let (_, after) = run.unwrap().split_once(" -E ").unwrap();
        after.split(' ').next().unwrap().to_owned()
    };

    let [tools, modules] = [filter("tools", "test"), filter("terraform", "cases")];
    let every_other = filter("crates", "test");
    let server = filter("crates", "server");
    let asks = members["member"]["crates"]["check"]["server"]["asks"].as_str();

    assert_eq!(modules, "package(=xtask)&test(/(^|::)modules::/)");
    assert_eq!(tools, "package(=xtask)&!test(/(^|::)modules::/)");
    assert_eq!(
        server,
        "binary_id(=firstorder::postgres)&!test(/^unasked::/)"
    );
    assert_eq!(asks, Some("FIRSTORDER_TEST_POSTGRES_SERVER"));
    assert_eq!(every_other, format!("!package(=xtask)&!({server})"));
}

/// Returns a member `name` with the line `more`, and with one check of the test kind, which runs the script `name`.sh within 20 s.
fn running(name: &str, more: &str) -> String {
    format!(
        "[member.{name}]\nholds = \"\"\n{more}[member.{name}.check.t]\nrun = \"sh {name}.sh\"\nkind = \"test\"\nlimit = 20\nreport = \"files\"\nfix = \"x\"\n"
    )
}

/// Returns a script that waits half a second at the most for the file `began`, and then says in `order` that `name` ended.
fn waiting(name: &str) -> String {
    format!(
        "tries=0\nuntil [ -e began ] || [ $tries = 25 ]; do sleep 0.02; tries=$((tries + 1)); done\necho {name} >> order\n"
    )
}

/// Returns what the scripts of `tree` say in `order` in the run `line`, which finds nothing.
fn order(tree: &Tree, line: &str) -> String {
    tree.run("rm -f began order");
    let said = tree.run(line);
    assert_eq!(said.exit, Some(0), "{}{}", said.out, said.err);
    tree.read("order")
}

/// Every member's tests begin once the checks that run no test have ended, whichever member has them, so that a test shares the machine with other tests alone.
///
/// Scenario: of two members, `east` has one check that runs no test, which waits half a second for the test of `west` to begin, and then says that it ended; and `west` has one test, which says that it began. Both are checked, with no flag, with `--fast` and with `--tests`.
///
/// Expected behavior:
/// - in the run with no flag, the test begins after the other check has ended;
/// - with `--fast` that check runs alone, and with `--tests` the test does.
#[test]
fn every_member_s_tests_wait_for_the_checks_that_run_no_test() {
    let lint = running("east", "").replace("kind = \"test\"\n", "");
    let tree = Tree::new("tests-last", &(lint + &running("west", "")));
    tree.write("east.sh", &waiting("east"));
    tree.write("west.sh", "touch began\necho west >> order\n");
    let verify = format!("{} verify", env!("CARGO_BIN_EXE_xtask"));

    assert_eq!(order(&tree, &verify), "east\nwest\n");
    assert_eq!(order(&tree, &format!("{verify} --fast")), "east\n");
    assert_eq!(order(&tree, &format!("{verify} --tests")), "west\n");
}

/// In a run of both, the tool's tests begin once the program's have ended, so that the machine has no more tests at a time than it has cores; in a run without the program's they begin at once.
///
/// Scenario: the members `crates` and `tools` stand as the repository's own `members.toml` has them, each with one stand-in for its tests: that of `crates` waits half a second for that of `tools` to begin, and then says that it ended; that of `tools` says that it began. Both are checked, in a run of every member and in one that names the two; and then `tools` alone.
///
/// Expected behavior:
/// - in each run of both, `tools` begins after `crates` has ended;
/// - alone, `tools` runs, and nothing of `crates` does.
#[test]
fn the_tool_s_tests_wait_for_the_program_s_in_a_run_of_both() {
    let own = fs::read_to_string(format!("{ROOT}/members.toml")).unwrap();
    let own: Table = toml::from_str(&own).unwrap();
    let after = |name: &str| {
        let after = own["member"][name].get("after");
        after.map_or_else(String::new, |after| format!("after = {after}\n"))
    };
    let both = ["crates", "tools"].map(|name| running(name, &after(name)));
    let tree = Tree::new("tests-turn", &both.concat());
    tree.write("crates.sh", &waiting("crates"));
    tree.write("tools.sh", "touch began\necho tools >> order\n");
    tree.write(
        "named.sh",
        "exec \"$1\" verify --tests --member 'tools crates'\n",
    );
    let xtask = env!("CARGO_BIN_EXE_xtask");

    for (line, said) in [
        (format!("{xtask} verify --tests"), "crates\ntools\n"),
        (format!("sh named.sh {xtask}"), "crates\ntools\n"),
        (format!("{xtask} verify --tests --member tools"), "tools\n"),
    ] {
        assert_eq!(order(&tree, &line), said, "{line}");
    }
}

/// A run checks the members that it names, and runs them at once, as a run of every member does; names that are not all members', or no name, are refused, and so is a member that is to run after one that does not stand above it.
///
/// Scenario: two members' checks each wait until the other's has begun, and a third's fails. A run names the two, in one word; then it names one of them and one that is no member; then none, as an empty word, which a shell gives where a list was lost. Then the first member is said to run after the second, which stands below it.
///
/// Expected behavior:
/// - the first run ends with both content, and says that it ran those two alone;
/// - the second and the third exit 2 and check nothing: the one names the stray name and the members that there are, and the other says that no member is named;
/// - the last exits 2, and names the member and the one that it waits for.
#[test]
fn the_members_that_a_run_names_run_at_once() {
    let members = ["east", "west", "south"].map(|name| running(name, ""));
    let tree = Tree::new("tests-named", &members.concat());
    for (own, other) in [("east", "west"), ("west", "east")] {
        tree.write(
            &format!("{own}.sh"),
            &format!("touch {own}.began\nuntil [ -e {other}.began ]; do sleep 0.02; done\n"),
        );
    }
    tree.write("south.sh", "exit 1\n");
    let named = |names: &str| {
        tree.write(
            "named.sh",
            &format!("exec \"$1\" verify --member '{names}'\n"),
        );
        tree.run(&format!("sh named.sh {}", env!("CARGO_BIN_EXE_xtask")))
    };

    let both = named("west east");
    assert_eq!(
        (both.exit, both.out.as_str()),
        (Some(0), ""),
        "{}",
        both.err
    );
    let sum = "in 2 commands, the checks of east, west, ";
    assert!(both.err.contains(sum), "{}", both.err);
    for (names, why) in [
        (
            "east north",
            "`north` is no member: the members are `east`, `west`, `south`",
        ),
        (
            "",
            "`--member` names no member, so nothing would be checked: the members are `east`, `west`, `south`",
        ),
    ] {
        let said = named(names);
        assert_eq!((said.exit, said.out), (Some(2), String::new()), "{names}");
        assert!(said.err.contains(why), "{}", said.err);
    }
    let [_, west, south] = members;
    let waiting = running("east", "after = \"west\"\n");
    tree.write("members.toml", &[waiting, west, south].concat());
    let said = named("east west");
    assert_eq!((said.exit, said.out), (Some(2), String::new()));
    let why = "`east`: `after` names `west`, which is no member above it";
    assert!(said.err.contains(why), "{}", said.err);
}
