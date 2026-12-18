// SPDX-License-Identifier: Apache-2.0
//! The tests of `cargo xtask land`, against a `gh` of the tests' own that answers from files, as GitHub's API would.

use serde_json::{Value, json};

use crate::tree::Tree;

/// A `gh` that answers each call that `land` makes from a file of `target/gh`, keeps the words of every call, one call a line, and those of a merge, one word a line.
const GH: &str = r#"#!/bin/sh
d=target/gh
echo "$*" >> $d/calls
case "$*" in
*mergePullRequest*) if test -e $d/refuse; then cat $d/refuse >&2; exit 1; fi; printf '%s\n' "$@" > $d/merged; echo m3rged ;;
"api user") cat $d/user ;;
*"commits/main"*) cat $d/main ;;
*"pulls/7/files"*) cat $d/files ;;
*"issues/7/comments"*) cat $d/comments ;;
*"pulls/7/reviews"*) cat $d/reviews ;;
*"pulls/7/commits"*) cat $d/commits ;;
*"pulls/7"*) cat $d/pull ;;
*check-runs*) cat $d/runs ;;
*compare*) cat $d/compare ;;
*graphql*) cat $d/threads ;;
*) echo "no answer for: $*" >&2; exit 1 ;;
esac
"#;

/// The head of the pull request in every case.
const HEAD: &str = "1111111111111111111111111111111111111111";

