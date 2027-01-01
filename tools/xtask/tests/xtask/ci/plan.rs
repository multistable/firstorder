// SPDX-License-Identifier: Apache-2.0
//! The tests of `cargo xtask ci plan`: what a run owes.

use super::{commit, repository};
use crate::tree::Tree;

/// What a pull request's run that owes everything prints.
const EVERYTHING: &str = "due=verify tests other-tests bundle program render advisories\nwhole=yes\nmembers=book crates docs lib site\ncrates=*\n";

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

/// A pull request owes the tests of the members that it changes, and of those that read what it changes of what they publish; the tests of a member that holds crates are those of the crates that it reaches, and a path of no member owes no member's tests. A file named as Cargo's manifest, its lock, the policy, pnpm's lock or uv's owes the advisories too, wherever it stands.
///
/// Scenario: a pull request changes a file of `docs`; one a file of what `docs` publishes; others a file of `crates` named as the manifest, the lock or the policy of the dependencies; others pnpm's lock in `.perch` and in `typescript/firstorder`, and uv's in `python`, folders of no member here; one a file of `notes`; one a file of `style`, whose checks run no test; one a file of `docsx`, a folder that only begins as `docs` does; one a file at the root; one a file of the crate `k`; one a file of `lib` that no crate holds; one moves a file from `crates` to `docs`.
///
/// Expected behavior:
/// - the first owes the tests of `docs` alone, and the second those of `site` too, which reads `docs`, and not of `book`, which reads `site`;
/// - each of `Cargo.toml`, `Cargo.lock` and `deny.toml` owes the advisories too, of `crates` alone;
/// - each of pnpm's locks, and uv's, owes the advisories too, and no member's tests;
/// - `notes`, which owes no check, `style`, which owes no test, and `docsx` and the root's file, which are of no member, owe no member's tests: the checks that run no test alone, and so `members=` names none of them;
/// - `k`'s file owes `lib` with the crate `k` alone, and `lib`'s other file owes no test, since `lib` holds crates and that file is of none;
/// - the move owes both the place it left and the place it went to.
#[test]
fn a_change_owes_its_members_tests_and_those_of_the_readers_of_what_it_publishes() {
    let none = "due=verify bundle program\nwhole=no\nmembers=\ncrates=\n";
    assert_eq!(
        planned("ci-docs", "docs/a.md", None),
        "due=verify other-tests bundle program\nwhole=no\nmembers=docs\ncrates=\n"
    );
    assert_eq!(
        planned("ci-published", "docs/api/a.md", None),
        "due=verify other-tests bundle program\nwhole=no\nmembers=docs site\ncrates=\n"
    );
    for file in ["Cargo.toml", "Cargo.lock", "deny.toml"] {
        let said = planned(&format!("ci-{file}"), &format!("crates/{file}"), None);
        assert_eq!(
            said, "due=verify tests bundle program advisories\nwhole=no\nmembers=crates\ncrates=\n",
            "{file}"
        );
    }
    for (name, file) in [
        ("ci-perch", ".perch/pnpm-lock.yaml"),
        ("ci-typescript", "typescript/firstorder/pnpm-lock.yaml"),
        ("ci-uv", "python/uv.lock"),
    ] {
        assert_eq!(
            planned(name, file, None),
            "due=verify bundle program advisories\nwhole=no\nmembers=\ncrates=\n",
            "{file}"
        );
    }
    for (name, file) in [
        ("ci-notes", "notes/a.md"),
        ("ci-style", "style/a.md"),
        ("ci-prefix", "docsx/a.md"),
        ("ci-root", "README.md"),
        ("ci-lib", "lib/a.rs"),
    ] {
        assert_eq!(planned(name, file, None), none, "{file}");
    }
    assert_eq!(
        planned("ci-crate", "lib/k/src/lib.rs", None),
        "due=verify other-tests bundle program\nwhole=no\nmembers=lib\ncrates=k\n"
    );
    let moved = planned_by(
        "ci-moved",
        |tree| {
            tree.run("git mv crates/a.rs docs/b.rs");
        },
        None,
    );
    assert_eq!(
        moved,
        "due=verify tests other-tests bundle program\nwhole=no\nmembers=crates docs\ncrates=\n"
    );
}

