// SPDX-License-Identifier: Apache-2.0
//! The tests of `cargo xtask ci`: the repository that the plan's tests read, the answer of `ci-ok`, and the reference of an image that the pins name.

mod owed;
mod plan;

use toml::Table;

use crate::tree::{ROOT, Tree, unread};

/// Seven members: `docs` reads nothing and publishes its `api`, `site` reads `docs`, `book` reads `site`, `crates` stands alone, `lib` holds the workspace's two crates, `j` and `k`, each with a check that runs tests and one that runs none; `style` owes the one that runs none alone, and `notes` owes no check.
const MEMBERS: &str = r#"
[member.crates]
holds = "The code."
[member.crates.check.a]
run = "true"
report = "files"
fix = "a"
[member.crates.check.t]
run = "true"
kind = "test"
report = "files"
fix = "t"
[member.docs]
holds = "The prose."
publishes = ["docs/api"]
[member.docs.check.a]
run = "true"
report = "files"
fix = "a"
[member.docs.check.t]
run = "true"
kind = "test"
report = "files"
fix = "t"
[member.site]
holds = "The pages."
reads = ["docs"]
[member.site.check.a]
run = "true"
report = "files"
fix = "a"
[member.site.check.t]
run = "true"
kind = "test"
report = "files"
fix = "t"
[member.book]
holds = "The book."
reads = ["site"]
[member.book.check.a]
run = "true"
report = "files"
fix = "a"
[member.book.check.t]
run = "true"
kind = "test"
report = "files"
fix = "t"
[member.lib]
holds = "A library that nothing reads."
[member.lib.check.a]
run = "true"
report = "files"
fix = "a"
[member.lib.check.t]
run = "true"
kind = "test"
report = "files"
fix = "t"
[member.style]
holds = "What the code looks like."
[member.style.check.a]
run = "true"
report = "files"
fix = "a"
[member.notes]
holds = "Notes."
"#;

/// Returns a repository of the members with one commit, a workspace of two crates that import nothing, `j` and `k`, in the folder of `lib`, and the files that judge a change: one of them in the folder of `crates`.
fn repository(name: &str) -> Tree {
    let tree = Tree::new(name, MEMBERS);
    tree.run("git init --quiet --initial-branch main");
    tree.write(".gitignore", "/target\n");
    tree.write(
        "tools/xtask/door.toml",
        "held = [\"tools/xtask\", \"members.toml\", \"crates/judge.toml\"]\n",
    );
    tree.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"3\"\nmembers = [\"lib/j\", \"lib/k\"]\n",
    );
    for name in ["j", "k"] {
        tree.write(
            &format!("lib/{name}/Cargo.toml"),
            &format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n"),
        );
    }
    for file in [
        "crates/a.rs",
        "crates/judge.toml",
        "docs/a.md",
        "site/a.html",
        "book/a.md",
        "lib/a.rs",
        "lib/j/src/lib.rs",
        "lib/k/src/lib.rs",
        "docs/api/a.md",
        "notes/a.md",
        "style/a.md",
    ] {
        tree.write(file, "a\n");
    }
    commit(&tree);
    tree
}

/// Commits all that is there, and returns the commit.
fn commit(tree: &Tree) -> String {
    tree.commit("all")
}