/// One pull request as GitHub would give it, each answer by its file's name.
#[derive(Clone)]
struct Pull(Vec<(&'static str, String)>);

impl Pull {
    /// Returns one that lands: opened by an owner, filled, accepted at its head, green, current, with nothing open.
    fn landing() -> Self {
        let pull = json!({
            "state": "open", "draft": false, "title": "a change", "body": "## The task\nA.\n## The scope\nB.\n",
            "user": { "login": "someone" }, "author_association": "OWNER",
            "base": { "ref": "main", "sha": "0" }, "head": { "ref": "work", "sha": HEAD },
            "changed_files": 1, "commits": 1, "mergeable_state": "clean", "node_id": "PR_7",
        });
        let commit = json!({ "commit": { "message": "a\n\nTest-Change: a reason\nClaude-Session: x\nCo-Authored-By: A <a@b>" } });
        let runs = runs(&[("1", "failure"), ("2", "success")]);
        Self(vec![
            ("pull", pull.to_string()),
            ("files", json!({ "filename": "crates/a.rs" }).to_string()),
            (
                "comments",
                record(&format!("Accepted at `{HEAD}` after a read"), "MEMBER", "t"),
            ),
            ("reviews", String::new()),
            ("commits", commit.to_string()),
            ("runs", runs),
            ("compare", json!({ "behind_by": 0 }).to_string()),
            ("threads", "0 0 0".to_owned()),
            ("user", json!({ "id": 42, "login": "keeper" }).to_string()),
        ])
    }

    /// Returns it with the answer `name` replaced.
    fn with(mut self, name: &'static str, answer: &str) -> Self {
        self.0.retain(|(one, _)| *one != name);
        self.0.push((name, answer.to_owned()));
        self
    }

    /// Returns it with the pull request's field `key` set to `value`.
    fn set(self, key: &str, value: Value) -> Self {
        let mut pull: Value = serde_json::from_str(&self.answer("pull")).unwrap();
        pull[key] = value;
        self.with("pull", &pull.to_string())
    }

    /// Returns the answer `name`.
    fn answer(&self, name: &str) -> String {
        self.0
            .iter()
            .find(|(one, _)| *one == name)
            .unwrap()
            .1
            .clone()
    }
}

/// Returns the runs of `ci-ok` by GitHub Actions, each when it started and how it ended.
fn runs(each: &[(&str, &str)]) -> String {
    let runs: Vec<Value> = each.iter().map(|(started, ended)| json!({ "name": "ci-ok", "started_at": started, "conclusion": ended, "app": { "slug": "github-actions" } })).collect();
    json!({ "total_count": runs.len(), "check_runs": runs }).to_string()
}

/// Returns a review of `state` by `login`, an account of `association`, on `commit`.
fn review(login: &str, association: &str, state: &str, commit: &str) -> String {
    json!({ "user": { "login": login }, "author_association": association, "state": state, "commit_id": commit }).to_string()
}

/// Returns a comment with `body`, by an account of `association`, last changed at `updated`.
fn record(body: &str, association: &str, updated: &str) -> String {
    json!({ "body": body, "author_association": association, "created_at": "t", "updated_at": updated }).to_string()
}

/// Returns a repository on `main`, which GitHub has at the same commit, with the files that judge a change and the template.
fn repository(name: &str) -> Tree {
    let tree = Tree::new(name, "[member.crates]\nholds = \"\"\n");
    tree.run("git init --quiet --initial-branch main");
    tree.write(".gitignore", "/target\n");
    tree.write("tools/xtask/door.toml", "held = [\"tools/xtask\"]\n");
    tree.write(
        ".github/pull_request_template.md",
        "<!-- a -->\n## The task\n<!-- b -->\n## The scope\n",
    );
    tree.write("gh", GH);
    tree.run("chmod +x gh");
    tree.run("git add --all");
    tree.run("git commit --quiet --message all");
    let main = tree.run("git rev-parse HEAD").out;
    tree.write("target/gh/main", &json!({ "sha": main.trim() }).to_string());
    tree
}

/// Runs `land` with the answers of `pull`, and returns its exit and what it printed.
fn landed(tree: &Tree, pull: &Pull, words: &str) -> (Option<i32>, String) {
    tree.run("rm -f target/gh/merged target/gh/refuse target/gh/calls");
    for (name, answer) in &pull.0 {
        tree.write(&format!("target/gh/{name}"), &format!("{answer}\n"));
    }
    let said = tree.xtask(&format!("land 7{words}"));
    (said.exit, said.out + &said.err)
}

/// A reviewed change lands at the commit that was judged, and one with no record is refused with the move that clears it.
///
/// Scenario: a pull request that an owner opened, whose head a member's record accepts, is landed with `--check` and then for good; then with no record, with one that was edited, with one by an account that is no member, and with one that names another commit.
///
/// Expected behavior:
/// - `--check` merges nothing, and says the commit;
/// - the merge is a squash at the head, its message the title and the commits' own trailers, `Test-Change` among them, and no other line;
/// - each of the others exits 1 with one refusal of `LAND-001`, whose move is the record's first line.
#[test]
fn a_reviewed_change_lands_and_an_unreviewed_one_is_refused() {
    let tree = repository("land-record");
    let (exit, said) = landed(&tree, &Pull::landing(), " --check");
    assert_eq!(
        (exit, said.trim()),
        (
            Some(0),
            format!("land: #7 would merge at `{HEAD}`.").as_str()
        )
    );
    assert_ne!(tree.run("test -e target/gh/merged").exit, Some(0));
    let (exit, said) = landed(&tree, &Pull::landing(), "");
    assert_eq!(exit, Some(0), "{said}");
    assert!(said.contains("as `m3rged`"), "{said}");
    let merged = tree.read("target/gh/merged");
    let message = "body=Test-Change: a reason\nCo-Authored-By: A <a@b>\n";
    for word in [
        "mergeMethod: SQUASH",
        "id=PR_7\n",
        &format!("head={HEAD}\n"),
        "title=a change (#7)\n",
        "email=42+keeper@users.noreply.github.com\n",
        message,
    ] {
        assert!(merged.contains(word), "{word}: {merged}");
    }
    // Each value is a raw field, and so data: `-f`, never `-F`, which would read a value that opens with `@` as a file.
    assert!(!merged.lines().any(|word| word == "-F"), "{merged}");
    let calls = tree.read("target/gh/calls");
    for list in ["pulls/7/files", "issues/7/comments", "pulls/7/commits"] {
        assert!(
            calls
                .lines()
                .any(|call| call.contains(list) && call.contains("--paginate")),
            "{list}: {calls}"
        );
    }
    let accepted = format!("Accepted at {HEAD}");
    let other = format!("Accepted at {}", "2".repeat(40));
    let unread = [
        String::new(),
        record(&accepted, "OWNER", "u"),
        record(&accepted, "NONE", "t"),
        record(&other, "OWNER", "t"),
    ];
    for comments in unread {
        let (exit, said) = landed(&tree, &Pull::landing().with("comments", &comments), "");
        assert_eq!(exit, Some(1), "{comments}: {said}");
        let start = "[LAND-001] CONTRIBUTING.md:1: #7 has 0 of the 1 records";
        assert!(
            said.starts_with(start)
                && said.contains(&format!("`{accepted}`"))
                && said.lines().count() == 1,
            "{said}"
        );
    }
}

/// A change to a held path owes two records, and one that Dependabot opens there owes the maintainer's approval too.
///
/// Scenario: a change to the tool has one record, then two; then Dependabot opens it, with two records and no approval, with an approval that does not hold (on another commit, by no member, a comment alone, or followed by the same reviewer's request for changes), and then with the approval of an owner on its head and a description of its own.
///
/// Expected behavior:
/// - with one record it is refused, and names the held path as the reason;
/// - with two it lands;
/// - Dependabot's is refused with the move that clears it, the maintainer's approval on GitHub, until an approval that holds is there; its description owes no section.
#[test]
fn a_change_to_a_held_path_owes_more() {
    let tree = repository("land-held");
    let held = Pull::landing().with(
        "files",
        &json!({ "filename": "tools/xtask/src/main.rs" }).to_string(),
    );
    let (exit, said) = landed(&tree, &held, " --check");
    assert_eq!(exit, Some(1));
    assert!(
        said.contains("1 of the 2 records") && said.contains("held path"),
        "{said}"
    );
    let second = record(&format!("Accepted at {HEAD}\nsecond read"), "OWNER", "t");
    let held = held.with(
        "comments",
        &format!("{}\n{second}", Pull::landing().answer("comments")),
    );
    assert_eq!(landed(&tree, &held, " --check").0, Some(0));
    let bot = held
        .set("user", json!({ "login": "dependabot[bot]" }))
        .set("author_association", json!("NONE"));
    let (exit, said) = landed(&tree, &bot, " --check");
    assert_eq!(exit, Some(1));
    assert!(
        said.contains("which Dependabot opened")
            && said.contains("The maintainer approves it on GitHub"),
        "{said}"
    );
    let free = Pull::landing()
        .set("user", json!({ "login": "dependabot[bot]" }))
        .set("author_association", json!("NONE"));
    assert_eq!(
        landed(&tree, &free, " --check").0,
        Some(0),
        "nothing held owes no approval"
    );
    let other = "2".repeat(40);
    for (reviews, why) in [
        (
            review("m", "OWNER", "APPROVED", &other),
            "on another commit",
        ),
        (review("m", "NONE", "APPROVED", HEAD), "by no member"),
        (review("m", "OWNER", "COMMENTED", HEAD), "a comment"),
        (
            format!(
                "{}\n{}",
                review("m", "OWNER", "APPROVED", HEAD),
                review("m", "OWNER", "CHANGES_REQUESTED", HEAD)
            ),
            "then changes asked",
        ),
    ] {
        assert_eq!(
            landed(&tree, &bot.clone().with("reviews", &reviews), " --check").0,
            Some(1),
            "{why}"
        );
    }
    let unfilled = bot.clone().set("body", json!("Bumps a crate."));
    let approval = review("m", "OWNER", "APPROVED", HEAD);
    assert_eq!(
        landed(&tree, &unfilled.with("reviews", &approval), " --check").0,
        Some(0)
    );
    assert_eq!(
        landed(&tree, &bot.with("reviews", &approval), " --check").0,
        Some(0)
    );
}

/// A moved file owes both its places, and a held path holds the files under it alone.
///
/// Scenario: with no record, a file is moved out of the tool, then one into it, then a file of `tools/xtask-other` is changed.
///
/// Expected behavior:
/// - each move owes two records, and the other file one.
#[test]
fn a_moved_file_owes_both_its_places() {
    let tree = repository("land-moved");
    for (moved, owed) in [
        (
            json!({ "filename": "crates/b.rs", "previous_filename": "tools/xtask/b.rs" }),
            2,
        ),
        (
            json!({ "filename": "tools/xtask/b.rs", "previous_filename": "crates/b.rs" }),
            2,
        ),
        (json!({ "filename": "tools/xtask-other/b.rs" }), 1),
    ] {
        let (exit, said) = landed(
            &tree,
            &Pull::landing()
                .with("comments", "")
                .with("files", &moved.to_string()),
            " --check",
        );
        assert!(
            exit == Some(1) && said.contains(&format!("0 of the {owed} records")),
            "{moved}: {said}"
        );
    }
}

/// Each other way in which a pull request is not ready is refused, with the move that clears it, and a checkout that is not `main` as GitHub has it judges nothing.
///
/// Scenario: a pull request that would land is changed in one way at a time: closed, against another branch, opened by an account of no member, a draft, a section of the template left empty, `ci-ok` failed or not run on its head, behind `main`, a thread open.
///
/// Expected behavior:
/// - each exits 1 with one refusal that says what is wrong and how to clear it.
#[test]
fn each_way_of_not_being_ready_is_refused() {
    let tree = repository("land-ready");
    let failed = runs(&[("3", "failure")]);
    let skipped = runs(&[("3", "skipped")]);
    let elsewhere = json!({ "total_count": 1, "check_runs": [{ "name": "ci-ok", "started_at": "3", "conclusion": "success", "app": { "slug": "another" } }] }).to_string();
    let named = json!({ "total_count": 1, "check_runs": [{ "name": "ci", "started_at": "3", "conclusion": "success", "app": { "slug": "github-actions" } }] }).to_string();
    let cases = [
        (Pull::landing().set("state", json!("closed")), "is closed"),
        (
            Pull::landing().set("base", json!({ "ref": "other", "sha": "0" })),
            "against `other`",
        ),
        (
            Pull::landing().set("author_association", json!("CONTRIBUTOR")),
            "no owner or member",
        ),
        (Pull::landing().set("draft", json!(true)), "Mark it ready"),
        (
            Pull::landing().set("body", json!("## The task\nA.\n## The scope\n<!-- b -->\n")),
            "section `The scope`",
        ),
        (Pull::landing().with("runs", &failed), "ended `failure`"),
        (Pull::landing().with("runs", &skipped), "ended `skipped`"),
        (Pull::landing().with("runs", &elsewhere), "not run"),
        (Pull::landing().with("runs", &named), "not run"),
        (Pull::landing().with("runs", &runs(&[])), "not run"),
        (
            Pull::landing()
                .set("user", json!({ "login": "dependabot[bot]x" }))
                .set("author_association", json!("NONE")),
            "no owner or member",
        ),
        (
            Pull::landing().set("mergeable_state", json!("blocked")),
            "it is `blocked`",
        ),
        (
            Pull::landing().set("mergeable_state", json!("behind")),
            "it is `behind`",
        ),
        (
            Pull::landing().set("mergeable_state", json!("dirty")),
            "settle what conflicts",
        ),
        (
            Pull::landing().set("mergeable_state", json!("draft")),
            "it is `draft`",
        ),
        (
            Pull::landing().set("body", json!("## The tasks\nA.\n## The scope\nB.\n")),
            "section `The task`",
        ),
        (
            Pull::landing().with("compare", &json!({ "behind_by": 2 }).to_string()),
            "2 commits behind",
        ),
        (Pull::landing().with("threads", "1 1 1"), "1 review threads"),
    ];
    for (pull, word) in cases {
        let (exit, said) = landed(&tree, &pull, " --check");
        assert_eq!(exit, Some(1), "{word}: {said}");
        assert!(
            said.lines().count() == 1 && said.contains(word) && said.contains(" — fix: "),
            "{word}: {said}"
        );
    }
}

/// The merge carries each trailer once, in our casing; a list that GitHub gives short, and a verdict that it does not give, judge nothing; and a merge that GitHub refuses is told apart from a `gh` that is signed out.
///
/// Scenario: the commits say `Co-authored-by:` as GitHub writes it, and one trailer twice; then GitHub gives fewer files than the pull request changes, 100 of 101 threads, a page of runs short, a verdict that stays `unknown`; then it refuses the merge, and then `gh` is signed out.
///
/// Expected behavior:
/// - the message holds `Co-Authored-By:` once and `Test-Change:` once;
/// - each short list, and the verdict never given, exits 2 and names what was short;
/// - GitHub's refusal exits 2 with its own words, and the signed-out `gh` with how to sign in.
#[test]
fn what_cannot_be_judged_is_not_merged() {
    let tree = repository("land-whole");
    let commits = [
        json!({ "commit": { "message": "a\n\nTest-Change: a reason\nCo-authored-by: A <a@b>" } }),
        json!({ "commit": { "message": "b\n\ntest-change: a reason\nCo-Authored-By: A <a@b>" } }),
    ];
    let commits = format!("{}\n{}", commits[0], commits[1]);
    let two = Pull::landing()
        .set("commits", json!(2))
        .with("commits", &commits);
    let (exit, said) = landed(&tree, &two, "");
    assert_eq!(exit, Some(0), "{said}");
    let merged = tree.read("target/gh/merged");
    let message = "body=Test-Change: a reason\nCo-Authored-By: A <a@b>\n";
    assert!(merged.contains(message), "{merged}");
    for trailer in ["Test-Change:", "Co-Authored-By:"] {
        assert_eq!(merged.matches(trailer).count(), 1, "{trailer}: {merged}");
    }
    let page = json!({ "total_count": 101, "check_runs": [] }).to_string();
    for (pull, word) in [
        (
            Pull::landing().set("changed_files", json!(2)),
            "1 of the 2 items of the files",
        ),
        (
            Pull::landing().set("commits", json!(2)),
            "1 of the 2 items of its commits",
        ),
        (Pull::landing().with("compare", "{}"), "no `behind_by`"),
        (
            Pull::landing().with("threads", "101 100 0"),
            "100 of the 101 items of the review threads",
        ),
        (
            Pull::landing().with("runs", &page),
            "0 of the 101 items of the runs",
        ),
        (
            Pull::landing().set("mergeable_state", json!("unknown")),
            "did not say whether #7 merges",
        ),
    ] {
        let (exit, said) = landed(&tree, &pull, " --check");
        assert!(exit == Some(2) && said.contains(word), "{word}: {said}");
    }
    let refuse = |words: &str| {
        tree.write("target/gh/refuse", words);
        let said = tree.xtask("land 7");
        (said.exit, said.err)
    };
    landed(&tree, &Pull::landing(), " --check");
    let (exit, said) = refuse("GraphQL: Head sha didn't match expected head (mergePullRequest)\n");
    assert!(
        exit == Some(2) && said.contains("GitHub refused") && said.contains("expected head"),
        "{said}"
    );
    let (exit, said) =
        refuse("gh: Head branch was modified. Review and try the merge again. (HTTP 409)\n");
    assert!(
        exit == Some(2)
            && said.contains("GitHub refused")
            && said.contains("Head branch was modified"),
        "{said}"
    );
    let (exit, said) = refuse("To get started with GitHub CLI, please run:  gh auth login\n");
    assert!(
        exit == Some(2) && said.contains("gh auth login") && !said.contains("GitHub refused"),
        "{said}"
    );
}

/// `land` judges from `main` as GitHub has it, and clean, and from nowhere else.
///
/// Scenario: a pull request that would land is judged from `main` with a change in the checkout, from a `main` that is not where GitHub has it, and from a branch.
///
/// Expected behavior:
/// - each exits 1, with the one refusal that `land` runs from `main`.
#[test]
fn land_judges_from_main_alone() {
    let tree = repository("land-checkout");
    tree.write("tools/xtask/door.toml", "held = []\n");
    let (exit, said) = landed(&tree, &Pull::landing(), " --check");
    assert_eq!(exit, Some(1));
    assert!(
        said.contains("with changes") && said.contains("Switch to `main`"),
        "{said}"
    );
    tree.run("git checkout --quiet -- tools");
    let main = tree.read("target/gh/main");
    tree.write(
        "target/gh/main",
        &json!({ "sha": "2".repeat(40) }).to_string(),
    );
    let (exit, said) = landed(&tree, &Pull::landing(), " --check");
    assert!(
        exit == Some(1) && said.contains("Switch to `main`, pull it"),
        "{said}"
    );
    tree.write("target/gh/main", &main);
    tree.run("git switch --quiet --create work");
    let (exit, said) = landed(&tree, &Pull::landing(), " --check");
    assert_eq!(exit, Some(1));
    assert!(said.contains("Switch to `main`"), "{said}");
}
