// SPDX-License-Identifier: Apache-2.0
//! The tests of `cargo xtask land`, against a `gh` of the tests' own that answers from files, as GitHub's API would.

use serde_json::{Value, json};

use crate::tree::Tree;

/// A `gh` that answers each call that `land` makes from a file of `target/gh`, and keeps the words of a merge.
const GH: &str = r#"d=target/gh
case "$*" in
*"commits/main"*) cat $d/main ;;
*"pulls/7/files"*) cat $d/files ;;
*"issues/7/comments"*) cat $d/comments ;;
*"pulls/7/reviews"*) cat $d/reviews ;;
*"pulls/7/commits"*) cat $d/commits ;;
*"pulls/7/merge"*) printf '%s\n' "$@" > $d/merged; echo m3rged ;;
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
struct Pull(Vec<(&'static str, String)>);

impl Pull {
    /// Returns one that lands: opened by an owner, filled, accepted at its head, green, current, with nothing open.
    fn landing() -> Self {
        let pull = json!({
            "state": "open", "draft": false, "title": "a change", "body": "## The task\nA.\n## The scope\nB.\n",
            "user": { "login": "someone" }, "author_association": "OWNER",
            "base": { "ref": "main", "sha": "0" }, "head": { "ref": "work", "sha": HEAD },
        });
        let commit = json!({ "commit": { "message": "a\n\nTest-Change: a reason\nClaude-Session: x\nCo-Authored-By: A <a@b>" } });
        let runs = json!({ "check_runs": [{ "started_at": "1", "conclusion": "failure" }, { "started_at": "2", "conclusion": "success" }] });
        Self(vec![
            ("pull", pull.to_string()),
            ("files", json!({ "filename": "crates/a.rs" }).to_string()),
            (
                "comments",
                record(&format!("Accepted at `{HEAD}` after a read"), "MEMBER", "t"),
            ),
            ("reviews", String::new()),
            ("commits", commit.to_string()),
            ("runs", runs.to_string()),
            ("compare", json!({ "behind_by": 0 }).to_string()),
            ("threads", "0".to_owned()),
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
    tree.run("rm -f target/gh/merged");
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
    let message = "commit_message=Test-Change: a reason\nCo-Authored-By: A <a@b>\n";
    for word in [
        "merge_method=squash",
        &format!("sha={HEAD}"),
        "commit_title=a change (#7)",
        message,
    ] {
        assert!(merged.contains(word), "{word}: {merged}");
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
/// Scenario: a change to the tool has one record, then two; then Dependabot opens it, with two records and no approval, and then with the approval of an owner on its head.
///
/// Expected behavior:
/// - with one record it is refused, and names the held path as the reason;
/// - with two it lands;
/// - Dependabot's is refused with the move that clears it, the maintainer's approval on GitHub, until that approval is there.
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
    let approval = json!({ "author_association": "OWNER", "state": "APPROVED", "commit_id": HEAD })
        .to_string();
    assert_eq!(
        landed(&tree, &bot.with("reviews", &approval), " --check").0,
        Some(0)
    );
}

/// Each other way in which a pull request is not ready is refused, with the move that clears it, and a checkout that is not `main` as GitHub has it judges nothing.
///
/// Scenario: a pull request that would land is changed in one way at a time: closed, against another branch, opened by an account of no member, a draft, a section of the template left empty, `ci-ok` failed or not run on its head, behind `main`, a thread open; then `land` is run from a branch.
///
/// Expected behavior:
/// - each exits 1 with one refusal that says what is wrong and how to clear it;
/// - from a branch, the one refusal is that `land` runs from `main`.
#[test]
fn each_way_of_not_being_ready_is_refused() {
    let tree = repository("land-ready");
    let failed =
        json!({ "check_runs": [{ "started_at": "3", "conclusion": "failure" }] }).to_string();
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
        (
            Pull::landing().with("runs", &json!({ "check_runs": [] }).to_string()),
            "not run",
        ),
        (
            Pull::landing().with("compare", &json!({ "behind_by": 2 }).to_string()),
            "2 commits behind",
        ),
        (Pull::landing().with("threads", "1"), "1 review threads"),
    ];
    for (pull, word) in cases {
        let (exit, said) = landed(&tree, &pull, " --check");
        assert_eq!(exit, Some(1), "{word}: {said}");
        assert!(
            said.lines().count() == 1 && said.contains(word) && said.contains(" — fix: "),
            "{word}: {said}"
        );
    }
    tree.run("git switch --quiet --create work");
    let (exit, said) = landed(&tree, &Pull::landing(), " --check");
    assert_eq!(exit, Some(1));
    assert!(said.contains("Switch to `main`"), "{said}");
}