/// `ci-ok` is green only where the plan and every job that the run owes succeeded.
///
/// Scenario: the verdict is asked of a run whose jobs all succeeded, and the advisories were not owed and skipped; then of runs where an owed job was skipped, cancelled, is missing or has not ended, or the plan failed or was skipped, or a job that was not owed failed or was cancelled; then of a list that cannot be read.
///
/// Expected behavior:
/// - the first exits 0 and prints nothing;
/// - each of the others exits 1, with one finding of `CI-001` that names the job at its line of the workflow;
/// - the last exits 2.
#[test]
fn a_run_is_green_only_where_every_owed_job_succeeded() {
    let tree = repository("ci-verdict");
    tree.write(
        ".github/workflows/ci.yml",
        "jobs:\n  plan:\n  verify:\n  advisories:\n  ci-ok:\n",
    );
    let judged = |jobs: &[(&str, &str)]| {
        let listed: Vec<String> = jobs
            .iter()
            .map(|(name, ended)| format!("{{\"name\": \"{name}\", \"conclusion\": {ended}}}"))
            .collect();
        tree.write(
            "target/jobs.json",
            &format!("{{\"jobs\": [{}]}}", listed.join(", ")),
        );
        tree.xtask("ci verdict --due due=verify --members crates --jobs target/jobs.json")
    };
    let green = [
        ("plan", "\"success\""),
        ("verify", "\"success\""),
        ("advisories", "\"skipped\""),
        ("ci-ok", "null"),
    ];
    let said = judged(&green);
    assert_eq!(
        (said.exit, said.out.as_str()),
        (Some(0), ""),
        "{}",
        said.err
    );
    for (jobs, line, word) in unready() {
        let said = judged(&jobs);
        assert_eq!(said.exit, Some(1), "{jobs:?}");
        let start = format!("[CI-001] .github/workflows/ci.yml:{line}: ");
        assert!(
            said.out.starts_with(&start)
                && said.out.contains(word)
                && said.out.lines().count() == 1,
            "{}",
            said.out
        );
    }
    tree.write("target/jobs.json", "{\"jobs\": [{\"name\"");
    assert_eq!(
        tree.xtask("ci verdict --due verify --members crates --jobs target/jobs.json")
            .exit,
        Some(2)
    );
}

/// A job's name and how it ended, as GitHub writes it.
type Job = (&'static str, &'static str);

/// A run that is not green: its jobs, the line of the job that keeps it so, and a word of what is said of that job.
type Unready = (Vec<Job>, usize, &'static str);

/// Returns runs that are not green: each one's jobs, the line of the job that keeps it so, and a word of what is said of that job.
fn unready() -> Vec<Unready> {
    vec![
        (
            vec![("plan", "\"success\""), ("verify", "\"skipped\"")],
            3,
            "`skipped`",
        ),
        (
            vec![("plan", "\"success\""), ("verify", "\"cancelled\"")],
            3,
            "`cancelled`",
        ),
        (vec![("plan", "\"success\"")], 3, "is not in the run"),
        (
            vec![("plan", "\"failure\""), ("verify", "\"success\"")],
            2,
            "`failure`",
        ),
        (
            vec![
                ("plan", "\"success\""),
                ("verify", "\"success\""),
                ("advisories", "\"failure\""),
            ],
            4,
            "does not owe",
        ),
        (
            vec![("plan", "\"success\""), ("verify", "null")],
            3,
            "has not ended",
        ),
        (
            vec![("plan", "\"skipped\""), ("verify", "\"success\"")],
            2,
            "`skipped`",
        ),
        (
            vec![
                ("plan", "\"success\""),
                ("verify", "\"success\""),
                ("advisories", "\"cancelled\""),
            ],
            4,
            "does not owe",
        ),
    ]
}

/// Returns the value of `key` in the plan that `out` prints.
fn planned<'a>(out: &'a str, key: &str) -> &'a str {
    let mut lines = out.lines();
    lines.find_map(|line| line.strip_prefix(key)).unwrap()
}