/// A change to a file under `ui/`, where the design system's boards and the app are, owes `render`, which draws them in a browser, and so does one to the TypeScript client's code, which the app is built with; no other change does, but one that owes everything.
///
/// Scenario: a pull request changes pnpm's lock in `ui`; one a board; one takes a file out of `docs` and adds one to `ui`; one changes a file of `uix`, a folder that only begins as `ui` does; and one a folder `ui` that stands in `docs`. Two more change the client: a file of its code, and one of its tests.
///
/// Expected behavior:
/// - the lock owes `render`, and the advisories too, and the board `render` alone beside what every change owes;
/// - the third owes `render`, and the tests of `docs`;
/// - the next two owe no `render`;
/// - the client's code owes `render`, and its test does not.
#[test]
fn a_change_to_what_the_boards_are_drawn_from_owes_the_render() {
    assert_eq!(
        planned("ci-ui", "ui/pnpm-lock.yaml", None),
        "due=verify bundle program render advisories\nwhole=no\nmembers=\ncrates=\n"
    );
    assert_eq!(
        planned("ci-ui-board", "ui/design-system/a.dc.html", None),
        "due=verify bundle program render\nwhole=no\nmembers=\ncrates=\n"
    );
    let both = planned_by(
        "ci-ui-and-docs",
        |tree| {
            tree.write("ui/b.md", "b\n");
            tree.run("git rm --quiet docs/a.md");
        },
        None,
    );
    assert_eq!(
        both,
        "due=verify other-tests bundle program render\nwhole=no\nmembers=docs\ncrates=\n"
    );
    assert_eq!(
        planned("ci-ui-prefix", "uix/a.md", None),
        "due=verify bundle program\nwhole=no\nmembers=\ncrates=\n"
    );
    assert_eq!(
        planned("ci-ui-within", "docs/ui/a.md", None),
        "due=verify other-tests bundle program\nwhole=no\nmembers=docs\ncrates=\n"
    );
    assert_eq!(
        planned("ci-client", "typescript/firstorder/src/a.ts", None),
        "due=verify bundle program render\nwhole=no\nmembers=\ncrates=\n"
    );
    assert_eq!(
        planned("ci-client-test", "typescript/firstorder/tests/a.ts", None),
        "due=verify bundle program\nwhole=no\nmembers=\ncrates=\n"
    );
}

/// A change to a crate's manifest owes every crate's tests, and not every member's: the run gives `*`, which runs the tests of the whole workspace.
///
/// Scenario: a pull request gives the manifest of the crate `k` a description.
///
/// Expected behavior:
/// - it owes the advisories, and `lib`, which holds the crates, with every crate's tests, and not every check (`whole=no`).
#[test]
fn a_crate_s_manifest_owes_every_crate_s_tests() {
    let said = planned_by(
        "ci-manifest",
        |tree| {
            tree.write(
                "lib/k/Cargo.toml",
                "[package]\nname = \"k\"\nversion = \"0.0.0\"\nedition = \"2024\"\ndescription = \"K.\"\n",
            );
        },
        None,
    );
    assert_eq!(
        said,
        "due=verify other-tests bundle program advisories\nwhole=no\nmembers=lib\ncrates=*\n"
    );
}

/// A change to what judges a change, or to nothing, owes everything: the planted faults of the held paths.
///
/// Scenario: a pull request changes a file of the tool, which the door holds; one a held file in the folder of `crates`; one moves that held file into `docs`; one changes nothing.
///
/// Expected behavior:
/// - each owes every check, and every job, the two that run tests among them, and names every member that has a test, with every crate's.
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
    assert_eq!(planned_by("ci-empty", |_| {}, None), EVERYTHING);
}

/// A change is read from where it leaves its base, never with what the base gained since.
///
/// Scenario: a branch changes a file of `docs`, while `main` changes a file of `crates`; the plan is asked between `main` and the branch.
///
/// Expected behavior:
/// - it owes `docs`, and not `crates`.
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
        said.out, "due=verify other-tests bundle program\nwhole=no\nmembers=docs\ncrates=\n",
        "{}",
        said.err
    );
}

