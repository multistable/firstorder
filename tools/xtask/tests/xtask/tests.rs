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

/// A test that fails is a finding at the line where it failed, and one that waits is ended, and a finding too, in the program's tests as in the tool's.
///
/// Scenario: a workspace has two crates, one of them named as the tool's is, and each has one test that holds, one that fails, and one that sleeps for a minute. The checks that run them are the two of this repository that run the program's tests and the tool's own, with its settings, and one more that would hide the test that fails. Then the first crate does not compile.
///
/// Expected behavior:
/// - the run exits 1 with the two of each crate, each from the check whose filter takes it, and none waits for a minute;
/// - the compiler's error is a finding at its line, and both checks meet it.
#[test]
fn a_test_that_fails_or_waits_is_a_finding() {
    let read = |path: &str| fs::read_to_string(format!("{ROOT}/{path}")).unwrap();
    let members: Table = toml::from_str(&read("members.toml")).unwrap();
    let checks = ["crates", "tools"].map(|member| {
        let keys = members["member"][member]["check"]["test"].as_table();
        let keys = keys
            .unwrap()
            .iter()
            .map(|(key, value)| match value.as_str() {
                // The runner refuses a filter of a program that a workspace lacks.
                Some(words) => format!("{key} = {words:?}\n").replace(
                    "&!(binary_id(=firstorder::postgres)&!test(/^unasked::/))",
                    "",
                ),
                None => format!("{key} = {}\n", value.as_integer().unwrap()),
            });
        let keys: String = keys.collect();
        format!("[member.{member}]\nholds = \"\"\n[member.{member}.check.test]\n{keys}")
    });
    let tree = Tree::new("tests", &checks.concat());
    // The runner refuses settings for a program that a workspace lacks, as most of these are here.
    let settings = read(".config/nextest.toml");
    let (settings, _) = settings
        .split_once("[[profile.default.overrides]]")
        .unwrap();
    let hidden = settings.replace("binary_id(=firstorder::postgres)", "test(it_fails)");
    assert_ne!(hidden, settings);
    tree.write(".config/nextest.toml", &hidden);
    let package = |name: &str| format!("[package]\nname = \"{name}\"\nedition = \"2024\"\n");
    let workspace = package("one") + "[workspace]\nmembers = [\"tools/xtask\"]\n";
    tree.write("Cargo.toml", &workspace);
    tree.write("src/lib.rs", TESTS);
    tree.write("tools/xtask/Cargo.toml", &package("xtask"));
    tree.write("tools/xtask/src/lib.rs", TESTS);
    tree.write("tools/xtask/tools.toml", &read("tools/xtask/tools.toml"));
    tree.tools();
    let locked = tree.run("cargo generate-lockfile --offline");
    assert_eq!(locked.exit, Some(0), "{}", locked.err);

    let ran = tree.xtask("verify");
    tree.write("src/lib.rs", "//! A planted library.\nfn one() -> u8 {}\n");
    let broken = tree.xtask("verify");

    assert_eq!(ran.exit, Some(1), "{}", ran.err);
    let said: Vec<&str> = ran.out.lines().collect();
    assert_eq!(said.len(), 4, "{}", ran.out);
    for (member, program, file) in [
        ("crates", "one::one", "src/lib.rs"),
        ("tools", "xtask::xtask", "tools/xtask/src/lib.rs"),
    ] {
        let waits = format!(
            "[TEST-027] {member}:1: The test `{program} it_waits` ran for its limit, and was ended. — fix: "
        );
        let fails = format!(
            "[test] {file}:8: The test `{program} it_fails` failed: assertion `left == right` failed: it is not left: 1 right: 2. — fix: "
        );
        for opening in [waits, fails] {
            let is_said = said.iter().any(|line| line.starts_with(&opening));
            assert!(is_said, "{opening}: {}", ran.out);
        }
    }
    assert!(
        broken.out.starts_with("[rustc/E0308] src/lib.rs:2: "),
        "{}",
        broken.out
    );
    // Cargo builds the crate as a library and as its tests at once, so a check meets the error once or twice.
    let met = "note: tools/test: no finding, and ";
    assert!(broken.err.contains(met), "{}", broken.err);
}