/// A pull request that owes a test is green only where each job that runs its tests ran and passed: the planted faults of the tests' own jobs.
///
/// Scenario: a pull request changes a file of `docs` and one of `crates`, whose tests it owes; the jobs and the members that its plan names are given to `ci-ok`'s judge, as the workflow gives them, with a run in which each of the other jobs succeeded, and one of the two that run tests succeeded, was skipped, was cancelled, has not ended, or is not in the list, as in a run of a workflow that has no such job; first `tests`, and then `other-tests`.
///
/// Expected behavior:
/// - the run in which both succeeded is green, and prints nothing;
/// - each of the others exits 1, with one finding, at the line of that job in the workflow, which says how it ended.
#[test]
fn a_run_that_left_out_the_tests_that_it_owes_is_refused() {
    let tree = repository("ci-verdict-tests");
    tree.write(
        ".github/workflows/ci.yml",
        "jobs:\n  plan:\n  verify:\n  tests:\n  other-tests:\n  bundle:\n  program:\n  ci-ok:\n",
    );
    let from = commit(&tree);
    tree.write("docs/a.md", "b\n");
    tree.write("crates/a.rs", "b\n");
    let to = commit(&tree);
    let plan = tree.xtask(&format!(
        "ci plan --event pull_request --between {from} {to}"
    ));
    let (due, members) = (planned(&plan.out, "due="), planned(&plan.out, "members="));
    // The words of a line are the arguments of what it runs, and each list is one argument.
    tree.write(
        "target/judge.sh",
        &format!(
            "exec \"$1\" ci verdict --due \"{due}\" --members \"{members}\" --jobs target/jobs.json\n"
        ),
    );
    let judged = |job: &'static str, tests: Option<&str>| {
        let others = [
            "plan",
            "verify",
            "tests",
            "other-tests",
            "bundle",
            "program",
        ];
        let others = others.into_iter().filter(|name| *name != job);
        let listed: Vec<String> = others
            .map(|name| (name, "\"success\""))
            .chain(tests.map(|ended| (job, ended)))
            .map(|(name, ended)| format!("{{\"name\": \"{name}\", \"conclusion\": {ended}}}"))
            .collect();
        tree.write(
            "target/jobs.json",
            &format!("{{\"jobs\": [{}]}}", listed.join(", ")),
        );
        let said = tree.run(&format!(
            "sh target/judge.sh {}",
            env!("CARGO_BIN_EXE_xtask")
        ));
        let found: Vec<String> = said
            .out
            .lines()
            .map(|line| line.split(" — fix: ").next().unwrap().to_owned())
            .collect();
        (said.exit, found)
    };

    for (job, at) in [("tests", 4), ("other-tests", 5)] {
        assert_eq!(judged(job, Some("\"success\"")), (Some(0), Vec::new()));
        for (tests, how) in [
            (Some("\"skipped\""), "ended `skipped`"),
            (Some("\"cancelled\""), "ended `cancelled`"),
            (Some("null"), "has not ended"),
            (None, "is not in the run"),
        ] {
            let line = format!(
                "[CI-001] .github/workflows/ci.yml:{at}: The job `{job}`, which the run owes, {how}."
            );
            assert_eq!(judged(job, tests), (Some(1), vec![line]), "{job} {tests:?}");
        }
    }
}

/// Returns the script of the last step of the job `job` of the repository's own workflow, as the workflow's shell runs it.
fn script(job: &str) -> String {
    let workflow = std::fs::read_to_string(format!("{ROOT}/.github/workflows/ci.yml")).unwrap();
    let (_, own) = workflow.split_once(&format!("\n  {job}:\n")).unwrap();
    let opens_another = |line: &&str| line.starts_with("  ") && !line.starts_with("   ");
    let own: Vec<&str> = own
        .lines()
        .take_while(|line| !opens_another(line))
        .collect();
    let at = own
        .iter()
        .rposition(|line| line.trim() == "run: |")
        .unwrap();
    let script = own.iter().skip(at + 1).map(|line| line.trim_start());
    script.collect::<Vec<_>>().join("\n") + "\n"
}

/// Each member that owes a test is run by one of the two jobs that run a pull request's tests, and by one alone; and a job whose part came empty refuses the run.
///
/// Scenario: the plan of a run that owes everything is read from the repository's own `members.toml`, and the script of each of the two jobs runs as the repository's own workflow holds it, with a stand-in for cargo that writes down each word that it is given. Then the script of `tests` runs with no member and with `tools` alone, and that of `other-tests` with no member and with `crates` alone, as where the plan was lost on its way.
///
/// Expected behavior:
/// - `tests` runs the tests of `crates`, with every crate's, and `other-tests`, in one command, those of each other member that owes a check of the test kind;
/// - each of the last four exits 1, says that the plan was lost, and runs nothing.
#[test]
fn each_member_s_tests_are_run_by_one_of_the_two_jobs() {
    let tree = Tree::opened("ci-parts");
    tree.write(
        "cargo",
        "#!/bin/sh\nfor word; do printf '<%s>' \"$word\" >> cargo.log; done\n",
    );
    tree.run("chmod +x cargo");
    let ran = |job: &str, members: &str, crates: &str| {
        tree.write("target/job.sh", &script(job));
        tree.write("cargo.log", "");
        let shell = "bash --noprofile --norc -euo pipefail target/job.sh";
        let said = tree.run_with(shell, &[("MEMBERS", members), ("CRATES", crates)]);
        (said.exit, tree.read("cargo.log"), said.out)
    };
    let plan = tree.xtask("ci plan --event push").out;
    let (members, crates) = (planned(&plan, "members="), planned(&plan, "crates="));
    let own: Table = toml::from_str(&tree.read("members.toml")).unwrap();
    let tests = |member: &str| {
        let checks = own["member"][member]
            .get("check")
            .and_then(|one| one.as_table());
        let mut kinds = checks.into_iter().flat_map(|one| one.values());
        kinds.any(|check| check.get("kind").and_then(|kind| kind.as_str()) == Some("test"))
    };
    let mut others: Vec<&str> = own["member"]
        .as_table()
        .unwrap()
        .keys()
        .map(String::as_str)
        .filter(|name| *name != "crates" && tests(name))
        .collect();
    others.sort_unstable();
    assert!(others.contains(&"tools"), "{others:?}");

    let program = "<xtask><verify><--tests><--member><crates><--crates><*><--format><github>";
    let other = format!(
        "<xtask><verify><--tests><--member>< {}><--format><github>",
        others.join(" ")
    );
    for (job, words) in [("tests", program), ("other-tests", other.as_str())] {
        let (exit, log, _) = ran(job, members, crates);
        assert_eq!((exit, log.as_str()), (Some(0), words), "{job}");
    }
    for (job, members) in [
        ("tests", ""),
        ("tests", "tools"),
        ("other-tests", ""),
        ("other-tests", "crates"),
    ] {
        let (exit, log, out) = ran(job, members, "");
        assert_eq!((exit, log.as_str()), (Some(1), ""), "{job} {members}");
        assert!(out.contains("the plan was lost on its way"), "{out}");
    }
}