/// A pull request cannot narrow its own plan: what the base's planner owes stands, and a base that gives no plan owes everything. These are the planted faults of the plan read from main's side.
///
/// Scenario: a pull request changes a file of `docs`, and the base's planner answers that it owes `crates` and the advisories, naming no crates, as an older planner does; then that it owes `lib` with the crate `j`; then that it owes `style`, whose checks run no test, as an older planner names it; then that it owes everything; then no plan; then a job it does not know; then a member that the change no longer has, alone and beside a living one; then a crate that the change no longer has, as a crate that it renames is, alone and beside a living one; then no `whole=`, and a strange one; then every other member, with the render and the advisories, naming no crates; and last, a change to the tool against a base that names one member.
///
/// Expected behavior:
/// - the first run owes what either names, and every crate's tests, which the base names none of;
/// - the second owes what either names, with `j`'s tests alone;
/// - the third owes `docs` alone, since `style` has no test to run;
/// - the others owe everything: a base with no `whole=` or a strange one gives no plan, one member or one crate gone beside a living one is enough, and a base that owes every member and those jobs is everything; a change that owes everything stays so, whatever the base names.
#[test]
fn a_change_cannot_narrow_its_own_plan() {
    let said = planned(
        "ci-wide",
        "docs/a.md",
        Some("due=verify advisories\nwhole=no\nmembers=crates\n"),
    );
    assert_eq!(
        said,
        "due=verify tests other-tests bundle program advisories\nwhole=no\nmembers=crates docs\ncrates=*\n"
    );
    let crate_of_base = planned(
        "ci-wide-crate",
        "docs/a.md",
        Some("due=verify\nwhole=no\nmembers=lib\ncrates=j\n"),
    );
    assert_eq!(
        crate_of_base,
        "due=verify other-tests bundle program\nwhole=no\nmembers=docs lib\ncrates=j\n"
    );
    let lints_of_base = planned(
        "ci-wide-lints",
        "docs/a.md",
        Some("due=verify\nwhole=no\nmembers=style\ncrates=\n"),
    );
    assert_eq!(
        lints_of_base,
        "due=verify other-tests bundle program\nwhole=no\nmembers=docs\ncrates=\n"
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
        (
            "ci-gone-crate",
            "due=verify\nwhole=no\nmembers=lib\ncrates=renamed\n",
        ),
        (
            "ci-gone-crate-beside",
            "due=verify\nwhole=no\nmembers=lib\ncrates=j renamed\n",
        ),
        ("ci-no-whole", "due=verify\nmembers=crates\n"),
        (
            "ci-strange-whole",
            "due=verify\nwhole=maybe\nmembers=crates\n",
        ),
        (
            "ci-every-member-of-base",
            "due=verify render advisories\nwhole=no\nmembers=book crates lib site\n",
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

/// A change that owes the tests of every member that owes a check of the test kind, and of every crate, owes every check, though it changes nothing of `style`, whose checks run no test; one that owes every member and not every crate does not.
///
/// Scenario: a pull request changes a file of `crates`, one of what `docs` publishes, one of `book`, and one of each crate of `lib`; another the same, with one crate of `lib` alone.
///
/// Expected behavior:
/// - the first owes every check, and names every member, with every crate;
/// - the second names every member, with the one crate.
#[test]
fn a_change_to_every_member_and_every_crate_runs_whole() {
    let every = |crates: &'static [&'static str]| {
        move |tree: &Tree| {
            for file in ["crates/a.rs", "docs/api/a.md", "book/a.md"] {
                tree.write(file, "b\n");
            }
            for name in crates {
                tree.write(&format!("lib/{name}/src/lib.rs"), "b\n");
            }
        }
    };
    assert_eq!(
        planned_by("ci-every", every(&["j", "k"]), None),
        "due=verify tests other-tests bundle program\nwhole=yes\nmembers=book crates docs lib site\ncrates=*\n"
    );
    assert_eq!(
        planned_by("ci-every-member", every(&["k"]), None),
        "due=verify tests other-tests bundle program\nwhole=no\nmembers=book crates docs lib site\ncrates=k\n"
    );
}

/// A pull request owes a job of tests wherever it owes a test that the job runs, `tests` those of `crates` and `other-tests` every other member's, and nowhere else, by what either planner owes: a planner older than one of the two names it nowhere, and one that names it where there is no test for it to run adds none.
///
/// Scenario: a pull request changes a file at the root, which owes no test, and the base's planner answers with no job of tests, as one older than both does: that the change owes a crate's tests, that it owes a member's with every crate's, that it owes the tests of `crates` alone, and that it owes everything. Then the base's planner answers with the job `tests` alone, as one older than `other-tests` does: for a member other than `crates`, for that one and `crates`, for everything, for no member, and for `style`, whose checks run no test.
///
/// Expected behavior:
/// - each but the last two owes each job that runs a test of what the base names, and not the other, whichever the base names;
/// - the last two owe no test, and neither job.
#[test]
fn the_job_of_the_tests_is_owed_wherever_a_test_is() {
    let none = "due=verify bundle program\nwhole=no\nmembers=\ncrates=\n";
    for (name, base, owed) in [
        (
            "ci-tests-crate",
            "due=verify bundle program\nwhole=no\nmembers=lib\ncrates=j\n",
            "due=verify other-tests bundle program\nwhole=no\nmembers=lib\ncrates=j\n",
        ),
        (
            "ci-tests-crates",
            "due=verify\nwhole=no\nmembers=docs\n",
            "due=verify other-tests bundle program\nwhole=no\nmembers=docs\ncrates=*\n",
        ),
        (
            "ci-tests-program",
            "due=verify\nwhole=no\nmembers=crates\ncrates=\n",
            "due=verify tests bundle program\nwhole=no\nmembers=crates\ncrates=\n",
        ),
        (
            "ci-tests-whole",
            "due=verify bundle program render advisories\nwhole=yes\nmembers=\ncrates=\n",
            EVERYTHING,
        ),
        (
            "ci-tests-both",
            "due=verify tests bundle program\nwhole=no\nmembers=crates docs\ncrates=\n",
            "due=verify tests other-tests bundle program\nwhole=no\nmembers=crates docs\ncrates=\n",
        ),
        (
            "ci-tests-whole-named",
            "due=verify tests bundle program render advisories\nwhole=yes\nmembers=\ncrates=\n",
            EVERYTHING,
        ),
        (
            "ci-tests-named",
            "due=verify tests bundle program\nwhole=no\nmembers=docs\ncrates=\n",
            "due=verify other-tests bundle program\nwhole=no\nmembers=docs\ncrates=\n",
        ),
        (
            "ci-tests-alone",
            "due=verify tests\nwhole=no\nmembers=\ncrates=\n",
            none,
        ),
        (
            "ci-tests-of-lints",
            "due=verify tests\nwhole=no\nmembers=style\ncrates=\n",
            none,
        ),
    ] {
        assert_eq!(planned(name, "README.md", Some(base)), owed, "{name}");
    }
}

/// A run on `main`, on the schedule or by hand owes everything, in one job `verify` that runs the tests too, and what cannot be planned is refused.
///
/// Scenario: the plan is asked for a push, the schedule, a run by hand; then for a pull request with no commits, an event it does not know, commits named by what is no id, and a tree with no `door.toml`.
///
/// Expected behavior:
/// - the first three owe everything, with no job of tests beside `verify`, and the last two the rules of `main` too;
/// - the others exit 2 and say why, the last in one line that names the file and says to mend it.
#[test]
fn every_other_run_owes_everything() {
    let tree = repository("ci-events");
    for (event, rules) in [
        ("push", ""),
        ("schedule", " rules"),
        ("workflow_dispatch", " rules"),
    ] {
        let owed = format!(
            "due=verify bundle program render advisories{rules}\nwhole=yes\nmembers=book crates docs lib site\ncrates=*\n"
        );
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
    let line = "tool `xtask` failed: `tools/xtask/door.toml`: No such file or directory (os error 2). — fix: Mend it.\n";
    assert_eq!(said.whole(), (Some(2), String::new(), line.to_owned()));
}