/// A run that is given a crate whose tests it leaves out is refused, since it would pass with none of them run; a crate that holds no test is not.
///
/// Scenario: a workspace has the crates `one` and `two`, which hold no test, and the tool's, and the three members whose checks run the tests, each as the repository's own `members.toml` has it, where a stand-in for the runner writes down its filters. A run of `crates` is given the tool's crate, alone, beside `one` and among every crate by its name; then `one`; then `one` and `two`. A run of the three members is given the tool's crate.
///
/// Expected behavior:
/// - each of the first three runs nothing and exits 2, and names the crate, the member that leaves it out and the two that run its tests;
/// - each other exits 0: the runner takes the tests of the crates that it was given alone, and in the run of the three, each of the tool's two checks takes its own.
#[test]
fn a_crate_whose_tests_a_run_leaves_out_is_refused() {
    let own = fs::read_to_string(format!("{ROOT}/members.toml")).unwrap();
    let own: Table = toml::from_str(&own).unwrap();
    let run = |member: &str, check: &str| {
        let run = own["member"][member]["check"][check]["run"].as_str();
        run.unwrap().to_owned()
    };
    let checks = [
        ("crates", "test"),
        ("tools", "test"),
        ("terraform", "cases"),
    ];
    let members = checks.map(|(member, check)| {
        running(member, "").replace(&format!("sh {member}.sh"), &run(member, check))
    });
    let filters = checks.map(|(member, check)| {
        let run = run(member, check);
        let (_, after) = run.split_once(" -E ").unwrap();
        after.split(' ').next().unwrap().to_owned()
    });
    let tree = Tree::new("tests-left-out", &members.concat());
    let folders = [("one", "one"), ("two", "two"), ("xtask", "tools/xtask")];
    let listed = folders.map(|(_, folder)| format!("\"{folder}\""));
    let listed = listed.join(", ");
    tree.write(
        "Cargo.toml",
        &format!("[workspace]\nresolver = \"3\"\nmembers = [{listed}]\n"),
    );
    for (name, folder) in folders {
        let package = format!("[package]\nname = \"{name}\"\nedition = \"2024\"\n");
        tree.write(&format!("{folder}/Cargo.toml"), &package);
        tree.write(&format!("{folder}/src/lib.rs"), "//! A crate.\n");
    }
    tree.write(
        "cargo-nextest",
        "#!/bin/sh\nwhile [ $# -gt 0 ]; do [ \"$1\" = -E ] && echo \"$2\" >> filters; shift; done\n",
    );
    tree.run("chmod +x cargo-nextest");
    let given = |members: &str, crates: &str| {
        tree.write(
            "given.sh",
            &format!(
                "rm -f filters && touch filters\nexec \"$1\" verify --tests --member '{members}' --crates '{crates}'\n"
            ),
        );
        let said = tree.run(&format!("sh given.sh {}", env!("CARGO_BIN_EXE_xtask")));
        let filters = tree.read("filters");
        let mut filters: Vec<String> = filters.lines().map(str::to_owned).collect();
        filters.sort();
        (said, filters)
    };

    for crates in ["xtask", "one xtask", "two xtask one"] {
        let (said, filters) = given("crates", crates);
        assert_eq!((said.exit, filters), (Some(2), Vec::new()), "{crates}");
        let why = "`--crates` names `xtask`, whose tests `crates` leaves out, so they would not run: `cargo xtask verify --tests --member \"tools terraform\"` runs them";
        assert!(said.err.contains(why), "{}", said.err);
    }
    let [program, tools, modules] = filters;
    let ones = format!("package(=one)&{program}");
    let twos = format!("package(=two)&{program}");
    let none = format!("package(=xtask)&{program}");
    for (members, crates, mut taken) in [
        ("crates", "one", vec![ones.clone()]),
        ("crates", "one two", vec![ones, twos]),
        (
            "crates tools terraform",
            "xtask",
            vec![none, tools, modules],
        ),
    ] {
        let (said, filters) = given(members, crates);
        taken.sort();
        assert_eq!((said.exit, filters), (Some(0), taken), "{}", said.err);
    }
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
