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
/// - the first three owe every member, the advisories, and the last two the rules of `main` too;
/// - the last two exit 2 and say why.
#[test]
fn every_other_run_owes_everything() {
    let tree = repository("ci-events");
    for (event, rules) in [
        ("push", ""),
        ("schedule", " rules"),
        ("workflow_dispatch", " rules"),
    ] {
        let said = tree.xtask(&format!("ci plan --event {event}"));
        let owed = format!("due=verify advisories{rules}\nmembers=crates docs site\n");
        assert_eq!(said.out, owed, "{event}");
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

/// An action that is not pinned by its commit is refused, by the check of the workflows that `members.toml` lists.
///
/// Scenario: the check runs over a workflow whose one step takes an action by its tag, then by its commit.
///
/// Expected behavior:
/// - the first exits 1 with a finding of `zizmor/unpinned-uses` at the step's line;
/// - the second exits 0.
#[test]
fn an_unpinned_action_is_refused() {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let check = "[member.one.check.workflows]\nrun = \"zizmor --offline --config zizmor.yml --format json .github\"\nreport = \"zizmor\"\nfix = \"x\"\n";
    let tree = Tree::new("ci-zizmor", &format!("[member.one]\nholds = \"\"\n{check}"));
    tree.write(
        "tools/xtask/tools.toml",
        &std::fs::read_to_string(here.join("tools.toml")).unwrap(),
    );
    tree.write(
        "zizmor.yml",
        &std::fs::read_to_string(here.join("../../zizmor.yml")).unwrap(),
    );
    tree.tools();
    let step = |uses: &str| {
        format!(
            "name: a\non: push\npermissions: {{}}\njobs:\n  a:\n    runs-on: ubuntu-24.04\n    steps:\n      - uses: {uses}\n        with:\n          persist-credentials: false\n"
        )
    };
    tree.write(".github/workflows/a.yml", &step("actions/checkout@v4"));
    let said = tree.xtask("verify");
    assert_eq!(said.exit, Some(1), "{}{}", said.out, said.err);
    assert!(
        said.out
            .starts_with("[zizmor/unpinned-uses] .github/workflows/a.yml:8: "),
        "{}",
        said.out
    );
    tree.write(
        ".github/workflows/a.yml",
        &step("actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1"),
    );
    let said = tree.xtask("verify");
    assert_eq!(said.exit, Some(0), "{}{}", said.out, said.err);
}

/// The rules that GitHub applies to `main` are held to the file that names them.
///
/// Scenario: the file names two rules, one with parameters; the API answers with both, with more parameters than named; then with one missing, one whose parameter differs, and one more that the file does not name.
///
/// Expected behavior:
/// - the first exits 0;
/// - the second exits 1, with one finding of `CI-003` for each difference, each at the line of the rule it is about, or at the head for the rule not named.
#[test]
fn the_rules_of_main_are_those_the_file_names() {
    let tree = repository("ci-rules");
    tree.write(".github/rules.toml", "[[rule]]\ntype = \"deletion\"\n\n[[rule]]\ntype = \"pull_request\"\n\n[rule.parameters]\nallowed_merge_methods = [\"squash\"]\n");
    let judged = |live: &str| {
        tree.write("target/rules.json", live);
        tree.xtask("ci rules --live target/rules.json")
    };
    let both = r#"[{"type": "deletion"}, {"type": "pull_request", "parameters": {"allowed_merge_methods": ["squash"], "required_approving_review_count": 0}}]"#;
    let said = judged(both);
    assert_eq!(
        (said.exit, said.out.as_str()),
        (Some(0), ""),
        "{}",
        said.err
    );
    let drifted = r#"[{"type": "pull_request", "parameters": {"allowed_merge_methods": ["merge"]}}, {"type": "creation"}]"#;
    let said = judged(drifted);
    assert_eq!(said.exit, Some(1));
    let lines: Vec<&str> = said.out.lines().collect();
    assert_eq!(lines.len(), 3, "{}", said.out);
    for (line, at, word) in [
        (lines[0], 1, "no rule `deletion`"),
        (lines[1], 4, "`pull_request` does not have"),
        (lines[2], 1, "`creation`, which"),
    ] {
        assert!(
            line.starts_with(&format!("[CI-003] .github/rules.toml:{at}: ")) && line.contains(word),
            "{line}"
        );
    }
}

/// `.github/CODEOWNERS` gives each held path to the maintainer, and nothing else: the same list as `tools/xtask/door.toml`.
///
/// Scenario: both files of this repository are read.
///
/// Expected behavior:
/// - the paths of the one are those of the other, each once, and every line names the same owners.
#[test]
fn the_code_owners_are_the_held_paths() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let door: toml::Table =
        toml::from_str(&std::fs::read_to_string(root.join("tools/xtask/door.toml")).unwrap())
            .unwrap();
    let held: Vec<&str> = door["held"]
        .as_array()
        .unwrap()
        .iter()
        .map(|path| path.as_str().unwrap())
        .collect();
    let owners = std::fs::read_to_string(root.join(".github/CODEOWNERS")).unwrap();
    let lines: Vec<Vec<&str>> = owners
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .map(|line| line.split_whitespace().collect())
        .collect();
    let paths: Vec<&str> = lines
        .iter()
        .map(|words| words[0].trim_start_matches('/').trim_end_matches('/'))
        .collect();
    assert_eq!(paths, held);
    let first = &lines[0][1..];
    assert!(
        !first.is_empty() && lines.iter().all(|words| &words[1..] == first),
        "{owners}"
    );
}
