// SPDX-License-Identifier: Apache-2.0
//! The tests of `cargo xtask ci`: what a run owes, and the answer of `ci-ok`.

use crate::tree::Tree;

/// Five members: `docs` reads nothing, `site` reads `docs`, `book` reads `site`, `crates` stands alone, and `notes` owes no check.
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
[member.book]
holds = "The book."
reads = ["site"]
[member.book.check.a]
run = "true"
report = "files"
fix = "a"
[member.notes]
holds = "Notes."
"#;

/// What a run that owes everything prints.
const EVERYTHING: &str = "due=verify advisories\nwhole=yes\nmembers=\n";

/// Returns a repository of the members with one commit, and the files that judge a change: one of them in the folder of `crates`.
fn repository(name: &str) -> Tree {
    let tree = Tree::new(name, MEMBERS);
    tree.run("git init --quiet --initial-branch main");
    tree.write(".gitignore", "/target\n");
    tree.write(
        "tools/xtask/door.toml",
        "held = [\"tools/xtask\", \"members.toml\", \"crates/judge.toml\"]\n",
    );
    for file in [
        "crates/a.rs",
        "crates/judge.toml",
        "docs/a.md",
        "site/a.html",
        "book/a.md",
        "notes/a.md",
    ] {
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

/// Returns what the plan of a pull request prints, whose change `change` makes in the repository, with the base's answer `base` where there is one.
fn planned_by(name: &str, change: impl Fn(&Tree), base: Option<&str>) -> String {
    let tree = repository(name);
    let from = tree.run("git rev-parse HEAD").out.trim().to_owned();
    change(&tree);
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

/// Returns what the plan of a pull request that changes `file` prints.
fn planned(name: &str, file: &str, base: Option<&str>) -> String {
    planned_by(name, |tree| tree.write(file, "b\n"), base)
}

/// A pull request owes the members that it changes, and those that read them, however far.
///
/// Scenario: a pull request changes a file of `docs`; others a file of `crates` with the manifest, the lock or the policy of its dependencies; one a file of `notes`; one a file of `docsx`, a folder that only begins as `docs` does; one moves a file from `crates` to `docs`.
///
/// Expected behavior:
/// - the first owes `verify` of `docs`, of `site`, which reads it, and of `book`, which reads `site`;
/// - each of `Cargo.toml`, `Cargo.lock` and `deny.toml` owes the advisories too, of `crates` alone;
/// - `notes`, which owes no check, owes `verify` of no member: the scan of every file for secrets alone;
/// - `docsx` is of no member, so it owes everything;
/// - the move owes both the place it left and the place it went to.
#[test]
fn a_change_owes_what_it_touches_and_what_reads_it() {
    assert_eq!(
        planned("ci-docs", "docs/a.md", None),
        "due=verify\nwhole=no\nmembers=book docs site\n"
    );
    for file in ["Cargo.toml", "Cargo.lock", "deny.toml"] {
        let said = planned(&format!("ci-{file}"), &format!("crates/{file}"), None);
        assert_eq!(
            said, "due=verify advisories\nwhole=no\nmembers=crates\n",
            "{file}"
        );
    }
    assert_eq!(
        planned("ci-notes", "notes/a.md", None),
        "due=verify\nwhole=no\nmembers=\n"
    );
    assert_eq!(planned("ci-prefix", "docsx/a.md", None), EVERYTHING);
    let moved = planned_by(
        "ci-moved",
        |tree| {
            tree.run("git mv crates/a.rs docs/b.rs");
        },
        None,
    );
    assert_eq!(
        moved,
        "due=verify\nwhole=no\nmembers=book crates docs site\n"
    );
}

/// A change to what judges a change, to a file of no member, or to nothing, owes everything: the planted faults of the held paths.
///
/// Scenario: a pull request changes a file of the tool, which the door holds; one a held file in the folder of `crates`; one moves that held file into `docs`; one a file at the root that no member holds; one changes nothing.
///
/// Expected behavior:
/// - each owes every job, and `verify` whole.
#[test]
fn a_change_to_what_judges_owes_everything() {
    assert_eq!(
        planned("ci-held", "tools/xtask/src/plan.rs", None),
        EVERYTHING
    );
    assert_eq!(
        planned("ci-held-member", "crates/judge.toml", None),
        EVERYTHING
    );
    let moved = planned_by(
        "ci-held-moved",
        |tree| {
            tree.run("git mv crates/judge.toml docs/judge.toml");
        },
        None,
    );
    assert_eq!(moved, EVERYTHING);
    assert_eq!(planned("ci-root", "README.md", None), EVERYTHING);
    assert_eq!(planned_by("ci-empty", |_| {}, None), EVERYTHING);
}

/// A change is read from where it leaves its base, never with what the base gained since.
///
/// Scenario: a branch changes a file of `docs`, while `main` changes a file of `crates`; the plan is asked between `main` and the branch.
///
/// Expected behavior:
/// - it owes `docs` and its readers, and not `crates`.
#[test]
fn a_change_is_read_from_where_it_leaves_its_base() {
    let tree = repository("ci-fork");
    tree.run("git switch --quiet --create work");
    tree.write("docs/a.md", "b\n");
    let head = commit(&tree);
    tree.run("git switch --quiet main");
    tree.write("crates/a.rs", "b\n");
    let base = commit(&tree);
    let said = tree.xtask(&format!(
        "ci plan --event pull_request --between {base} {head}"
    ));
    assert_eq!(
        said.out, "due=verify\nwhole=no\nmembers=book docs site\n",
        "{}",
        said.err
    );
}

/// A pull request cannot narrow its own plan: what the base's planner owes stands, and a base that gives no plan owes everything. These are the planted faults of the plan read from main's side.
///
/// Scenario: a pull request changes a file of `docs`, and the base's planner answers that it owes `crates` and the advisories; then that it owes everything; then no plan; then a job it does not know; then a member that the change no longer has.
///
/// Expected behavior:
/// - the first run owes what either names;
/// - the others owe everything.
#[test]
fn a_change_cannot_narrow_its_own_plan() {
    let said = planned(
        "ci-wide",
        "docs/a.md",
        Some("due=verify advisories\nwhole=no\nmembers=crates\n"),
    );
    assert_eq!(
        said,
        "due=verify advisories\nwhole=no\nmembers=book crates docs site\n"
    );
    for (name, base) in [
        ("ci-whole", EVERYTHING),
        ("ci-none", "error: no such command\n"),
        ("ci-strange", "due=verify deploy\nwhole=no\nmembers=\n"),
        ("ci-gone", "due=verify\nwhole=no\nmembers=gone\n"),
    ] {
        assert_eq!(planned(name, "docs/a.md", Some(base)), EVERYTHING, "{name}");
    }
}

/// A run on `main`, on the schedule or by hand owes everything, and what cannot be planned is refused.
///
/// Scenario: the plan is asked for a push, the schedule, a run by hand; then for a pull request with no commits, an event it does not know, commits named by what is no id, and a tree with no `door.toml`.
///
/// Expected behavior:
/// - the first three owe everything, and the last two the rules of `main` too;
/// - the others exit 2 and say why, the last naming the file.
#[test]
fn every_other_run_owes_everything() {
    let tree = repository("ci-events");
    for (event, rules) in [
        ("push", ""),
        ("schedule", " rules"),
        ("workflow_dispatch", " rules"),
    ] {
        let owed = format!("due=verify advisories{rules}\nwhole=yes\nmembers=\n");
        assert_eq!(
            tree.xtask(&format!("ci plan --event {event}")).out,
            owed,
            "{event}"
        );
    }
    let head = tree.run("git rev-parse HEAD").out.trim().to_owned();
    for (line, why) in [
        (
            "ci plan --event pull_request".to_owned(),
            "names no base".to_owned(),
        ),
        (
            "ci plan --event issue_comment".to_owned(),
            "`issue_comment`".to_owned(),
        ),
        (
            format!("ci plan --event pull_request --between --output=x {head}"),
            "two commits by their ids".to_owned(),
        ),
    ] {
        let said = tree.xtask(&line);
        assert_eq!(said.exit, Some(2), "{line}");
        assert!(said.err.contains(&why), "{}", said.err);
    }
    assert!(!tree.run("test -e x").exit.eq(&Some(0)));
    tree.run("rm tools/xtask/door.toml");
    tree.write("docs/a.md", "c\n");
    let to = commit(&tree);
    let said = tree.xtask(&format!(
        "ci plan --event pull_request --between {head} {to}"
    ));
    assert_eq!(said.exit, Some(2));
    assert!(said.err.contains("`tools/xtask/door.toml`"), "{}", said.err);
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
        tree.xtask("ci verdict --due verify --jobs target/jobs.json")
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
