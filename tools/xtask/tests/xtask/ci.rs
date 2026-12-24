// SPDX-License-Identifier: Apache-2.0
//! The tests of `cargo xtask ci`: what a run owes, and the answer of `ci-ok`.

mod owed;

use crate::tree::Tree;

/// Six members: `docs` reads nothing, `site` reads `docs`, `book` reads `site`, `crates` and `lib` stand alone, and `notes` owes no check.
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
[member.lib]
holds = "A library that nothing reads."
[member.lib.check.a]
run = "true"
report = "files"
fix = "a"
[member.notes]
holds = "Notes."
"#;

/// What a run that owes everything prints.
const EVERYTHING: &str = "due=verify program advisories\nwhole=yes\nmembers=\n";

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
        "lib/a.rs",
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
/// - `notes`, which owes no check, owes `verify` of no member: the repository's checks alone, the scan of every file for secrets among them;
/// - `docsx` is of no member, so it owes everything;
/// - the move owes both the place it left and the place it went to.
#[test]
fn a_change_owes_what_it_touches_and_what_reads_it() {
    assert_eq!(
        planned("ci-docs", "docs/a.md", None),
        "due=verify program\nwhole=no\nmembers=book docs site\n"
    );
    for file in ["Cargo.toml", "Cargo.lock", "deny.toml"] {
        let said = planned(&format!("ci-{file}"), &format!("crates/{file}"), None);
        assert_eq!(
            said, "due=verify program advisories\nwhole=no\nmembers=crates\n",
            "{file}"
        );
    }
    assert_eq!(
        planned("ci-notes", "notes/a.md", None),
        "due=verify program\nwhole=no\nmembers=\n"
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
        "due=verify program\nwhole=no\nmembers=book crates docs site\n"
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
        said.out, "due=verify program\nwhole=no\nmembers=book docs site\n",
        "{}",
        said.err
    );
}

/// A pull request cannot narrow its own plan: what the base's planner owes stands, and a base that gives no plan owes everything. These are the planted faults of the plan read from main's side.
///
/// Scenario: a pull request changes a file of `docs`, and the base's planner answers that it owes `crates` and the advisories; then that it owes everything; then no plan; then a job it does not know; then a member that the change no longer has, alone and beside a living one; then no `whole=`, and a strange one; then every member; and last, a change to the tool against a base that names one member.
///
/// Expected behavior:
/// - the first run owes what either names;
/// - the others owe everything: a base with no `whole=` or a strange one gives no plan, one member gone beside a living one is enough, and a base that owes every member is everything; a change that owes everything stays so, whatever the base names.
#[test]
fn a_change_cannot_narrow_its_own_plan() {
    let said = planned(
        "ci-wide",
        "docs/a.md",
        Some("due=verify advisories\nwhole=no\nmembers=crates\n"),
    );
    assert_eq!(
        said,
        "due=verify program advisories\nwhole=no\nmembers=book crates docs site\n"
    );
    for (name, base) in [
        ("ci-whole", EVERYTHING),
        ("ci-none", "error: no such command\n"),
        ("ci-strange", "due=verify deploy\nwhole=no\nmembers=\n"),
        ("ci-gone", "due=verify\nwhole=no\nmembers=gone\n"),
        (
            "ci-gone-beside",
            "due=verify\nwhole=no\nmembers=crates gone\n",
        ),
        ("ci-no-whole", "due=verify\nmembers=crates\n"),
        (
            "ci-strange-whole",
            "due=verify\nwhole=maybe\nmembers=crates\n",
        ),
        (
            "ci-every-member",
            "due=verify advisories\nwhole=no\nmembers=crates lib\n",
        ),
    ] {
        assert_eq!(planned(name, "docs/a.md", Some(base)), EVERYTHING, "{name}");
    }
    let narrowing = "due=verify\nwhole=no\nmembers=crates\n";
    let held = planned(
        "ci-held-narrowed",
        "tools/xtask/src/plan.rs",
        Some(narrowing),
    );
    assert_eq!(held, EVERYTHING);
}

/// A change that owes every member that owes a check runs `verify` whole, so that the list of known findings is judged.
///
/// Scenario: a pull request changes a file of `crates`, one of `docs` and one of `lib`, which with their readers are every member that owes a check.
///
/// Expected behavior:
/// - it owes `verify` whole, and names no member.
#[test]
fn a_change_to_every_member_runs_whole() {
    let said = planned_by(
        "ci-every",
        |tree| {
            tree.write("crates/a.rs", "b\n");
            tree.write("docs/a.md", "b\n");
            tree.write("lib/a.rs", "b\n");
        },
        None,
    );
    assert_eq!(said, "due=verify program\nwhole=yes\nmembers=\n");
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
        let owed = format!("due=verify program advisories{rules}\nwhole=yes\nmembers=\n");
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
        (
            format!("ci plan --event pull_request --between {head} --output=x"),
            "two commits by their ids".to_owned(),
        ),
        (
            "ci plan --event pull_request --between a b".to_owned(),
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