/// The workflow takes an image's pinned reference from the tool's own reader of the pins, which reads the row in any layout that TOML allows, and says so where no image has the name.
///
/// Scenario: the pins hold the image `postgres` with its keys in another order than the repository's, with no spaces round `=`, and with a comment after its header; the tool is asked for `postgres`, then for `redis`, which is pinned nowhere.
///
/// Expected behavior:
/// - `postgres` prints its reference as the workflow takes it, and exits 0;
/// - `redis` prints nothing, exits 2, and says that no image of that name is pinned.
#[test]
fn an_image_s_reference_is_read_as_the_pins_say_it() {
    let tree = Tree::new("ci-image", MEMBERS);
    let digest = "a".repeat(64);
    tree.write(
        "tools/xtask/tools.toml",
        &format!(
            "[[image]] # the tests' server\nreference=\"example.org/postgres:16.15@sha256:{digest}\"\nversion=\"16.15\"\nname=\"postgres\"\n"
        ),
    );
    let said = tree.xtask("ci image --name postgres");
    assert_eq!(said.exit, Some(0), "{}", said.err);
    assert_eq!(
        said.out,
        format!("reference=example.org/postgres:16.15@sha256:{digest}\n")
    );
    let said = tree.xtask("ci image --name redis");
    assert_eq!(said.exit, Some(2));
    assert_eq!(said.out, "");
    assert!(said.err.contains("pins no image `redis`"), "{}", said.err);
}

/// A file that a command of CI cannot read is a failure that names it, and is told apart from one that was not written whole.
///
/// Scenario: `ci verdict` is given a list of jobs, and `ci rules` the settings of the repository's branch, while nobody may open the file; then `ci rules` runs while nobody may open the rules that it compares them with; `ci owed` runs over a change while nobody may open the file that lists what judges a change, and then a source of a crate; and `ci image` asks for an image while nobody may open the pins.
///
/// Expected behavior:
/// - each exits 2, prints nothing, and says in one line that the file cannot be read, by the path that it was given or by its path from the root, and to see that it can be.
#[test]
fn a_file_that_a_command_of_ci_cannot_read_is_named() {
    let tree = repository("ci-unread");
    let (from, to) = (commit(&tree), commit(&tree));
    let rules = ".github/rules.toml";
    tree.write(rules, "");
    tree.write("target/given.json", "{}");
    let owed = format!("ci owed --between {from} {to}");
    let runs = [
        (
            "target/given.json",
            "ci verdict --due verify --members crates --jobs target/given.json",
        ),
        ("target/given.json", "ci rules --live target/given.json"),
        (rules, "ci rules --live target/given.json"),
        ("tools/xtask/door.toml", &owed),
        ("lib/j/src/lib.rs", &owed),
        ("tools/xtask/tools.toml", "ci image --name postgres"),
    ];

    let said = runs.map(|(file, line)| tree.closed(file, || tree.xtask(line)).whole());

    assert_eq!(said, runs.map(|(file, _)| unread(file)));
}
