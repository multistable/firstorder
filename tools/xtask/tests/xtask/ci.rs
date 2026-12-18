// SPDX-License-Identifier: Apache-2.0
//! The tests of `cargo xtask ci`: what a run owes, and the answer of `ci-ok`.

use crate::tree::Tree;

/// Four members: `docs` reads nothing, `site` reads `docs`, `crates` stands alone, and `notes` owes no check.
const MEMBERS: &str = r#"
[member.crates]
holds = "The code."
[member.crates.check.a]
run = "true"
report = "files"
fix = "a"
[member.docs]
holds = "The prose."
[member.docs.check.a]
run = "true"
report = "files"
fix = "a"
[member.site]
holds = "The pages."
reads = ["docs"]
[member.site.check.a]
run = "true"
report = "files"
fix = "a"
[member.notes]
holds = "Notes."
"#;

/// Returns a repository of the three members with one commit, and the files that judge a change.
fn repository(name: &str) -> Tree {
    let tree = Tree::new(name, MEMBERS);
    tree.run("git init --quiet --initial-branch main");
    tree.write(".gitignore", "/target\n");
    tree.write(
        "tools/xtask/door.toml",
        "held = [\"tools/xtask\", \"members.toml\"]\n",
    );
    for file in ["crates/a.rs", "docs/a.md", "site/a.html", "notes/a.md"] {
        tree.write(file, "a\n");
    }
    commit(&tree);
    tree
}

/// Commits all that is there, and returns the commit.
fn commit(tree: &Tree) -> String {
    tree.run("git add --all");
    let said = tree.run("git commit --quiet --allow-empty --message all");
    assert_eq!(said.exit, Some(0), "{}", said.err);
    tree.run("git rev-parse HEAD").out.trim().to_owned()
}

/// Returns what the plan of a pull request that changes `file` prints, with the base's answer `base` where there is one.
fn planned(name: &str, file: &str, base: Option<&str>) -> String {
    let tree = repository(name);
    let from = tree.run("git rev-parse HEAD").out.trim().to_owned();
    tree.write(file, "b\n");
    let to = commit(&tree);
    let mut line = format!("ci plan --event pull_request --between {from} {to}");
    if let Some(base) = base {
        tree.write("target/base.txt", base);
        line += " --base target/base.txt";
    }
    let said = tree.xtask(&line);
    assert_eq!(said.exit, Some(0), "{}", said.err);
    said.out
}

/// A pull request owes the members that it changes, and those that read them.
///
/// Scenario: a pull request changes a file of `docs`; another a file of `crates`, and the manifest of its dependencies; a third a file of `notes`.
///
/// Expected behavior:
/// - the first owes `verify` alone, of `docs` and of `site`, which reads it;
/// - the second owes `verify` and the advisories, of `crates` alone;
/// - a change to `notes`, which owes no check, owes `verify` of no member: the scan of every file for secrets alone.
#[test]
fn a_change_owes_what_it_touches_and_what_reads_it() {
    let said = planned("ci-docs", "docs/a.md", None);
    assert_eq!(said, "due=verify\nmembers=docs site\n");
    let said = planned("ci-crates", "crates/Cargo.lock", None);
    assert_eq!(said, "due=verify advisories\nmembers=crates\n");
    assert_eq!(
        planned("ci-notes", "notes/a.md", None),
        "due=verify\nmembers=\n"
    );
}

/// A change to what judges a change, or to a file of no member, owes everything: the planted faults of the held paths.
///
/// Scenario: a pull request changes a file of the tool, which the door holds; another, a file at the root that no member holds.
///
/// Expected behavior:
/// - each owes every job and every member.
#[test]
fn a_change_to_what_judges_owes_everything() {
    let everything = "due=verify advisories\nmembers=crates docs site\n";
    assert_eq!(
        planned("ci-held", "tools/xtask/src/plan.rs", None),
        everything
    );
    assert_eq!(planned("ci-root", "README.md", None), everything);
}

/// A pull request cannot narrow its own plan: what the base's planner owes stands, and a base that gives no plan owes everything. These are the planted faults of the plan read from main's side.
///
/// Scenario: a pull request changes a file of `docs`, and the base's planner, which its change cannot reach, answers that it owes `crates` and the advisories; then it answers with no plan, and then with a job it does not know.
///
/// Expected behavior:
/// - the first run owes what either names;
/// - the other two owe everything.
#[test]
fn a_change_cannot_narrow_its_own_plan() {
    let base = "due=verify advisories\nmembers=crates\n";
    let said = planned("ci-wide", "docs/a.md", Some(base));
    assert_eq!(said, "due=verify advisories\nmembers=crates docs site\n");
    let everything = "due=verify advisories\nmembers=crates docs site\n";
    let said = planned("ci-none", "docs/a.md", Some("error: no such command\n"));
    assert_eq!(said, everything);
    let said = planned(
        "ci-strange",
        "docs/a.md",
        Some("due=verify deploy\nmembers=\n"),
    );
    assert_eq!(said, everything);
}

/// A run on `main`, on the schedule or by hand owes everything, and an event that the workflow does not answer is refused.
///
/// Scenario: the plan is asked for a push, the schedule, a run by hand, a pull request with no commits, and an event it does not know.
///
/// Expected behavior:
/// - the first three owe everything;
/// - the last two exit 2 and say why.
#[test]
fn every_other_run_owes_everything() {
    let tree = repository("ci-events");
    for event in ["push", "schedule", "workflow_dispatch"] {
        let said = tree.xtask(&format!("ci plan --event {event}"));
        assert_eq!(
            said.out, "due=verify advisories\nmembers=crates docs site\n",
            "{event}"
        );
    }
    for (event, why) in [
        ("pull_request", "names no base"),
        ("issue_comment", "`issue_comment`"),
    ] {
        let said = tree.xtask(&format!("ci plan --event {event}"));
        assert_eq!(said.exit, Some(2), "{event}");
        assert!(said.err.contains(why), "{}", said.err);
    }
}

/// `ci-ok` is green only where the plan and every job that the run owes succeeded.
///
/// Scenario: the verdict is asked of a run whose jobs all succeeded, and the advisories were not owed and skipped; then of runs where an owed job was skipped, cancelled, is missing, or the plan failed, or a job that was not owed failed; then of a list that cannot be read.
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
        tree.xtask("ci verdict --due due=verify --jobs target/jobs.json")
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
    for (jobs, line, word) in [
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
    ] {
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
        tree.xtask("ci verdict --due verify --jobs target/jobs.json")
            .exit,
        Some(2)
    );
}
